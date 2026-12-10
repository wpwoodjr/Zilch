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
];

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

    /// `end_selection`.
    pub(crate) fn end_selection_command(&mut self) -> CommandResult {
        self.end_selection(self.current);
        Ok(())
    }
}
