//! Selection (new; the original had marks and `Save` instead, which
//! `og-zilch` keeps). A window's selection runs from its anchor, where it
//! began, to its head, where it was last extended; both follow edits.
//!
//! Keys select with `select_` before a movement command's name
//! (`select_next_line`): it moves the cursor and the head with it, starting
//! a selection at the cursor if there's none. Built in: any other command
//! not in `KEEPS_SELECTION` ends it, except that Left and Right
//! (`previous_character`, `next_character`) with a selection go to its start
//! or end instead of moving. The head is kept apart from the cursor because
//! scrolling, which keeps the cursor in the window, mustn't change it.

use crate::commands::CommandResult;
use crate::editor::Editor;
use crate::window::WindowId;

/// Commands that leave the selection as it is: scrolling, windows, modes,
/// writing files, the help, prompts and the calculator.
const KEEPS_SELECTION: &[&str] = &[
    "repeat_count",
    "redraw",
    "scroll_one_line_down",
    "scroll_one_line_up",
    "scroll_up_at_pointer",
    "scroll_down_at_pointer",
    "move_mode_line",
    "write_current_buffer",
    "write_all_modified_files",
    "checkpoint_modified_files",
    "enter_insert_mode",
    "exit_insert_mode",
    "exit_insert_mode_without_popping_mappings",
    "enter_overstrike_mode",
    "exit_overstrike_mode",
    "enter_readonly_mode",
    "exit_readonly_mode",
    "split_window",
    "delete_window",
    "delete_other_windows",
    "next_window",
    "previous_window",
    "enlarge_window",
    "shrink_window",
    "fill_window",
    "equalize_windows",
    "set_minimum_pushed_size_of_window",
    "toggle_wrap",
    "toggle_line_numbers",
    "help",
    "display_window_status",
    "list_buffers",
    "preview",
    "start_remembering",
    "stop_remembering",
    "write_macros",
    "enter_calc_mode",
    "exit_prompt_mode",
    "select_to_pointer",
    "select_word",
    "select_line",
];

/// The word at `pos` for a double-click, as word movement defines words
/// (word.rs); else a run of spaces and tabs, or the one character. Past a
/// line's end, the word before it, if any.
pub(crate) fn word_at(t: &crate::text::Text, pos: usize) -> (usize, usize) {
    use crate::word::{continues, primary_class};
    let in_word = |c: Option<char>| c.is_some_and(|c| (1..=3).any(|k| continues(c, k)));
    let blank = |c: Option<char>| matches!(c, Some(' ' | '\t'));
    let mut pos = pos;
    let at = t.char_at(pos);
    if matches!(at, None | Some('\n')) {
        if pos > 0 && in_word(t.char_at(pos - 1)) {
            pos -= 1;
        } else {
            return (pos, pos);
        }
    } else if blank(at) {
        let (mut start, mut end) = (pos, pos);
        while start > 0 && blank(t.char_at(start - 1)) {
            start -= 1;
        }
        while blank(t.char_at(end)) {
            end += 1;
        }
        return (start, end);
    } else if !in_word(at) {
        return grapheme_at(t, pos);
    }
    // Back to where the run of word characters begins, then forward a word
    // at a time, as `next_word` goes, to the one holding `pos`.
    let mut q = pos;
    while q > 0 && in_word(t.char_at(q - 1)) {
        q -= 1;
    }
    loop {
        let Some(c) = t.char_at(q) else {
            return grapheme_at(t, pos);
        };
        let class = primary_class(c);
        if class == 0 {
            // Continues a word but doesn't start one (a `.` on its own).
            if q == pos {
                return grapheme_at(t, pos);
            }
            q += 1;
            continue;
        }
        let start = q;
        while t.char_at(q).is_some_and(|c| continues(c, class)) {
            q += 1;
        }
        if pos < q {
            return (start, q);
        }
    }
}

/// The character as it's seen at `pos`: an emoji with a skin tone, a flag
/// or a family is several `char`s.
fn grapheme_at(t: &crate::text::Text, pos: usize) -> (usize, usize) {
    use unicode_segmentation::UnicodeSegmentation;
    // A cluster is far shorter than this either side.
    const AROUND: usize = 64;
    let line = t.line_of(pos);
    let (bol, eol) = (t.line_start(line), t.eol(pos));
    let from = pos.saturating_sub(AROUND).max(bol);
    let s = t.slice_string(from..(pos + AROUND).min(eol));
    let mut p = from;
    for g in s.graphemes(true) {
        let n = g.chars().count();
        if pos < p + n {
            return (p, p + n);
        }
        p += n;
    }
    (pos, pos + 1)
}

/// Whether a command leaves the selection as it is.
pub(crate) fn keeps_selection(name: &str) -> bool {
    KEEPS_SELECTION.contains(&name) || name.starts_with("calc_") || name.starts_with("pr_")
}

impl Editor {
    /// Window `w`'s selection, start and end, if it has one.
    pub(crate) fn selection(&self, w: WindowId) -> Option<(usize, usize)> {
        let win = self.windows.get(w)?;
        let (anchor, head) = win.selection?;
        let b = &self.buffers[win.buffer];
        let (a, h) = (b.pos(anchor), b.pos(head));
        Some((a.min(h), a.max(h)))
    }

    /// Before a `select_` movement: a selection at the cursor if there's
    /// none, else the cursor back to its head.
    pub(crate) fn begin_selecting(&mut self) {
        let w = self.current;
        let b = self.windows[w].buffer;
        match self.windows[w].selection {
            Some((_, head)) => {
                let h = self.buffers[b].pos(head);
                self.set_dot(h);
            }
            None => {
                let dot = self.dot();
                let buffer = &mut self.buffers[b];
                let ends = (buffer.new_position(dot), buffer.new_position(dot));
                self.windows[w].selection = Some(ends);
            }
        }
    }

    /// After a `select_` movement: the head to the cursor.
    pub(crate) fn extend_selection(&mut self) {
        let w = self.current;
        if let Some((_, head)) = self.windows[w].selection {
            let dot = self.dot();
            let b = self.windows[w].buffer;
            self.buffers[b].set_pos(head, dot);
        }
    }

    /// Left or Right with a selection: to its start or end, ending it.
    /// Whether it did.
    pub(crate) fn collapse_selection(&mut self, to_end: bool) -> bool {
        let Some((start, end)) = self.selection(self.current) else {
            return false;
        };
        self.set_dot(if to_end { end } else { start });
        self.end_selection(self.current);
        true
    }

    pub(crate) fn end_selection(&mut self, w: WindowId) {
        let Some(win) = self.windows.get_mut(w) else {
            return;
        };
        if let Some((anchor, head)) = win.selection.take() {
            let b = &mut self.buffers[win.buffer];
            b.remove_position(anchor);
            b.remove_position(head);
        }
    }

    /// Selects from `start` to `end`, the cursor at the end.
    pub(crate) fn select_range(&mut self, start: usize, end: usize) {
        let w = self.current;
        self.end_selection(w);
        let b = self.windows[w].buffer;
        let buffer = &mut self.buffers[b];
        let ends = (buffer.new_position(start), buffer.new_position(end));
        self.windows[w].selection = Some(ends);
        self.set_dot(end);
    }

    /// `end_selection`.
    pub(crate) fn end_selection_command(&mut self) -> CommandResult {
        self.end_selection(self.current);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::word_at;
    use crate::text::Text;

    /// The word at a character position (not a byte's).
    fn word(s: &str, pos: usize) -> String {
        let (a, b) = word_at(&Text::new(s), pos);
        s.chars().skip(a).take(b - a).collect()
    }

    #[test]
    fn words_as_moving_by_words_sees_them() {
        let s = "foo123 3.5x f(a) é_b";
        assert_eq!(word(s, 4), "foo123", "letters, then letters and digits");
        assert_eq!(word(s, 8), "3.5x", "a number takes `.` and letters");
        assert_eq!(word(s, 15), ")", "`)` is a class of its own");
        assert_eq!(word(s, 13), "(");
        assert_eq!(word(s, 6), " ");
        assert_eq!(word(s, 17), "é_b", "`_` is a letter");
        // An emoji is one character as seen, whichever `char` is clicked.
        let s = "a 👍🏽 🇳🇿 b";
        assert_eq!(word(s, 2), "👍🏽");
        assert_eq!(word(s, 3), "👍🏽");
        assert_eq!(word(s, 6), "🇳🇿");
    }
}
