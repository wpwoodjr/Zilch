//! The shell in the Session log (`session_shell`): the editor's `StartShell`
//! and `ShellInput` requests. Unix only.
//!
//! The user's own shell, with its start-up files, runs in a pseudo-terminal,
//! so it and what it runs behave as in a terminal: prompts, questions, `^C`.
//! It's told the terminal can do nothing but print lines (`TERM=dumb`), and
//! that it needn't edit them, as that's done in Zilch; the pseudo-terminal
//! repeats what's sent, as terminals do.

use pty_process::Size;
use pty_process::blocking::{Command, Pty, open};
use rustix::termios::{LocalModes, tcgetattr};
use std::cell::RefCell;
use std::io::{Read, Write};
use std::path::Path;
use std::process::Child;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel, sync_channel};
use std::time::{Duration, Instant};
use zilch_core::{IoError, IoErrorKind, RequestId, Response};

/// Read at a time, and the most to keep waiting: past it the shell waits, so
/// `^C` stops endless output at once.
const PIECE: usize = 8192;
const PIECES: usize = 16;

struct Shell {
    id: RequestId,
    child: Child,
    pty: Arc<Pty>,
    columns: usize,
    output: Receiver<Vec<u8>>,
    input: Sender<Vec<u8>>,
    cleaner: Cleaner,
    hidden: bool,
    /// When it last wrote or was sent something.
    active: Instant,
    /// When it was found to have ended. Something it started may still hold
    /// the pseudo-terminal open.
    ended: Option<(Instant, Option<i32>)>,
}

thread_local! {
    static SHELL: RefCell<Option<Shell>> = const { RefCell::new(None) };
}

/// The options with which a shell doesn't edit the line itself.
fn options(shell: &Path) -> &'static [&'static str] {
    match shell.file_name().and_then(|n| n.to_str()) {
        Some("bash") => &["--noediting", "-i"],
        // Nor fill the line before its prompt, to see that it starts one.
        Some("zsh") => &["-i", "+Z", "+o", "prompt_sp", "+o", "prompt_cr"],
        _ => &["-i"],
    }
}

fn size(columns: usize) -> Size {
    Size::new(24, columns.clamp(20, 1000) as u16)
}

fn start(id: RequestId, columns: usize) -> pty_process::Result<Shell> {
    let shell = crate::shell::user_shell();
    let (pty, pts) = open()?;
    pty.resize(size(columns))?;
    let child = Command::new(&shell)
        .args(options(Path::new(&shell)))
        .env("TERM", "dumb")
        // Nothing to page with: the log scrolls.
        .env("PAGER", "cat")
        .env("GIT_PAGER", "cat")
        .spawn(pts)?;
    let pty = Arc::new(pty);
    let (tx, output) = sync_channel(PIECES);
    let reading = pty.clone();
    std::thread::spawn(move || {
        let mut buf = [0; PIECE];
        loop {
            match (&*reading).read(&mut buf) {
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                // Linux gives an error at the end.
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if tx.send(buf[..n].to_vec()).is_err() {
                        break;
                    }
                }
            }
        }
    });
    // From a thread, as a program that isn't reading can make it wait.
    let (input, rx) = channel::<Vec<u8>>();
    let writing = pty.clone();
    std::thread::spawn(move || {
        while let Ok(bytes) = rx.recv() {
            if (&*writing).write_all(&bytes).is_err() {
                break;
            }
        }
    });
    Ok(Shell {
        id,
        child,
        pty,
        columns,
        output,
        input,
        cleaner: Cleaner::default(),
        hidden: false,
        active: Instant::now(),
        ended: None,
    })
}

/// Starts the shell. An error, if it can't start, is the response.
pub fn run(id: RequestId, columns: usize) -> Option<Response> {
    match start(id, columns) {
        Ok(shell) => {
            SHELL.set(Some(shell));
            None
        }
        Err(e) => Some(Response::CommandFinished {
            id,
            result: Err(IoError {
                kind: IoErrorKind::Other,
                message: e.to_string(),
            }),
        }),
    }
}

/// Sends what's typed, as a terminal does: Return is a carriage return.
pub fn send(id: RequestId, text: &str, columns: usize) {
    SHELL.with_borrow_mut(|s| {
        let Some(s) = s.as_mut().filter(|s| s.id == id) else {
            return;
        };
        if s.columns != columns && s.pty.resize(size(columns)).is_ok() {
            s.columns = columns;
        }
        s.active = Instant::now();
        let _ = s.input.send(text.replace('\n', "\r").into_bytes());
    });
}

/// Ends the shell, if it's `id`, as when a terminal's window is closed.
/// (When Zilch exits the pseudo-terminal closes, which does it by itself.)
pub fn stop(id: RequestId) -> bool {
    SHELL.with_borrow(|s| match s.as_ref().filter(|s| s.id == id) {
        Some(s) => {
            let _ = std::process::Command::new("kill")
                .args(["-HUP", &s.child.id().to_string()])
                .stderr(std::process::Stdio::null())
                .status();
            true
        }
        None => false,
    })
}

/// How long to wait before looking for output again, while there's a shell:
/// hardly at all when something has just happened, longer when nothing has.
pub fn wait() -> Option<Duration> {
    SHELL.with_borrow(|s| {
        let quiet = s.as_ref()?.active.elapsed();
        let ms = match quiet.as_millis() {
            0..300 => 10,
            300..5000 => 50,
            _ => 250,
        };
        Some(Duration::from_millis(ms))
    })
}

/// Output that has arrived, whether the shell is reading a password, and its
/// end.
pub fn poll(responses: &mut Vec<Response>) {
    SHELL.with_borrow_mut(|slot| {
        let Some(s) = slot else {
            return;
        };
        if s.ended.is_none()
            && let Ok(Some(status)) = s.child.try_wait()
        {
            s.ended = Some((Instant::now(), status.code()));
        }
        let mut text = String::new();
        let mut closed = false;
        for _ in 0..PIECES {
            match s.output.try_recv() {
                Ok(bytes) => {
                    text += &s.cleaner.clean(&bytes);
                    s.active = Instant::now();
                }
                Err(e) => {
                    closed = e == TryRecvError::Disconnected;
                    break;
                }
            }
        }
        // A line read without repeating it; a program that edits the line
        // itself repeats it itself.
        let hidden = s.ended.is_none()
            && tcgetattr(&*s.pty).is_ok_and(|t| {
                t.local_modes.contains(LocalModes::ICANON)
                    && !t.local_modes.contains(LocalModes::ECHO)
            });
        if !text.is_empty() || hidden != s.hidden {
            s.hidden = hidden;
            responses.push(Response::ShellOutput {
                id: s.id,
                text,
                hidden,
            });
        }
        if let Some((when, status)) = s.ended
            && (closed || s.active.max(when).elapsed() > Duration::from_millis(200))
        {
            responses.push(Response::CommandFinished {
                id: s.id,
                result: Ok(status),
            });
            *slot = None;
        }
    });
}

/// Takes what a terminal acts on but doesn't print (escape sequences: colours,
/// titles) out of text that comes in pieces, which can end in the middle of
/// one or of a character.
#[derive(Default)]
pub struct Cleaner {
    state: State,
    /// The start of a character.
    partial: Vec<u8>,
}

#[derive(Clone, Copy, Default, PartialEq)]
enum State {
    #[default]
    Text,
    /// After Esc.
    Escape,
    /// `Esc [`: parameters, then a final character from `@` to `~`.
    Csi,
    /// `Esc ]`: up to a bell, or `Esc \`.
    Osc,
    OscEscape,
    /// `Esc (` and the like: one more character.
    Charset,
}

impl Cleaner {
    pub fn clean(&mut self, bytes: &[u8]) -> String {
        self.partial.extend_from_slice(bytes);
        let mut bytes = std::mem::take(&mut self.partial);
        if let Err(e) = std::str::from_utf8(&bytes)
            && bytes.len() - e.valid_up_to() < 4
            && e.error_len().is_none()
        {
            self.partial = bytes.split_off(e.valid_up_to());
        }
        let text = String::from_utf8_lossy(&bytes);
        text.chars().filter(|&c| self.prints(c)).collect()
    }

    fn prints(&mut self, c: char) -> bool {
        let (next, prints) = match (self.state, c) {
            (State::Osc, '\x1b') => (State::OscEscape, false),
            (State::Osc, '\x07') => (State::Text, false),
            (State::Osc, _) => (State::Osc, false),
            (State::OscEscape, '\\') => (State::Text, false),
            (_, '\x1b') => (State::Escape, false),
            (State::Escape | State::OscEscape, '[') => (State::Csi, false),
            (State::Escape | State::OscEscape, ']') => (State::Osc, false),
            (State::Escape | State::OscEscape, '(' | ')' | '*' | '+') => (State::Charset, false),
            (State::Escape | State::OscEscape | State::Charset, _) => (State::Text, false),
            (State::Csi, '@'..='~') => (State::Text, false),
            (State::Csi, _) => (State::Csi, false),
            (State::Text, c) => (State::Text, !matches!(c, '\0' | '\x07')),
        };
        self.state = next;
        prints
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_are_removed_from_pieces() {
        let whole =
            "\x1b]0;title\x07\x1b[1;32mmé\x1b[0m\x1b(B$ ls\x07\n\x1b]2;t\x1b\\ok".as_bytes();
        for piece in 1..whole.len() {
            let mut c = Cleaner::default();
            let text: String = whole.chunks(piece).map(|b| c.clean(b)).collect();
            assert_eq!(text, "mé$ ls\nok", "{piece}");
        }
    }

    /// Waits for the shell to write `what`, at most 10 seconds.
    fn until(out: &mut String, hidden: &mut bool, what: &str) -> Option<Option<i32>> {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(10) {
            let mut responses = Vec::new();
            poll(&mut responses);
            for r in responses {
                match r {
                    Response::ShellOutput {
                        text, hidden: h, ..
                    } => {
                        *out += &text;
                        *hidden = h;
                    }
                    Response::CommandFinished { result, .. } => return result.ok(),
                    _ => {}
                }
            }
            if !what.is_empty() && out.contains(what) {
                return None;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("no {what:?} in {out:?}");
    }

    /// Whatever the user's shell is, it keeps its variables between lines,
    /// `^C` stops what it runs but not it, and it ends with `exit`.
    #[test]
    fn a_shell_stays_between_lines() {
        let id = RequestId(7);
        assert!(run(id, 80).is_none());
        let (mut out, mut hidden) = (String::new(), false);
        // What's sent here isn't for the user's own history.
        send(id, "unset HISTFILE\n", 80);
        send(id, "cd /; echo $((40+2))a\n", 80);
        until(&mut out, &mut hidden, "42a");
        send(id, "echo $((40+3))b; sleep 60\n", 80);
        until(&mut out, &mut hidden, "43b");
        std::thread::sleep(Duration::from_millis(200));
        send(id, "\x03", 80);
        send(id, "pwd; tty; stty size; echo $((40+4))c\n", 100);
        until(&mut out, &mut hidden, "44c");
        assert!(out.contains("/\r\n/dev/"), "{out:?}");
        assert!(out.contains("24 100"), "{out:?}");
        assert!(!hidden);
        send(id, "stty -echo; echo $((40+5))d; read x; stty echo\n", 80);
        until(&mut out, &mut hidden, "45d");
        let start = Instant::now();
        while !hidden && start.elapsed() < Duration::from_secs(5) {
            let mut responses = Vec::new();
            poll(&mut responses);
            for r in responses {
                if let Response::ShellOutput { hidden: h, .. } = r {
                    hidden = h;
                }
            }
        }
        assert!(hidden);
        send(id, "secret\necho $((40+6))e\n", 80);
        until(&mut out, &mut hidden, "46e");
        assert!(!out.contains("secret"), "{out:?}");
        // Something left running doesn't keep it from ending.
        send(id, "sleep 3 & exit 3\n", 80);
        let status = until(&mut out, &mut hidden, "");
        assert_eq!(status, Some(Some(3)), "{out:?}");
        assert!(wait().is_none());
    }
}
