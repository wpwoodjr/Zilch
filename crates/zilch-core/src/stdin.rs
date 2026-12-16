//! Standard input (new): text piped in (`git log | zilch`), in a buffer of
//! its own that starts in readonly mode. It's shown as it arrives, so input
//! that's slow, or never ends (`tail -f`), can be read meanwhile.
//!
//! The front end reads it, and hands over whole lines ([`Response::InputRead`]
//! (crate::Response::InputRead)), then says it has ended.

use crate::buffer::{Buffer, BufferId};
use crate::editor::Editor;
use crate::encoding::{self, Encoding, LineEnding};
use crate::requests::IoError;

/// Stands for standard input among the files to open.
pub const STANDARD_INPUT: &str = "-";

/// The buffer's name.
const NAME: &str = "stdin";

impl Editor {
    /// The buffer standard input goes to, made the first time.
    pub(crate) fn input_buffer(&mut self) -> BufferId {
        if let Some(b) = self.standard_input {
            return b;
        }
        let name = self.unique_name(NAME);
        let b = self.add_buffer(Buffer::new(name, None));
        self.standard_input = Some(b);
        self.start_readonly(b);
        b
    }

    /// Whether `b` is standard input, not written to a file since.
    pub(crate) fn is_input(&self, b: BufferId) -> bool {
        self.standard_input == Some(b) && self.buffers[b].path.is_none()
    }

    /// More of standard input: whole lines, but for the last of it.
    pub(crate) fn input_read(&mut self, bytes: &[u8]) {
        let Some(b) = self.standard_input else {
            return;
        };
        let first = self.buffers[b].edits == 0;
        let (mut text, format) = encoding::decode(bytes);
        let buffer = &mut self.buffers[b];
        if first {
            buffer.format = format;
        } else {
            if buffer.format.encoding != format.encoding {
                // Some of each: saved in the one that has every character.
                buffer.format.encoding = Encoding::Utf8;
            }
            if buffer.format.line_ending != format.line_ending
                && format.line_ending == LineEnding::Crlf
            {
                // Only some lines end in CRLF: as in a file, the CRs stay.
                text = text.replace('\n', "\r\n");
            }
        }
        let end = buffer.len();
        buffer.append_unrecorded(&text);
        if buffer.path.is_some() {
            // Written to a file already, which hasn't this in it.
            buffer.undo.forget_save_point();
        }
        // A cursor at the very end follows, as in the Session log, unless
        // it's there to type.
        if end > 0 && self.in_nowrite_map(b) {
            let new_end = self.buffers[b].len();
            let followers: Vec<_> = self
                .windows
                .values()
                .filter(|w| w.buffer == b && self.buffers[b].pos(w.dot) == end)
                .map(|w| w.dot)
                .collect();
            for dot in followers {
                self.buffers[b].set_pos(dot, new_end);
            }
        }
        // With no name to tell its language by, its first line may.
        if first
            && self.buffers[b].language == 0
            && let Some(lang) = self.language_by_first_line(&self.buffers[b].text)
        {
            self.set_language(b, lang);
        }
    }

    /// The end of standard input.
    pub(crate) fn input_ended(&mut self, result: Result<(), IoError>) {
        let Some(b) = self.standard_input else {
            return;
        };
        match result {
            Err(e) => self.message = format!("Can't read standard input: {}", e.message),
            Ok(()) if self.buffers[b].edits == 0 => {
                self.message = "There was nothing on standard input.".into();
            }
            Ok(()) => {}
        }
    }
}
