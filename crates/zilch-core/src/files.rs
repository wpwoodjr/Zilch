//! Reading and writing named files (the original's `FILEIO.RAT`): `wr`,
//! `wi` and `ww`.

use crate::buffer::BufferId;
use crate::commands::{CommandError, CommandResult};
use crate::editor::{Editor, Then};
use crate::encoding;
use crate::prompt::Purpose;
use crate::requests::{IoError, Request};
use crate::windows::name_for_path;

impl Editor {
    /// After `ww`: the buffer belongs to `path` now, named after it.
    pub(crate) fn rename_to_file(&mut self, b: BufferId, path: &str) {
        let old_name = std::mem::take(&mut self.buffers[b].name);
        let base = name_for_path(path);
        let name = if old_name.to_lowercase() == base.to_lowercase() {
            old_name
        } else {
            self.unique_name(base)
        };
        let buffer = &mut self.buffers[b];
        buffer.name = name;
        // The checkpoint was for the old file.
        if buffer.checkpoint.exists
            && let Some(old) = buffer.path.replace(path.to_string())
        {
            buffer.checkpoint.exists = false;
            self.request(Request::DeleteCheckpoint { path: old });
        } else {
            buffer.path = Some(path.to_string());
        }
    }

    /// A file read for `wr` (replacing the text) or `wi` (inserting it at
    /// the cursor, between the marks).
    pub(crate) fn read_into(
        &mut self,
        b: BufferId,
        path: &str,
        result: Result<Vec<u8>, IoError>,
        insert: bool,
    ) -> CommandResult {
        let bytes = result.map_err(|e| {
            CommandError::msg(match e.kind {
                crate::requests::IoErrorKind::IsFolder => {
                    format!("{path} is a folder, not a file.")
                }
                _ => format!("Can't read {path}"),
            })
        })?;
        if b != self.buffer_id() {
            return Err(CommandError::bell());
        }
        let (text, _) = encoding::decode(&bytes);
        if insert {
            // FILEIO.RAT:78-96: the marks go round the new text and the
            // cursor stays at its start.
            let start = self.dot();
            self.insert_text(&text);
            let end = self.dot();
            let buffer = self.current_buffer();
            buffer.set_mark(0, start);
            buffer.set_mark(1, end);
            self.set_dot(start);
        } else {
            // FILEIO.RAT:7-30: the marks go; the file name stays.
            let len = self.text().len();
            self.replace(0, len, &text);
            self.current_buffer().clear_marks();
            self.set_dot(0);
            self.set_top(0);
        }
        self.seal_groups();
        Ok(())
    }
}

/// `wr`
pub fn read_named_file(e: &mut Editor) -> CommandResult {
    let b = e.buffer_id();
    e.ask("Read from file: ", Purpose::ReadFile(b));
    Ok(())
}

/// `wi`
pub fn insert_named_file(e: &mut Editor) -> CommandResult {
    let b = e.buffer_id();
    e.ask("Insert file: ", Purpose::InsertFile(b));
    Ok(())
}

/// `ww`
pub fn write_named_file(e: &mut Editor) -> CommandResult {
    let buffer = e.buffer_id();
    e.ask(
        "Write to file: ",
        Purpose::WriteAs {
            buffer,
            then: Then::Nothing,
        },
    );
    Ok(())
}
