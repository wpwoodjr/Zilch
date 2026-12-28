//! The system clipboard, through the system's own tools where there are
//! some (new; the user's, 2026-12-28). Zilch also sends OSC 52 for a copy,
//! which reaches the clipboard of the terminal's machine, even over ssh;
//! but some terminals ignore it (macOS's Terminal, the Pixel's Linux
//! Terminal), and none lets a program read the clipboard back, which the
//! tools do, for `^V`. Over ssh the tools would be the far machine's, so
//! they aren't used there.
//!
//! The tools run one at a time on a thread of their own, so that a paste
//! straight after a copy reads what was copied.

use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::sync::mpsc::{self, Sender};
use std::time::{Duration, Instant};

/// How long a tool has before Zilch gives up on it.
const WAIT: Duration = Duration::from_secs(2);

static JOBS: OnceLock<Option<Sender<Job>>> = OnceLock::new();

enum Job {
    Copy(String),
    Paste(Sender<Option<String>>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(windows, allow(dead_code))]
enum Tool {
    /// `wl-copy` and `wl-paste`, from wl-clipboard.
    Wayland,
    Xclip,
    Xsel,
    /// `pbcopy` and `pbpaste`.
    Mac,
    /// The clipboard itself, with no tool.
    #[cfg(windows)]
    Windows,
}

/// Finds the tools and starts their thread. True if the clipboard can be
/// read.
pub fn start() -> bool {
    JOBS.get_or_init(|| {
        let tool = find(&|name| std::env::var_os(name), &on_path)?;
        let (jobs, todo) = mpsc::channel();
        std::thread::spawn(move || {
            for job in todo {
                match job {
                    Job::Copy(text) => copy_with(tool, &text),
                    Job::Paste(reply) => {
                        let _ = reply.send(paste_with(tool));
                    }
                }
            }
        });
        Some(jobs)
    })
    .is_some()
}

/// Puts text on the clipboard, if there's a tool, while Zilch goes on.
pub fn copy(text: String) {
    if let Some(Some(jobs)) = JOBS.get() {
        let _ = jobs.send(Job::Copy(text));
    }
}

/// The clipboard's text, once any copy before has finished; `None` if
/// there's no tool, or it failed, or the clipboard holds no text.
pub fn paste() -> Option<String> {
    let jobs = JOBS.get()?.as_ref()?;
    let (reply, answer) = mpsc::channel();
    jobs.send(Job::Paste(reply)).ok()?;
    answer.recv_timeout(WAIT * 2).ok().flatten()
}

/// Which tool there is: on Windows the clipboard itself, on a Mac
/// `pbcopy`, elsewhere wl-clipboard where there's a Wayland display, else
/// `xclip` or `xsel` where there's an X one. None over ssh.
fn find(
    var: &dyn Fn(&str) -> Option<std::ffi::OsString>,
    on_path: &dyn Fn(&str) -> bool,
) -> Option<Tool> {
    if ["SSH_CONNECTION", "SSH_CLIENT", "SSH_TTY"]
        .iter()
        .any(|v| var(v).is_some())
    {
        return None;
    }
    if cfg!(windows) {
        return windows_tool();
    }
    if cfg!(target_os = "macos") {
        return on_path("pbcopy").then_some(Tool::Mac);
    }
    // wl-copy finds `wayland-0` when WAYLAND_DISPLAY isn't set.
    let wayland = var("WAYLAND_DISPLAY").is_some()
        || var("XDG_RUNTIME_DIR")
            .is_some_and(|dir| std::path::Path::new(&dir).join("wayland-0").exists());
    if wayland && on_path("wl-copy") && on_path("wl-paste") {
        return Some(Tool::Wayland);
    }
    if var("DISPLAY").is_some() {
        if on_path("xclip") {
            return Some(Tool::Xclip);
        }
        if on_path("xsel") {
            return Some(Tool::Xsel);
        }
    }
    None
}

#[cfg(windows)]
fn windows_tool() -> Option<Tool> {
    Some(Tool::Windows)
}

#[cfg(not(windows))]
fn windows_tool() -> Option<Tool> {
    None
}

fn on_path(name: &str) -> bool {
    std::env::var_os("PATH")
        .is_some_and(|path| std::env::split_paths(&path).any(|dir| dir.join(name).is_file()))
}

/// The commands that copy and that paste.
fn commands(tool: Tool) -> (&'static [&'static str], &'static [&'static str]) {
    match tool {
        Tool::Wayland => (
            &["wl-copy", "--type", "text/plain;charset=utf-8"],
            &["wl-paste", "--no-newline", "--type", "text"],
        ),
        Tool::Xclip => (
            &["xclip", "-selection", "clipboard", "-in"],
            &[
                "xclip",
                "-selection",
                "clipboard",
                "-out",
                "-target",
                "UTF8_STRING",
            ],
        ),
        Tool::Xsel => (
            &["xsel", "--clipboard", "--input"],
            &["xsel", "--clipboard", "--output"],
        ),
        Tool::Mac => (&["pbcopy"], &["pbpaste"]),
        #[cfg(windows)]
        Tool::Windows => (&[], &[]),
    }
}

fn copy_with(tool: Tool, text: &str) {
    #[cfg(windows)]
    if tool == Tool::Windows {
        let _ = clipboard_win::set_clipboard_string(text);
        return;
    }
    let (copy, _) = commands(tool);
    // wl-copy, xclip and xsel stay on in the background to hold what was
    // copied, so their output goes nowhere, to be finished with.
    let Ok(mut child) = Command::new(copy[0])
        .args(&copy[1..])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return;
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(text.as_bytes());
    }
    let start = Instant::now();
    while start.elapsed() < WAIT {
        if let Ok(Some(_)) = child.try_wait() {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let _ = child.kill();
    let _ = child.wait();
}

fn paste_with(tool: Tool) -> Option<String> {
    #[cfg(windows)]
    if tool == Tool::Windows {
        return clipboard_win::get_clipboard_string().ok();
    }
    let (_, paste) = commands(tool);
    let mut child = Command::new(paste[0])
        .args(&paste[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut stdout = child.stdout.take()?;
    let (done, read) = mpsc::channel();
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = done.send(stdout.read_to_end(&mut bytes).map(|_| bytes));
    });
    let bytes = match read.recv_timeout(WAIT) {
        Ok(Ok(bytes)) => bytes,
        _ => {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
    };
    // Nothing copied, or nothing as text, is a failure.
    child
        .wait()
        .ok()?
        .success()
        .then(|| String::from_utf8(bytes).ok())
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;

    fn found(vars: &[(&str, &str)], tools: &[&str]) -> Option<Tool> {
        let var = |name: &str| {
            vars.iter()
                .find(|(n, _)| *n == name)
                .map(|(_, v)| OsString::from(v))
        };
        find(&var, &|name| tools.contains(&name))
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn the_tool_for_the_display() {
        let wl = ["wl-copy", "wl-paste", "xclip", "xsel"];
        assert_eq!(
            found(&[("WAYLAND_DISPLAY", "wayland-1")], &wl),
            Some(Tool::Wayland)
        );
        // X, with wl-clipboard but no Wayland display.
        let x = [("DISPLAY", ":0"), ("XDG_RUNTIME_DIR", "/nowhere")];
        assert_eq!(found(&x, &wl), Some(Tool::Xclip));
        assert_eq!(found(&x, &["xsel"]), Some(Tool::Xsel));
        assert_eq!(found(&x, &[]), None);
        assert_eq!(found(&[], &wl), None);
    }

    #[test]
    fn none_over_ssh() {
        let tools = ["wl-copy", "wl-paste", "xclip", "xsel", "pbcopy"];
        for ssh in ["SSH_CONNECTION", "SSH_CLIENT", "SSH_TTY"] {
            let vars = [(ssh, "x"), ("WAYLAND_DISPLAY", "w"), ("DISPLAY", ":0")];
            assert_eq!(found(&vars, &tools), None, "{ssh}");
        }
    }
}
