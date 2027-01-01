//! Selection (new; the original had marks and `Save` instead, which are
//! kept, with no keys). A window's selection runs from its anchor, where it
//! began, to its head, where it was last extended; both follow edits.
//!
//! Keys select with `select_` before a movement command's name
//! (`select_next_line`): it moves the cursor and the head with it, starting
//! a selection at the cursor if there's none. Built in: any other command
//! not in `KEEPS_SELECTION` ends it, except that Left and Right
//! (`previous_character`, `next_character`) with a selection go to its start
//! or end instead of moving. The head is kept apart from the cursor because
//! scrolling, which keeps the cursor in the window, mustn't change it.

use crate::buffer::BufferId;
use crate::commands::{CommandError, CommandResult};
use crate::editor::{Editor, Pending};
use crate::requests::Request;
use crate::window::WindowId;

/// What `^V` does once the system clipboard has been read.
#[derive(Clone, Copy, Debug)]
pub(crate) enum AfterClipboard {
    /// `paste_copied`, in that buffer, that many times.
    Paste { buffer: BufferId, count: usize },
    /// `pr_paste_copied`.
    Prompt,
}

fn count(n: usize, what: &str) -> String {
    let s = if n == 1 { "" } else { "s" };
    format!("{what} {n} character{s}.")
}

/// The most a paste with a count puts in, in bytes: a mistyped count
/// shouldn't fill the memory.
const MOST_PASTED: usize = 1 << 28;

/// Commands that leave the selection as it is: scrolling, windows, modes,
/// writing files, the help, prompts, query replace (whose selection is the
/// match it's asking about) and the calculator.
const KEEPS_SELECTION: &[&str] = &[
    "repeat_count",
    "redraw",
    "scroll_one_line_down",
    "scroll_one_line_up",
    "scroll_up_at_pointer",
    "scroll_down_at_pointer",
    "drag_scroll_marker",
    "drag_side_marker",
    "scroll_left_at_pointer",
    "scroll_right_at_pointer",
    "scroll_screen_left",
    "scroll_screen_right",
    "scroll_sideways_to_start",
    "scroll_sideways_to_end",
    "move_mode_line",
    "move_divider",
    "switch_to_window_at_pointer",
    "delete_window_at_pointer",
    "write_current_buffer",
    "write_all_modified_files",
    "checkpoint_modified_files",
    "enter_insert_mode",
    // It takes out the selection itself, once the system clipboard is
    // read: the answer comes after the command.
    "paste_copied",
    "exit_insert_mode_without_popping_mappings",
    // What's selected goes in the template.
    "get_mapping",
    "enter_control_mode",
    "enter_readonly_mode",
    "exit_readonly_mode",
    "close_view",
    "close_view_or_exit",
    "leave_view",
    "say_readonly",
    // They end it themselves, or close what's shown over it.
    "end_selection_or_close",
    "end_selection_or_enter_insert_mode",
    "split_window",
    "delete_window",
    "delete_other_windows",
    "next_window",
    "previous_window",
    "enlarge_window",
    "shrink_window",
    "fill_window",
    "toggle_fill_window",
    "equalize_windows",
    "split_pane",
    "next_pane",
    "previous_pane",
    "set_minimum_pushed_size_of_window",
    "enlarge_pane",
    "shrink_pane",
    "fill_pane",
    "equalize_panes",
    "set_minimum_pushed_size_of_pane",
    "toggle_wrap",
    "toggle_line_numbers",
    "toggle_change_marks",
    "toggle_insert_line",
    "toggle_true_colour",
    "help",
    "display_window_status",
    "list_buffers",
    "preview",
    "diff_with_file",
    "compare_with_file",
    "compare_with_buffer",
    "diff_with_git",
    "toggle_diff_view",
    "swap_diffs",
    "reread_diff",
    "start_remembering",
    "stop_remembering",
    "write_macros",
    "enter_calc_mode",
    "exit_prompt_mode",
    "search_again",
    "search_again_forward",
    "search_again_backward",
    "select_to_pointer",
    "select_word",
    "select_line",
    "select_all",
    "select_between_marks",
    "goto_opening_bracket",
    "goto_closing_bracket",
    "copy",
    "clipboard_may_be_stale",
    "check_changed_files",
    // They end it themselves; undo may select again what it brings back.
    "undo",
    "redo",
    // Writing the region to a file.
    "write_text",
    // With a selection, they act on it and keep it.
    "change_case",
    "tab_to_expected_indent",
    "exdent_line_in_place",
    "toggle_comment",
    "move_lines_up",
    "move_lines_down",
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
    let fixed = ["calc_", "pr_", "sr_", "find"];
    KEEPS_SELECTION.contains(&name) || fixed.iter().any(|p| name.starts_with(p))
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
        self.mark_selection();
    }

    /// Marks 1 and 2 to the selection's start and end, so the region
    /// commands (`s`, `^E`, `^D`, `^P`, `x^`) act on it; they're the
    /// buffer's, and stay when the selection ends.
    fn mark_selection(&mut self) {
        let w = self.current;
        self.windows[w].selection_is_match = false;
        if let Some((start, end)) = self.selection(w) {
            let b = self.current_buffer();
            b.set_mark(0, start);
            b.set_mark(1, end);
        }
    }

    /// The current window's selection as it was made, anchor then head, if
    /// it has text in it.
    pub(crate) fn selection_ends(&self) -> Option<(usize, usize)> {
        let win = &self.windows[self.current];
        let (anchor, head) = win.selection?;
        let b = &self.buffers[win.buffer];
        let (a, h) = (b.pos(anchor), b.pos(head));
        (a != h).then_some((a, h))
    }

    /// The undo step being made began with this selection: undoing it
    /// selects it again. After the step's first edit, before it's sealed.
    pub(crate) fn select_on_undo(&mut self, ends: Option<(usize, usize)>) {
        if let Some(ends) = ends
            && self.group_selection == Some(ends)
        {
            self.current_buffer().undo.select_on_undo(ends);
        }
    }

    /// The undo step being made keeps the selection as it is now: redoing
    /// it selects it again. Also before it's sealed.
    pub(crate) fn select_on_redo(&mut self) {
        let ends = self.selection_ends();
        self.current_buffer().undo.select_on_redo(ends);
    }

    /// Deletes text that may be the selection (cut, `^E`, `^D`): if it is,
    /// as one undo step that undo selects again.
    pub(crate) fn delete_region_text(&mut self, start: usize, end: usize) {
        let ends = self.selection_ends();
        if ends.is_some() {
            self.seal_groups();
        }
        self.delete(start, end);
        if ends.is_some() {
            self.select_on_undo(ends);
            self.seal_groups();
        }
    }

    /// The cursor to the selection's head, after editing the lines it's on.
    pub(crate) fn cursor_to_selection_head(&mut self) {
        let w = self.current;
        if let Some((_, head)) = self.windows[w].selection {
            let h = self.buffers[self.windows[w].buffer].pos(head);
            self.set_dot(h);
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
        self.select_ends(start, end);
    }

    /// Selects from `anchor` to `head`, the cursor at the head.
    pub(crate) fn select_ends(&mut self, anchor: usize, head: usize) {
        self.set_selection(anchor, head);
        self.mark_selection();
    }

    /// New: `select_between_marks`, from mark 1 to mark 2, the cursor at
    /// mark 2, so the everyday keys act on the region.
    pub(crate) fn select_between_marks(&mut self) -> CommandResult {
        let b = self.current_buffer_ref();
        let (Some(one), Some(two)) = (b.mark(0), b.mark(1)) else {
            return Err(CommandError::msg("Both marks must be set!"));
        };
        self.select_ends(one, two);
        Ok(())
    }

    /// `select_all`: the whole text. The cursor stays where it is, so the
    /// window does too.
    pub(crate) fn select_all(&mut self) -> CommandResult {
        let dot = self.dot();
        let end = self.text().len();
        self.select_ends(0, end);
        self.set_dot(dot);
        Ok(())
    }

    /// A search's match, selected so typing replaces it and Shift extends
    /// it, but without moving the marks: the original's `,`, a search, then
    /// `.` still marks from where the search began.
    pub(crate) fn select_match(&mut self, start: usize, end: usize) {
        self.set_selection(start, end);
        self.windows[self.current].selection_is_match = true;
    }

    /// New (the user's, 2026-12-24): going into a window that's showing a
    /// selection puts the marks on it, so the region keys act on what's in
    /// front of you, as `^C` does: each window has its own selection, the
    /// buffer one pair of marks. Not a search's match. However the window
    /// changed: after any command that went into it, before the command's
    /// end ends the selection (a click going in moves the cursor), and in
    /// `check_focus` for the rest.
    pub(crate) fn mark_entered_selection(&mut self) {
        let w = self.current;
        if self.windows[w].selection.is_some() && !self.windows[w].selection_is_match {
            self.mark_selection();
        }
    }

    pub(crate) fn set_selection(&mut self, anchor: usize, head: usize) {
        let w = self.current;
        self.end_selection(w);
        let b = self.windows[w].buffer;
        let buffer = &mut self.buffers[b];
        let ends = (buffer.new_position(anchor), buffer.new_position(head));
        self.windows[w].selection = Some(ends);
        self.set_dot(head);
    }

    /// Replace-on-type, built in (plan section 3.10a): typing, a paste,
    /// Return, Backspace and Delete take out the selection first, if it has
    /// text and the buffer can be changed, starting an undo step that undo
    /// selects again. Whether it did.
    pub(crate) fn delete_selection(&mut self) -> bool {
        let w = self.current;
        let Some((anchor, head)) = self.windows[w].selection else {
            return false;
        };
        let b = self.windows[w].buffer;
        let (a, h) = (self.buffers[b].pos(anchor), self.buffers[b].pos(head));
        if a == h || self.buffers[b].read_only {
            return false;
        }
        self.end_selection(w);
        let (start, end) = (a.min(h), a.max(h));
        self.set_dot(start);
        self.seal_groups();
        if !self.one_step {
            // It was there when this step began, though ended just now.
            self.group_selection = Some((a, h));
        }
        self.delete(start, end);
        self.select_on_undo(Some((a, h)));
        true
    }

    /// Text copied or cut: to `Save`, which the original's `^A` puts in too,
    /// and the system clipboard. `line`: a whole line, with nothing
    /// selected, or several.
    pub(crate) fn save_copy(&mut self, text: String, line: bool) {
        self.set_named_buffer("Save", &text);
        self.set_clipboard(text);
        self.save_is_line = line;
        self.clipboard_stale = false;
    }

    /// What copy and cut take: the selection, else the cursor's line with
    /// its line break, or with a count that many lines from it, as far as
    /// the file goes. How many lines, or none for a selection.
    fn copy_range(&self) -> (usize, usize, usize) {
        match self.selection(self.current) {
            Some((a, b)) if a < b => (a, b, 0),
            _ => {
                let start = self.text().bol(self.dot());
                let (end, lines) = crate::lines::end_of_lines(self, start, self.count_arg());
                (start, end, lines)
            }
        }
    }

    /// "Cut the line.", "Cut 2 lines." or "Cut 5 characters."
    fn say_copied(&mut self, what: &str, characters: usize, lines: usize) {
        self.set_message(&match lines {
            0 => count(characters, what),
            1 => format!("{what} the line."),
            n => format!("{what} {n} lines."),
        });
    }

    /// `copy`: the selection, or the line, to `Save` and the clipboard.
    pub(crate) fn copy_command(&mut self) -> CommandResult {
        if self.count_arg() == 0 {
            return Ok(());
        }
        let (start, end, lines) = self.copy_range();
        if start == end {
            // After the last line break: what was copied before stays.
            return Err(CommandError::msg("There's no line here to copy."));
        }
        let text = self.text().slice_string(start..end);
        self.save_copy(text, lines > 0);
        self.say_copied("Copied", end - start, lines);
        Ok(())
    }

    /// `cut`: as `copy`, then deleted, in one undo step. Lines cut straight
    /// after others are added to them (as `^K` in nano), so they can be put
    /// back together.
    pub(crate) fn cut_command(&mut self) -> CommandResult {
        self.check_changeable()?;
        if self.count_arg() == 0 {
            return Ok(());
        }
        let (start, end, lines) = self.copy_range();
        if start == end {
            return Err(CommandError::msg("There's no line here to cut."));
        }
        self.check_shell_text(start)?;
        let mut text = self.text().slice_string(start..end);
        let before = if lines > 0 { self.cut_lines } else { 0 };
        if before > 0 {
            text = self.named_buffer("Save").unwrap_or_default() + &text;
        }
        self.save_copy(text, lines > 0);
        self.seal_groups();
        self.delete_region_text(start, end);
        self.seal_groups();
        self.cut_lines = if lines > 0 { before + lines } else { 0 };
        self.say_copied("Cut", end - start, self.cut_lines);
        Ok(())
    }

    /// Where the front end can read the system clipboard, `^V` reads it
    /// first (the user's, 2026-12-28).
    pub fn set_clipboard_readable(&mut self, can: bool) {
        self.clipboard_readable = can;
    }

    /// `^V`: reads the system clipboard first where it can be read, then
    /// does `then`.
    pub(crate) fn read_clipboard_then(&mut self, then: AfterClipboard) -> CommandResult {
        if !self.clipboard_readable {
            return self.after_clipboard(then);
        }
        let id = self.new_request_id();
        self.request(Request::ReadClipboard { id });
        self.pending.insert(id, Pending::ReadClipboard(then));
        Ok(())
    }

    /// The system clipboard read: text that isn't Zilch's own last copy
    /// was copied elsewhere since, and becomes `Save`, as a copy in Zilch
    /// would. Read or not, then `^V` goes on.
    pub(crate) fn clipboard_read(&mut self, then: AfterClipboard, text: Option<String>) {
        if let Some(text) = text {
            // It's known now what's there.
            self.clipboard_stale = false;
            let text = text.replace("\r\n", "\n").replace('\r', "\n");
            if !text.is_empty() && self.named_buffer("Save").ok().as_ref() != Some(&text) {
                self.set_named_buffer("Save", &text);
                self.save_is_line = false;
            }
        }
        if let Err(e) = self.after_clipboard(then) {
            self.fail(e);
        }
    }

    fn after_clipboard(&mut self, then: AfterClipboard) -> CommandResult {
        match then {
            AfterClipboard::Paste { buffer, count } if buffer == self.buffer_id() => {
                self.paste_save(count)
            }
            AfterClipboard::Paste { .. } => Ok(()),
            AfterClipboard::Prompt => crate::region::pr_paste_save(self),
        }
    }

    /// `paste_copied`: what was last copied, at the cursor, or a copied line
    /// above the cursor's line, with a count that many times, as one undo
    /// step. Where the system clipboard can be read, what's on it, which
    /// may have been copied elsewhere.
    pub(crate) fn paste_copied(&mut self) -> CommandResult {
        let then = AfterClipboard::Paste {
            buffer: self.buffer_id(),
            count: self.count_arg(),
        };
        self.read_clipboard_then(then)
    }

    /// `Save` at the cursor, or a copied line above the cursor's line.
    /// Unless the system clipboard may hold something newer, which only the
    /// terminal's paste can bring.
    fn paste_save(&mut self, count: usize) -> CommandResult {
        if self.clipboard_stale {
            return Err(CommandError::msg(
                "You may have copied something since: use the terminal's paste (Ctrl+Shift+V, or Cmd+V on a Mac).",
            ));
        }
        let mut text = self.named_buffer("Save").unwrap_or_default();
        if text.is_empty() {
            return Err(CommandError::msg("Nothing has been copied."));
        }
        if count == 0 {
            return Ok(());
        }
        // A last line, with no line break, gets one to go above another or
        // between its copies.
        let selection = self.selection(self.current).filter(|(a, b)| a < b);
        let selected = selection.is_some();
        if self.save_is_line && !text.ends_with('\n') && (!selected || count > 1) {
            text.push('\n');
        }
        // Over a line's text, up to its end, what ends a line (a copied
        // line, or lines selected and copied) without that line break, as
        // the line keeps its own.
        let t = self.text();
        if let Some((_, b)) = selection
            && count == 1
            && b == t.eol(b)
            && t.char_at(b - 1) != Some('\n')
        {
            text.truncate(text.trim_end_matches('\n').len());
        }
        if text
            .len()
            .checked_mul(count)
            .is_none_or(|n| n > MOST_PASTED)
        {
            return Err(CommandError::msg("That's too much to paste."));
        }
        let text = text.repeat(count);
        self.seal_groups();
        // For a shell, a line goes after its prompt, and Return runs it.
        if self.shell_input().is_some() {
            self.go_to_shell_input();
            self.delete_selection();
            self.insert_text(text.strip_suffix('\n').unwrap_or(&text));
            self.seal_groups();
            return Ok(());
        }
        // Over a selection, a copied line replaces it as it is.
        if !self.delete_selection() && self.save_is_line {
            let dot = self.dot();
            let bol = self.text().bol(dot);
            self.set_dot(bol);
            self.insert_text(&text);
            self.set_dot(dot + text.chars().count());
        } else {
            self.insert_text(&text);
        }
        self.seal_groups();
        Ok(())
    }

    /// `clipboard_may_be_stale`: for `<FocusLost>`. Until Zilch copies
    /// again, `paste_copied` says to use the terminal's paste instead.
    pub(crate) fn clipboard_may_be_stale(&mut self) -> CommandResult {
        self.clipboard_stale = true;
        Ok(())
    }

    /// `end_selection`.
    pub(crate) fn end_selection_command(&mut self) -> CommandResult {
        self.end_selection(self.current);
        Ok(())
    }

    /// `end_selection_or_close`: Esc where nothing can be typed. With
    /// nothing selected it closes help, the buffer list or a preview; a
    /// file stays in readonly mode.
    pub(crate) fn end_selection_or_close(&mut self) -> CommandResult {
        self.ends_selection()?;
        Ok(())
    }

    /// Ends the selection, if there is one, or else closes help, the buffer
    /// list or a preview: whether either was done.
    pub(crate) fn ends_selection(&mut self) -> Result<bool, CommandError> {
        if self.selection(self.current).is_some_and(|(a, b)| a < b) {
            self.end_selection_command()?;
            return Ok(true);
        }
        self.close_shown()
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
