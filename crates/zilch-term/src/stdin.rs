//! Text piped in: `git log | zilch`. Standard input is the pipe then, so
//! the terminal is put in its place, for the keys and for the shells Zilch
//! starts; a thread reads the pipe, and [`poll`] hands what has arrived to
//! the editor a little at a time, so keys are still answered.

use std::cell::RefCell;
use std::fs::File;
use std::io::{self, IsTerminal, Read};
use std::process::Stdio;
use std::sync::mpsc::{Receiver, SyncSender, TryRecvError, sync_channel};
use std::time::{Duration, Instant};
use zilch_core::{IoError, IoErrorKind, Response};

/// How much is read at once, at most, and how many of those can wait for
/// the editor before the pipe does.
const PIECE: usize = 64 * 1024;
const WAITING: usize = 64;

/// How long to spend on what has arrived before looking at the keys again.
const SLICE: Duration = Duration::from_millis(30);

type Piece = io::Result<Vec<u8>>;

thread_local! {
    static PIECES: RefCell<Option<Receiver<Piece>>> = const { RefCell::new(None) };
}

/// Standard input, if it isn't the terminal, with the terminal put in its
/// place.
pub fn take() -> io::Result<Option<File>> {
    let stdin = io::stdin();
    if stdin.is_terminal() {
        return Ok(None);
    }
    #[cfg(unix)]
    {
        use std::os::fd::AsFd;
        let input = stdin.as_fd().try_clone_to_owned()?;
        rustix::stdio::dup2_stdin(terminal()?)?;
        Ok(Some(input.into()))
    }
    // crossterm reads keys from the console itself (`CONIN$`).
    #[cfg(windows)]
    {
        use std::os::windows::io::AsHandle;
        Ok(Some(stdin.as_handle().try_clone_to_owned()?.into()))
    }
}

/// The terminal, by its own name if it has one: macOS can't wait for keys
/// from `/dev/tty`.
#[cfg(unix)]
fn terminal() -> io::Result<File> {
    use std::os::unix::ffi::OsStrExt;
    let open = |path: &std::path::Path| File::options().read(true).write(true).open(path);
    let names = [
        rustix::termios::ttyname(io::stdout(), Vec::new()),
        rustix::termios::ttyname(io::stderr(), Vec::new()),
    ];
    names
        .iter()
        .flatten()
        .find_map(|n| open(std::ffi::OsStr::from_bytes(n.to_bytes()).as_ref()).ok())
        .map_or_else(|| open("/dev/tty".as_ref()), Ok)
}

/// Where a shell Zilch starts takes its input from: the terminal.
pub fn keyboard() -> Stdio {
    if cfg!(windows)
        && !io::stdin().is_terminal()
        && let Ok(console) = File::options().read(true).write(true).open("CONIN$")
    {
        return console.into();
    }
    Stdio::inherit()
}

/// Starts reading what [`take`] returned.
pub fn read(input: File) {
    let (tx, rx) = sync_channel(WAITING);
    PIECES.set(Some(rx));
    std::thread::spawn(move || read_lines(input, &tx));
}

/// Sends what's read in whole lines, as a character can be split between
/// one read and the next; the last may have no line break.
fn read_lines(mut input: impl Read, tx: &SyncSender<Piece>) {
    let mut buf = vec![0; PIECE];
    let mut rest = Vec::new();
    loop {
        match input.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                let read = &buf[..n];
                let Some(end) = read.iter().rposition(|&b| b == b'\n') else {
                    rest.extend_from_slice(read);
                    continue;
                };
                let mut lines = std::mem::take(&mut rest);
                lines.extend_from_slice(&read[..=end]);
                rest.extend_from_slice(&read[end + 1..]);
                if tx.send(Ok(lines)).is_err() {
                    return;
                }
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            // What Windows calls the other end closing the pipe.
            Err(e) if e.kind() == io::ErrorKind::BrokenPipe => break,
            Err(e) => {
                let _ = tx.send(Ok(rest));
                let _ = tx.send(Err(e));
                return;
            }
        }
    }
    let _ = tx.send(Ok(rest));
}

/// Whether there may be more to come.
pub fn reading() -> bool {
    PIECES.with_borrow(Option::is_some)
}

/// Hands over what has arrived. Returns whether it stopped for the keys'
/// sake, with more waiting.
pub fn poll(mut handle: impl FnMut(Response)) -> bool {
    PIECES.with_borrow_mut(|pieces| {
        let start = Instant::now();
        while let Some(rx) = pieces {
            if start.elapsed() > SLICE {
                return true;
            }
            // Those that are waiting go together.
            let mut bytes = Vec::new();
            let mut ended = None;
            while bytes.len() < PIECE * WAITING {
                match rx.try_recv() {
                    Ok(Ok(piece)) => bytes.extend(piece),
                    Ok(Err(e)) => {
                        ended = Some(Err(IoError {
                            kind: IoErrorKind::Other,
                            message: e.to_string(),
                        }));
                        break;
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        ended = Some(Ok(()));
                        break;
                    }
                }
            }
            let none = bytes.is_empty();
            if !none {
                handle(Response::InputRead { bytes });
            }
            if let Some(result) = ended {
                handle(Response::InputEnded { result });
                *pieces = None;
            } else if none {
                break;
            }
        }
        false
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gives its parts one read at a time.
    struct Parts(Vec<&'static [u8]>);

    impl Read for Parts {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.0.is_empty() {
                return Ok(0);
            }
            let part = self.0.remove(0);
            buf[..part.len()].copy_from_slice(part);
            Ok(part.len())
        }
    }

    #[test]
    fn lines_are_sent_whole() {
        let (tx, rx) = sync_channel(10);
        let e = "é\n".as_bytes();
        read_lines(Parts(vec![b"one\ntw", &e[..1], &e[1..], b"a\nb\nend"]), &tx);
        drop(tx);
        let sent: Vec<_> = rx.iter().map(Result::unwrap).collect();
        assert_eq!(sent, [&b"one\n"[..], "twé\n".as_bytes(), b"a\nb\n", b"end"]);
    }
}
