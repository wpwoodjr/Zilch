//! Buffers: text plus every position that must move with edits (plan 3.3).

use crate::encoding::FileFormat;
use crate::text::Text;
use slotmap::{SlotMap, new_key_type};

new_key_type! {
    pub struct BufferId;
    /// A position stored in a buffer: a mark, or a window's cursor or top line.
    pub struct PosId;
}

/// A change to a buffer's text. All edits go through [`Buffer::apply`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    Insert { at: usize, text: String },
    Delete { start: usize, end: usize },
}

/// Whether the buffer's file has been read yet (the original's
/// `bu_modified = 2`, "file not read yet").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadState {
    Ready,
    Reading,
    /// The file exists but couldn't be read. Writing is refused, so an empty
    /// buffer can never overwrite it.
    ReadFailed,
}

#[derive(Debug)]
pub struct Buffer {
    pub name: String,
    /// The file it was read from and is written to. Opaque: supplied by the
    /// front end.
    pub path: Option<String>,
    pub text: Text,
    pub format: FileFormat,
    pub modified: bool,
    pub load_state: LoadState,
    positions: SlotMap<PosId, usize>,
}

impl Buffer {
    pub fn new(name: impl Into<String>, path: Option<String>) -> Self {
        Buffer {
            name: name.into(),
            path,
            text: Text::default(),
            format: FileFormat::default(),
            modified: false,
            load_state: LoadState::Ready,
            positions: SlotMap::with_key(),
        }
    }

    pub fn len(&self) -> usize {
        self.text.len()
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn new_position(&mut self, pos: usize) -> PosId {
        let pos = pos.min(self.len());
        self.positions.insert(pos)
    }

    pub fn remove_position(&mut self, id: PosId) {
        self.positions.remove(id);
    }

    pub fn pos(&self, id: PosId) -> usize {
        self.positions.get(id).copied().unwrap_or(0)
    }

    pub fn set_pos(&mut self, id: PosId, pos: usize) {
        let pos = pos.min(self.len());
        if let Some(p) = self.positions.get_mut(id) {
            *p = pos;
        }
    }

    /// Replaces the whole text, as when a file is read. Every position moves
    /// to the start; the buffer becomes unmodified.
    pub fn set_text(&mut self, text: &str, format: FileFormat) {
        self.text = Text::new(text);
        self.format = format;
        self.modified = false;
        for p in self.positions.values_mut() {
            *p = 0;
        }
    }

    /// The single choke point for every change to the text: updates the text,
    /// every position, and the modified state.
    pub fn apply(&mut self, change: &Change) {
        match *change {
            Change::Insert { at, ref text } => {
                let at = at.min(self.len());
                let n = text.chars().count();
                if n == 0 {
                    return;
                }
                self.text.insert(at, text);
                // Positions at the insertion point stay before the new text.
                for p in self.positions.values_mut() {
                    if *p > at {
                        *p += n;
                    }
                }
            }
            Change::Delete { start, end } => {
                let end = end.min(self.len());
                let start = start.min(end);
                if start == end {
                    return;
                }
                self.text.remove(start..end);
                for p in self.positions.values_mut() {
                    if *p >= end {
                        *p -= end - start;
                    } else if *p > start {
                        *p = start;
                    }
                }
            }
        }
        self.modified = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_follow_edits() {
        let mut b = Buffer::new("t", None);
        b.set_text("hello world", FileFormat::default());
        let before = b.new_position(2);
        let at = b.new_position(5);
        let after = b.new_position(8);
        b.apply(&Change::Insert {
            at: 5,
            text: ",".into(),
        });
        assert_eq!(b.text.to_string(), "hello, world");
        assert_eq!((b.pos(before), b.pos(at), b.pos(after)), (2, 5, 9));
        assert!(b.modified);

        b.apply(&Change::Delete { start: 1, end: 7 });
        assert_eq!(b.text.to_string(), "hworld");
        assert_eq!((b.pos(before), b.pos(at), b.pos(after)), (1, 1, 3));
    }
}
