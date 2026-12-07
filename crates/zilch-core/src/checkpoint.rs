//! Checkpoints (plan section 1): a buffer changed since its last checkpoint
//! is written to its checkpoint file once the interval has passed, at the
//! next short pause in typing. The front end names the file (`.~FILENAME`
//! beside the file). Saving deletes it; `--recover` reads it back.

use crate::buffer::LoadState;
use crate::commands::CommandResult;
use crate::editor::Editor;
use crate::encoding::{self, Encoding, FileFormat};
use crate::requests::Request;

/// How long typing must pause before a checkpoint is written, in
/// milliseconds, so writing never interrupts a burst of typing.
pub const PAUSE: u64 = 1000;

impl Editor {
    /// After input: a buffer changed since its last checkpoint gets one due
    /// after the interval. One that's back to its saved state loses it.
    pub(crate) fn arm_checkpoints(&mut self) {
        let (now, interval) = (self.now, self.checkpoint_interval);
        let mut delete = Vec::new();
        for b in self.buffers.values_mut() {
            let Some(path) = &b.path else { continue };
            if b.load_state != LoadState::Ready {
                continue;
            }
            if !b.is_modified() {
                if b.checkpoint.exists {
                    delete.push(path.clone());
                }
                b.checkpoint = Default::default();
                b.checkpoint.edits = b.edits;
            } else if b.edits != b.checkpoint.edits && b.checkpoint.due.is_none() {
                b.checkpoint.due = Some(now + interval);
            }
        }
        for path in delete {
            self.request(Request::DeleteCheckpoint { path });
        }
    }

    /// Writes the checkpoints that are due, if typing has paused.
    pub(crate) fn checkpoint_due(&mut self) {
        if self.now < self.last_input + PAUSE {
            return;
        }
        let now = self.now;
        let due: Vec<_> = self
            .buffers
            .iter()
            .filter(|(_, b)| b.checkpoint.due.is_some_and(|d| d <= now))
            .map(|(id, _)| id)
            .collect();
        for id in due {
            self.write_checkpoint(id);
        }
    }

    pub(crate) fn checkpoint_wakeup(&self) -> Option<u64> {
        let pause_ends = self.last_input + PAUSE;
        self.buffers
            .values()
            .filter_map(|b| b.checkpoint.due)
            .map(|d| d.max(pause_ends))
            .min()
    }

    fn write_checkpoint(&mut self, id: crate::buffer::BufferId) {
        let b = &mut self.buffers[id];
        let Some(path) = b.path.clone() else { return };
        // A character the file's encoding can't hold mustn't lose the
        // checkpoint: write it as UTF-8 instead.
        let bytes = encoding::encode(b.text.chunks(), b.format).unwrap_or_else(|_| {
            let utf8 = FileFormat {
                encoding: Encoding::Utf8,
                ..b.format
            };
            encoding::encode(b.text.chunks(), utf8).unwrap_or_default()
        });
        b.checkpoint.exists = true;
        b.checkpoint.edits = b.edits;
        b.checkpoint.due = None;
        self.request(Request::WriteCheckpoint { path, bytes });
    }

    /// On a deliberate exit, checkpoints of changes the user chose not to
    /// save are deleted.
    pub(crate) fn delete_checkpoints(&mut self) {
        let paths: Vec<String> = self
            .buffers
            .values_mut()
            .filter(|b| b.checkpoint.exists)
            .filter_map(|b| {
                b.checkpoint.exists = false;
                b.path.clone()
            })
            .collect();
        for path in paths {
            self.request(Request::DeleteCheckpoint { path });
        }
    }

    /// Writes checkpoints for every modified buffer now, as in an emergency
    /// (the terminal closing). Returns how many.
    pub fn checkpoint_all(&mut self) -> usize {
        let ids: Vec<_> = self
            .buffers
            .iter()
            .filter(|(_, b)| {
                b.path.is_some() && b.is_modified() && b.load_state == LoadState::Ready
            })
            .map(|(id, _)| id)
            .collect();
        for &id in &ids {
            self.write_checkpoint(id);
        }
        ids.len()
    }
}

/// `!` or `1!`: checkpoints the modified files now; `n!` sets the interval
/// to n seconds (originally n commands; `ZHELP`: "If n=1 or omitted,
/// checkpoint all files").
pub fn checkpoint_modified_files(e: &mut Editor) -> CommandResult {
    let n = e.count_arg() as u64;
    if n > 1 {
        e.checkpoint_interval = n * 1000;
        e.set_message(&format!(
            "A checkpoint will be written {n} seconds after a change."
        ));
    } else {
        let n = e.checkpoint_all();
        let s = if n == 1 { "" } else { "s" };
        e.set_message(&format!("Checkpointed {n} file{s}."));
    }
    Ok(())
}
