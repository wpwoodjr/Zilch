//! Shell commands: the editor's `RunCommand`, `StopCommand` and `Shell`
//! requests (`xdcl` and `dcl`).
//!
//! A command runs in `sh -c` (`cmd /C` on Windows) with no input; threads
//! read its output and errors a line at a time, and [`poll`] hands them to
//! the editor. On Unix each command gets its own process group, so stopping
//! it stops everything it started.

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;
use zilch_core::{IoError, IoErrorKind, RequestId, Response};

enum Event {
    Output(RequestId, Vec<u8>),
    Closed(RequestId),
}

struct Running {
    child: Child,
    /// Output pipes not yet at end of file.
    open: u8,
    stopped: bool,
}

struct Commands {
    tx: Sender<Event>,
    rx: Receiver<Event>,
    running: HashMap<RequestId, Running>,
}

thread_local! {
    static COMMANDS: RefCell<Commands> = RefCell::new({
        let (tx, rx) = channel();
        Commands { tx, rx, running: HashMap::new() }
    });
}

fn command_for(line: &str) -> Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut c = Command::new(std::env::var_os("COMSPEC").unwrap_or_else(|| "cmd.exe".into()));
        c.arg("/C").raw_arg(line);
        c
    }
    #[cfg(not(windows))]
    {
        let mut c = Command::new("sh");
        c.arg("-c").arg(line);
        {
            use std::os::unix::process::CommandExt;
            c.process_group(0);
        }
        c
    }
}

fn read_lines(id: RequestId, pipe: impl Read + Send + 'static, tx: Sender<Event>) {
    std::thread::spawn(move || {
        let mut reader = BufReader::new(pipe);
        loop {
            let mut line = Vec::new();
            match reader.read_until(b'\n', &mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    if tx.send(Event::Output(id, line)).is_err() {
                        return;
                    }
                }
            }
        }
        let _ = tx.send(Event::Closed(id));
    });
}

/// Starts a command. An error, if it can't start, is the response.
pub fn run(id: RequestId, line: &str) -> Option<Response> {
    let mut command = command_for(line);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = match command.spawn() {
        Ok(c) => c,
        Err(e) => {
            return Some(Response::CommandFinished {
                id,
                result: Err(IoError {
                    kind: IoErrorKind::Other,
                    message: e.to_string(),
                }),
            });
        }
    };
    COMMANDS.with_borrow_mut(|c| {
        let mut open = 0;
        if let Some(out) = child.stdout.take() {
            read_lines(id, out, c.tx.clone());
            open += 1;
        }
        if let Some(err) = child.stderr.take() {
            read_lines(id, err, c.tx.clone());
            open += 1;
        }
        c.running.insert(
            id,
            Running {
                child,
                open,
                stopped: false,
            },
        );
    });
    None
}

/// Stops a command and everything it started, or the shell in the log.
pub fn stop(id: RequestId) {
    #[cfg(unix)]
    if crate::log_shell::stop(id) {
        return;
    }
    COMMANDS.with_borrow_mut(|c| {
        if let Some(r) = c.running.get_mut(&id) {
            r.stopped = true;
            kill(&mut r.child);
        }
    });
}

fn kill(child: &mut Child) {
    #[cfg(unix)]
    {
        // The whole process group: `sh -c 'a | b'` and what they started.
        // (The kill command, as the workspace has no unsafe code.)
        let killed = Command::new("kill")
            .args(["-KILL", "--", &format!("-{}", child.id())])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        if killed.is_ok_and(|s| s.success()) {
            return;
        }
    }
    let _ = child.kill();
}

/// Stops every command, when Zilch exits.
pub fn stop_all() {
    COMMANDS.with_borrow_mut(|c| {
        for r in c.running.values_mut() {
            kill(&mut r.child);
        }
    });
}

/// How long to wait before looking for output again, if something's running:
/// for a command, a twentieth of a second.
pub fn wait() -> Option<Duration> {
    let command = COMMANDS.with_borrow(|c| !c.running.is_empty());
    let command = command.then_some(Duration::from_millis(50));
    #[cfg(unix)]
    {
        let shell = crate::log_shell::wait();
        command.into_iter().chain(shell).min()
    }
    #[cfg(not(unix))]
    command
}

/// Output that has arrived, and commands that have finished.
pub fn poll() -> Vec<Response> {
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut responses = COMMANDS.with_borrow_mut(|c| {
        let mut responses: Vec<Response> = Vec::new();
        while let Ok(event) = c.rx.try_recv() {
            match event {
                Event::Output(id, bytes) => {
                    if !c.running.contains_key(&id) {
                        continue;
                    }
                    let text = String::from_utf8_lossy(&bytes);
                    // Lines that arrive together go together.
                    match responses.last_mut() {
                        Some(Response::CommandOutput { id: last, text: t }) if *last == id => {
                            t.push_str(&text)
                        }
                        _ => responses.push(Response::CommandOutput {
                            id,
                            text: text.into_owned(),
                        }),
                    }
                }
                Event::Closed(id) => {
                    let Some(r) = c.running.get_mut(&id) else {
                        continue;
                    };
                    r.open -= 1;
                    if r.open > 0 {
                        continue;
                    }
                    let r = c.running.remove(&id).expect("running");
                    let mut child = r.child;
                    let result = match child.wait() {
                        Ok(status) => Ok(if r.stopped { None } else { status.code() }),
                        Err(e) => Err(IoError {
                            kind: IoErrorKind::Other,
                            message: e.to_string(),
                        }),
                    };
                    responses.push(Response::CommandFinished { id, result });
                }
            }
        }
        responses
    });
    #[cfg(unix)]
    crate::log_shell::poll(&mut responses);
    responses
}

pub fn user_shell() -> std::ffi::OsString {
    if cfg!(windows) {
        std::env::var_os("COMSPEC").unwrap_or_else(|| "cmd.exe".into())
    } else {
        std::env::var_os("SHELL").unwrap_or_else(|| "/bin/sh".into())
    }
}

/// An interactive shell, until it exits (`dcl`). The terminal must be in
/// its normal state.
pub fn interactive() -> io::Result<()> {
    println!("Type exit to return to Zilch.");
    Command::new(user_shell())
        .stdin(crate::stdin::keyboard())
        .status()
        .map(|_| ())
}

/// An interactive shell whose output and errors are shown and kept (`xdcl`
/// with no command). Programs see a pipe, not a terminal, so full-screen
/// ones don't work; `dcl` is for those. Returns the output, without
/// terminal escape sequences, and the exit status.
pub fn interactive_logged() -> (String, Result<Option<i32>, IoError>) {
    println!("Type exit to return to Zilch; the output goes to the Session log.");
    let mut command = Command::new(user_shell());
    if cfg!(unix) {
        // Shells are only interactive by themselves when their output is
        // a terminal.
        command.arg("-i");
    }
    let mut child = match command
        .stdin(crate::stdin::keyboard())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            let e = IoError {
                kind: IoErrorKind::Other,
                message: e.to_string(),
            };
            return (String::new(), Err(e));
        }
    };
    let kept = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let tee = |mut pipe: Box<dyn Read + Send>, kept: std::sync::Arc<std::sync::Mutex<Vec<u8>>>| {
        std::thread::spawn(move || {
            let mut buf = [0; 4096];
            while let Ok(n) = pipe.read(&mut buf) {
                if n == 0 {
                    break;
                }
                let mut out = io::stdout().lock();
                let _ = out.write_all(&buf[..n]);
                let _ = out.flush();
                kept.lock().expect("output").extend_from_slice(&buf[..n]);
            }
        })
    };
    let threads = [
        child.stdout.take().map(|p| tee(Box::new(p), kept.clone())),
        child.stderr.take().map(|p| tee(Box::new(p), kept.clone())),
    ];
    let status = child.wait();
    for t in threads.into_iter().flatten() {
        let _ = t.join();
    }
    let bytes = std::mem::take(&mut *kept.lock().expect("output"));
    let text = strip_escapes(&String::from_utf8_lossy(&bytes));
    let result = status.map(|s| s.code()).map_err(|e| IoError {
        kind: IoErrorKind::Other,
        message: e.to_string(),
    });
    (text, result)
}

/// Removes terminal escape sequences (colours in prompts, titles) and
/// applies backspaces.
pub fn strip_escapes(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\x1b' => match chars.next() {
                // CSI: parameters, then a final byte from @ to ~.
                Some('[') => {
                    for c in chars.by_ref() {
                        if ('@'..='~').contains(&c) {
                            break;
                        }
                    }
                }
                // OSC: up to BEL or ESC \.
                Some(']') => {
                    while let Some(c) = chars.next() {
                        if c == '\x07' {
                            break;
                        }
                        if c == '\x1b' {
                            chars.next_if_eq(&'\\');
                            break;
                        }
                    }
                }
                _ => {}
            },
            '\x08' => {
                if out.ends_with(|c| c != '\n') {
                    out.pop();
                }
            }
            '\x07' => {}
            c => out.push(c),
        }
    }
    out
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::time::Instant;

    fn collect(id: RequestId) -> (String, Result<Option<i32>, IoError>) {
        let mut out = String::new();
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(10) {
            for r in poll() {
                match r {
                    Response::CommandOutput { id: i, text } if i == id => out.push_str(&text),
                    Response::CommandFinished { id: i, result } if i == id => return (out, result),
                    _ => {}
                }
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("the command didn't finish");
    }

    #[test]
    fn escapes_are_removed() {
        assert_eq!(
            strip_escapes("\x1b]0;title\x07\x1b[1;32mme\x1b[0m$ lx\x08s\n\x1b]2;t\x1b\\ok"),
            "me$ ls\nok"
        );
    }

    #[test]
    fn output_and_status() {
        let id = RequestId(1);
        assert!(run(id, "echo one; echo two >&2; exit 3").is_none());
        let (out, result) = collect(id);
        assert!(out.contains("one\n") && out.contains("two\n"), "{out:?}");
        assert_eq!(result, Ok(Some(3)));
        assert!(wait().is_none());
    }

    #[test]
    fn stopping_stops_the_pipeline() {
        let id = RequestId(2);
        assert!(run(id, "echo start; sleep 30 | cat").is_none());
        std::thread::sleep(Duration::from_millis(200));
        stop(id);
        let start = Instant::now();
        let (out, result) = collect(id);
        assert!(start.elapsed() < Duration::from_secs(5));
        assert_eq!(out, "start\n");
        assert_eq!(result, Ok(None));
    }
}
