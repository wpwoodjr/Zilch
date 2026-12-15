//! The prompt line (the original's `PROMPT.BND`): a one-line editor on the
//! message line, with recall of earlier answers.

use crate::bindings::Mode;
use crate::buffer::BufferId;
use crate::editor::Then;
use crate::word;

/// Answers remembered for recall (`WOOD/NEW.DOC`, 17-Nov-1986).
pub const RECALL_LINES: usize = 5;

/// What to do with the answer. Holds only IDs, checked again on resuming.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// "Save file [Y/n]?" while exiting.
    ExitSave(BufferId),
    /// "Save 3 files before exiting [y/n]?"
    ExitAll,
    /// `^P`: the file to write the region of this buffer to.
    WriteRegion(BufferId),
    /// `/` and `\\`: the string to search for.
    Search {
        forward: bool,
        count: usize,
    },
    /// `c`: the string to replace, then what to replace it with.
    ReplaceOld {
        count: usize,
    },
    ReplaceNew {
        count: usize,
    },
    /// `wv` (in a new window) and `wc`.
    VisitFile {
        new_window: bool,
    },
    /// `wb` (in a new window) and `wx`.
    VisitBuffer {
        new_window: bool,
    },
    /// `wr`: replace the buffer's text with a file's.
    ReadFile(BufferId),
    /// `wi`: insert a file at the cursor.
    InsertFile(BufferId),
    /// `#`: the page to go to.
    Page,
    /// `goto_line`: the line to go to.
    Line,
    /// `wm`: the buffer's language.
    Language,
    /// `xdcl`: a shell command.
    ShellCommand,
    /// `xw` and `xg`: the macro file.
    MacroFile {
        write: bool,
    },
    /// `ww`, or writing a buffer that has no file: the file to write it to,
    /// which becomes its file.
    WriteAs {
        buffer: BufferId,
        then: Then,
    },
}

#[derive(Clone, Debug)]
pub struct Prompt {
    pub label: String,
    pub text: Vec<char>,
    pub cursor: usize,
    pub purpose: Purpose,
    /// The mode to return to.
    pub return_mode: Mode,
    /// Which recall entry is shown: an index into the recall list, or its
    /// length for the new, empty entry.
    recall_index: usize,
    /// After `^@`: the answer is being typed by the user, even in the middle
    /// of a macro, until Return (`WOOD/NEW.DOC`, Feb 27, 1987).
    pub from_user: bool,
    /// New: the answers there are, for a menu of them (menu.rs), and which
    /// Return alone gives. None: there's no menu.
    pub choices: Vec<String>,
    pub current: usize,
}

impl Prompt {
    pub fn new(label: &str, purpose: Purpose, return_mode: Mode, recall: &Recall) -> Self {
        Prompt {
            label: label.into(),
            text: Vec::new(),
            cursor: 0,
            purpose,
            return_mode,
            recall_index: recall.entries.len(),
            from_user: false,
            choices: Vec::new(),
            current: 0,
        }
    }

    pub fn answer(&self) -> String {
        self.text.iter().collect()
    }

    pub fn insert(&mut self, c: char) {
        self.text.insert(self.cursor, c);
        self.cursor += 1;
    }

    pub fn delete_previous(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
            self.text.remove(self.cursor);
        }
    }

    pub fn delete_next(&mut self) {
        if self.cursor < self.text.len() {
            self.text.remove(self.cursor);
        }
    }

    pub fn delete_previous_word(&mut self) {
        let end = self.cursor;
        self.word_left();
        self.text.drain(self.cursor..end);
    }

    pub fn delete_next_word(&mut self) {
        let start = self.cursor;
        self.word_right();
        self.text.drain(start..self.cursor);
        self.cursor = start;
    }

    /// By words, as in the text.
    pub fn word_left(&mut self) {
        self.cursor = word::previous(|i| self.text.get(i).copied(), self.cursor, true);
    }

    pub fn word_right(&mut self) {
        self.cursor = word::next(|i| self.text.get(i).copied(), self.cursor, true);
    }

    pub fn kill_to_beginning(&mut self) {
        self.text.drain(..self.cursor);
        self.cursor = 0;
    }

    pub fn left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub fn right(&mut self) {
        self.cursor = (self.cursor + 1).min(self.text.len());
    }

    pub fn home(&mut self) {
        self.cursor = 0;
    }

    pub fn end(&mut self) {
        self.cursor = self.text.len();
    }

    /// Shows the previous recall entry; before the oldest comes the empty
    /// new entry again.
    pub fn recall_previous(&mut self, recall: &Recall) {
        let n = recall.entries.len();
        self.recall_index = if self.recall_index == 0 {
            n
        } else {
            self.recall_index - 1
        };
        self.show_recall(recall);
    }

    pub fn recall_next(&mut self, recall: &Recall) {
        let n = recall.entries.len();
        self.recall_index = if self.recall_index >= n {
            0
        } else {
            self.recall_index + 1
        };
        self.show_recall(recall);
    }

    fn show_recall(&mut self, recall: &Recall) {
        self.text = recall
            .entries
            .get(self.recall_index)
            .map(|s| s.chars().collect())
            .unwrap_or_default();
        self.cursor = self.text.len();
    }
}

/// Earlier answers, oldest first.
#[derive(Clone, Debug, Default)]
pub struct Recall {
    entries: Vec<String>,
}

impl Recall {
    /// Remembers an answer, unless it's empty or the same as the last one.
    pub fn add(&mut self, s: &str) {
        if s.is_empty() || self.entries.last().is_some_and(|l| l == s) {
            return;
        }
        if self.entries.len() == RECALL_LINES {
            self.entries.remove(0);
        }
        self.entries.push(s.into());
    }
}

/// Whether an answer means yes: its first letter is `y`, or with a default of
/// yes, anything but `n` (the original's `q_pr_ask`).
pub fn is_yes(answer: &str, default: bool) -> bool {
    match answer.chars().next().map(|c| c.to_ascii_lowercase()) {
        Some('y') => true,
        Some('n') => false,
        _ => default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recall_cycles_through_the_new_entry() {
        let mut r = Recall::default();
        r.add("a");
        r.add("b");
        r.add("b");
        let mut p = Prompt::new("? ", Purpose::ExitAll, Mode::Control, &r);
        p.recall_previous(&r);
        assert_eq!(p.answer(), "b");
        p.recall_previous(&r);
        assert_eq!(p.answer(), "a");
        p.recall_previous(&r);
        assert_eq!(p.answer(), "");
        p.recall_next(&r);
        assert_eq!(p.answer(), "a");
    }

    #[test]
    fn recall_keeps_five() {
        let mut r = Recall::default();
        for s in ["1", "2", "3", "4", "5", "6"] {
            r.add(s);
        }
        assert_eq!(r.entries, ["2", "3", "4", "5", "6"]);
    }

    #[test]
    fn yes_and_no() {
        assert!(is_yes("", true));
        assert!(!is_yes("", false));
        assert!(is_yes("Yes", false));
        assert!(!is_yes("no", true));
        assert!(is_yes("x", true));
        assert!(!is_yes("x", false));
    }
}
