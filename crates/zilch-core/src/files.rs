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
        // Its old name is free, so it can keep it.
        self.buffers[b].name.clear();
        let name = self.unique_name(name_for_path(path));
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

impl Editor {
    /// The buffer's own file, read again: one edit, which undo takes back,
    /// and the buffer as saved; the cursor and the top on the same lines.
    pub(crate) fn revert_into(
        &mut self,
        b: BufferId,
        path: &str,
        result: Result<Vec<u8>, IoError>,
    ) -> CommandResult {
        let bytes = result.map_err(|_| CommandError::msg(format!("Can't read {path}")))?;
        if b != self.buffer_id() {
            return Err(CommandError::bell());
        }
        let (text, format) = encoding::decode(&bytes);
        let (line, top) = {
            let t = &self.buffers[b].text;
            (t.line_of(self.dot()), t.line_of(self.top()))
        };
        if text != self.text().to_string() {
            self.reload_text(&text);
            let t = &self.buffers[b].text;
            let last = t.line_count() - 1;
            let (dot, top) = (t.line_start(line.min(last)), t.line_start(top.min(last)));
            self.set_dot(dot);
            self.set_top(top);
            // After the cursor's back on its line, for redo to put it there.
            self.seal_groups();
        }
        let buffer = &mut self.buffers[b];
        buffer.format = format;
        let token = buffer.undo.mark_save_point();
        buffer.undo.saved_at(token);
        let had_checkpoint = buffer.checkpoint.exists;
        buffer.checkpoint = Default::default();
        buffer.checkpoint.edits = buffer.edits;
        if had_checkpoint {
            self.requests.push(Request::DeleteCheckpoint {
                path: path.to_string(),
            });
        }
        self.message = format!("Reverted to {path}");
        Ok(())
    }
}

/// New: `revert_buffer`.
pub fn revert_buffer(e: &mut Editor) -> CommandResult {
    let b = e.buffer_id();
    let buffer = &e.buffers[b];
    let Some(path) = buffer.path.clone().filter(|_| buffer.preview.is_none()) else {
        let name = &buffer.name;
        return Err(CommandError::msg(format!(
            "{name} has no file to revert to."
        )));
    };
    let id = e.new_request_id();
    e.requests.push(Request::ReadFile {
        id,
        path: path.clone(),
    });
    e.pending
        .insert(id, crate::editor::Pending::Revert { buffer: b, path });
    Ok(())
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
