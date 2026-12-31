//! New: noticing files changed outside Zilch (plan section 3.9). Every five
//! seconds while the terminal has focus, at once when it gets it back, and
//! on going to another buffer, the front end is asked how each file Zilch
//! has read or written is now (`Request::CheckFiles`), and that's compared
//! with how it was then (`Buffer::disk`). One that's changed is read again
//! if its buffer isn't modified, as one change undo takes back
//! (`Buffer::reload`); if it is, saving it asks first. Each save looks
//! at the file first too. Polling rather than
//! the system's notifications, which need the same comparing and don't
//! come at all from some places (WSL's `/mnt`, network drives).

use crate::buffer::{BufferId, LoadState, Outside};
use crate::commands::CommandResult;
use crate::editor::{Editor, Pending, Then};
use crate::encoding;
use crate::requests::{FileStamp, IoError, IoErrorKind, Request, RequestId};

/// How often to look, in milliseconds.
const EVERY: u64 = 5000;

/// Files bigger than this aren't read again by themselves, in bytes.
const LIMIT: u64 = 16 << 20;

#[derive(Debug)]
pub(crate) struct Watch {
    /// Files are looked at: not where the front end has none.
    on: bool,
    /// The terminal has focus: it's only looked while it has.
    focused: bool,
    /// When to look next, on the front end's clock: now, if not set.
    due: Option<u64>,
    /// The question asked and not yet answered, and its files.
    asked: Option<(RequestId, Vec<String>)>,
    /// Asked before saving a buffer: the file it's to be written to.
    saving: Option<(RequestId, BufferId, String, Then)>,
    /// The buffer whose file was just found unchanged, or that's to be
    /// written over all the same: the next write of it doesn't look again.
    pub(crate) cleared: Option<BufferId>,
}

impl Default for Watch {
    fn default() -> Self {
        Watch {
            on: true,
            focused: true,
            due: None,
            asked: None,
            saving: None,
            cleared: None,
        }
    }
}

impl Editor {
    /// Whether to look for files changed outside: yes unless the front end
    /// says not.
    pub fn set_watch_files(&mut self, on: bool) {
        self.outside.on = on;
    }

    /// The files to look at: those read or written, once each.
    fn watched(&self) -> Vec<String> {
        let mut paths: Vec<String> = self
            .buffers
            .values()
            .filter(|b| b.disk.is_some() && b.load_state == LoadState::Ready)
            .filter_map(|b| b.path.clone())
            .chain(self.diff_files())
            .collect();
        paths.sort();
        paths.dedup();
        paths
    }

    /// When to look next, if there's anything to look at.
    pub(crate) fn check_files_wakeup(&self) -> Option<u64> {
        let w = &self.outside;
        if !w.on || !w.focused || w.asked.is_some() || self.watched().is_empty() {
            return None;
        }
        Some(w.due.unwrap_or(self.now))
    }

    /// Looks, if it's time.
    pub(crate) fn check_files_due(&mut self) {
        let w = &self.outside;
        if !w.on || !w.focused || w.asked.is_some() || w.due.is_some_and(|d| self.now < d) {
            return;
        }
        self.outside.due = Some(self.now + EVERY);
        let paths = self.watched();
        if paths.is_empty() {
            return;
        }
        let id = self.new_request_id();
        self.requests.push(Request::CheckFiles {
            id,
            paths: paths.clone(),
        });
        self.outside.asked = Some((id, paths));
    }

    /// Looks at the next tick, as on going to another buffer.
    pub(crate) fn check_files_soon(&mut self) {
        self.outside.due = Some(self.now);
    }

    /// The terminal gained or lost focus: while it hasn't focus, no
    /// looking (`<FocusGained>` looks at once, by `check_changed_files`).
    pub(crate) fn focus_changed(&mut self, gained: bool) {
        self.outside.focused = gained;
    }

    /// `check_changed_files`: looks now for files changed outside Zilch
    /// (for `<FocusGained>`), rather than at the next time it would.
    pub(crate) fn check_changed_files(&mut self) -> CommandResult {
        self.check_files_soon();
        self.check_files_due();
        Ok(())
    }

    /// Before saving buffer `b`: whether its file needs looking at first,
    /// having been read or written and not looked at just now. If so, it's
    /// asked about, and saved once the answer comes.
    pub(crate) fn check_before_saving(&mut self, b: BufferId, path: &str, then: Then) -> bool {
        if !self.outside.on || self.buffers[b].disk.is_none() {
            return false;
        }
        let id = self.new_request_id();
        self.requests.push(Request::CheckFiles {
            id,
            paths: vec![path.to_string()],
        });
        self.outside.saving = Some((id, b, path.to_string(), then));
        true
    }

    /// The answer to that: saved if it's as it was, or gone; asked about if
    /// it's changed.
    fn checked_before_saving(
        &mut self,
        b: BufferId,
        path: String,
        then: Then,
        stamp: Option<Result<FileStamp, IoError>>,
    ) {
        let Some(buffer) = self.buffers.get_mut(b) else {
            return;
        };
        if let Some(Ok(s)) = stamp
            && buffer.disk != Some(s)
        {
            buffer.outside = Outside::Changed;
        } else {
            self.outside.cleared = Some(b);
        }
        if let Err(e) = self.write_buffer_to(b, path, false, then) {
            self.fail(e);
        }
    }

    /// The answer: how each file is now.
    pub(crate) fn files_checked(&mut self, id: RequestId, stamps: Vec<Result<FileStamp, IoError>>) {
        if let Some((_, b, path, then)) = self.outside.saving.take_if(|(s, ..)| *s == id) {
            let stamp = stamps.into_iter().next();
            self.checked_before_saving(b, path, then, stamp);
            return;
        }
        let Some((asked, paths)) = self.outside.asked.take_if(|(a, _)| *a == id) else {
            return;
        };
        debug_assert_eq!(asked, id);
        for (path, stamp) in paths.iter().zip(stamps) {
            self.diff_file_checked(path, &stamp);
            let of_it: Vec<BufferId> = self
                .buffers
                .iter()
                .filter(|(_, b)| b.path.as_ref() == Some(path) && b.disk.is_some())
                .filter(|(_, b)| b.load_state == LoadState::Ready)
                .map(|(id, _)| id)
                .collect();
            for b in of_it {
                self.compare(b, path, &stamp);
            }
        }
    }

    /// One buffer's file, as it is now.
    fn compare(&mut self, b: BufferId, path: &str, stamp: &Result<FileStamp, IoError>) {
        let reading = |p: &Pending| matches!(p, Pending::Reload { buffer, .. } if *buffer == b);
        if self.pending.values().any(reading) {
            return;
        }
        let buffer = &mut self.buffers[b];
        let name = buffer.name.clone();
        match stamp {
            Ok(s) if buffer.disk == Some(*s) => {
                if buffer.outside == Outside::Gone {
                    buffer.outside = Outside::Same;
                }
            }
            Ok(s) if !buffer.is_modified() && s.len <= LIMIT => {
                let id = self.new_request_id();
                self.requests.push(Request::ReadFile {
                    id,
                    path: path.to_string(),
                });
                self.pending.insert(
                    id,
                    Pending::Reload {
                        buffer: b,
                        path: path.to_string(),
                    },
                );
            }
            Ok(_) => {
                if buffer.outside != Outside::Changed {
                    buffer.outside = Outside::Changed;
                    self.message = match buffer.is_modified() {
                        true => {
                            format!("{name} has changed on disk too: saving it will ask first.")
                        }
                        false => format!(
                            "{name} has changed on disk, but it's too big to read again by itself."
                        ),
                    };
                }
            }
            Err(IoError {
                kind: IoErrorKind::NotFound,
                ..
            }) => {
                if buffer.outside != Outside::Gone {
                    buffer.outside = Outside::Gone;
                    self.message = format!("{name}'s file is gone from disk.");
                }
            }
            Err(_) => {}
        }
    }

    /// The file read again: in place of the buffer's text, unless it's been
    /// changed in the meantime. A file that can't be read is left, to be
    /// looked at again.
    pub(crate) fn reload_from_outside(
        &mut self,
        b: BufferId,
        path: &str,
        result: Result<Vec<u8>, IoError>,
    ) {
        let Some(buffer) = self.buffers.get_mut(b) else {
            return;
        };
        let Ok(bytes) = result else {
            return;
        };
        if buffer.path.as_deref() != Some(path) {
            return;
        }
        let name = buffer.name.clone();
        if buffer.is_modified() {
            buffer.outside = Outside::Changed;
            self.message = format!("{name} has changed on disk too: saving it will ask first.");
            return;
        }
        let (text, format) = encoding::decode(&bytes);
        if text != buffer.text.to_string() {
            self.seal_groups();
            let buffer = &mut self.buffers[b];
            buffer.reload(&text, format, self.change_marks);
            // Said of what happened, not as an order (the user's).
            self.message = format!("{name} was re-read because it changed on disk.");
        }
        let buffer = &mut self.buffers[b];
        buffer.format = format;
        buffer.disk = self.stamp;
        buffer.outside = Outside::Same;
        let had_checkpoint = buffer.checkpoint.exists;
        buffer.checkpoint = Default::default();
        buffer.checkpoint.edits = buffer.edits;
        if had_checkpoint {
            self.requests.push(Request::DeleteCheckpoint {
                path: path.to_string(),
            });
        }
    }
}
