//! New: the scroll marker (the user's, 2026-12-28). A pane's last column
//! has a marker two rows high, at the place down the column that matches
//! where the window is in its file, drawn only as a background, so the
//! text there still shows. Dragging it scrolls the window through the
//! file; the rest of the column is the text's, as before. It isn't there
//! when the whole file shows.
//!
//! It's as high whatever the file's length (not in proportion), so it's
//! as easy to take hold of in a big file. It goes by lines, or in a file
//! that wraps by characters, which follow its rows more closely: a few
//! long lines are thousands of rows (`testfiles/long-line.txt`).

use crate::commands::CommandResult;
use crate::editor::Editor;
use crate::mouse::{Drag, Segment};
use crate::window::WindowId;

/// How many rows high it is, where the window has room for it to have
/// three places or more (at the start, between, at the end).
const ROWS: usize = 2;

impl Editor {
    /// Where the marker is in window or pane `w`: the row it starts at, and
    /// how many it has. None if the whole file shows, or the window is too
    /// small for one to move in.
    pub(crate) fn scroll_marker(&self, w: WindowId) -> Option<(usize, usize)> {
        self.scroll_marker_in(w, &self.segments(w))
    }

    /// The same, with the window's rows already worked out.
    pub(crate) fn scroll_marker_in(
        &self,
        w: WindowId,
        segments: &[Option<Segment>],
    ) -> Option<(usize, usize)> {
        let win = &self.windows[w];
        // In a window of two rows, for going to the start or the end (the
        // user's, 2026-12-28).
        if win.height < 2 || win.width < 2 {
            return None;
        }
        let buffer = &self.buffers[win.buffer];
        let text = &buffer.text;
        let top = buffer.pos(win.top);
        // The end, or all but the empty line after a last line break.
        let end = text.line_start(text.line_count().saturating_sub(1));
        let end = if end == text.len() {
            end.saturating_sub(1)
        } else {
            text.len()
        };
        let shows_end = segments
            .iter()
            .flatten()
            .last()
            .is_none_or(|s| s.end >= end);
        if top == 0 && shows_end {
            return None;
        }
        let rows = if win.height >= ROWS + 4 { ROWS } else { 1 };
        let span = win.height - rows;
        // At the top or the bottom only when the file's start or end shows.
        let at = if shows_end {
            span
        } else if top == 0 {
            0
        } else {
            let (top, most) = self.through(w);
            let most = most.max(1);
            match span {
                // Only the start and the end: the nearer.
                1 => usize::from(top * 2 >= most),
                _ => ((top * span + most / 2) / most).clamp(1, span - 1),
            }
        };
        Some((at, rows))
    }

    /// How far through its file window `w` is, and how far it can be: by
    /// lines, the top line of the last screenful as if no line wrapped; or
    /// where lines wrap, by characters.
    fn through(&self, w: WindowId) -> (usize, usize) {
        let win = &self.windows[w];
        let buffer = &self.buffers[win.buffer];
        let text = &buffer.text;
        let top = buffer.pos(win.top);
        match buffer.wrap {
            true => (top, text.len()),
            false => (
                text.line_of(top),
                text.line_count().saturating_sub(win.height),
            ),
        }
    }

    /// Whether screen cell `row`, `col` is on window or pane `w`'s marker,
    /// and if so how far down it.
    pub(crate) fn on_scroll_marker(&self, w: WindowId, row: usize, col: usize) -> Option<usize> {
        let (top, _) = self.rows_of(w);
        let right = self.pane_left(w) + self.windows[w].width;
        let (at, rows) = self.scroll_marker(w)?;
        let row = row.checked_sub(top + at)?;
        (col + 1 == right && row < rows).then_some(row)
    }

    /// `drag_scroll_marker`: the window scrolled so its marker is where the
    /// pointer is, keeping hold of it where it was taken; at the top, the
    /// file's start shows, and at the bottom, its last screenful. The
    /// cursor stays in the window, as the wheel keeps it.
    pub(crate) fn drag_scroll_marker(&mut self) -> CommandResult {
        let Some(Drag::ScrollMarker { pane, grab }) = self.drag else {
            return Ok(());
        };
        let row = self.pointer.map_or(0, |p| p.row);
        let Some((_, rows)) = self.scroll_marker(pane) else {
            return Ok(());
        };
        let (top, height) = self.rows_of(pane);
        let span = height - rows;
        let at = row.saturating_sub(top + grab).min(span);
        let current = self.current;
        self.current = pane;
        let dot = self.dot();
        let find = self.find_window() == Some(pane);
        if find {
            self.note_find_scroll(pane);
        }
        if at == span {
            crate::commands::goto_last_lines(self);
            self.set_dot(dot);
        } else {
            let (_, most) = self.through(pane);
            let far = (at * most + span / 2) / span;
            let start = match self.buffers[self.windows[pane].buffer].wrap {
                // The start of the row it's on.
                true => self.row_at(self.view(pane), far).start,
                false => self.text().line_start(far),
            };
            self.set_top(start);
            // Not past the last screenful, where lines wrap.
            if self.scroll_marker(pane).is_some_and(|(at, _)| at == span) {
                crate::commands::goto_last_lines(self);
                self.set_dot(dot);
            }
        }
        self.windows[pane].shrunk_from.clear();
        // Into the window, from above to its first row, from below to its
        // last; but the find box's match stays where it is.
        if !find && !self.dot_is_visible() {
            let first = self.top();
            let last = self
                .segments(pane)
                .iter()
                .flatten()
                .last()
                .map_or(first, |s| s.start);
            self.set_dot(if dot < first { first } else { last });
        }
        self.current = current;
        Ok(())
    }
}
