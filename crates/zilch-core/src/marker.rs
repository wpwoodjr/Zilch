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
//!
//! New: a diff's change marks (the user's, 2026-12-29), as VS Code's
//! ruler shows them: in the last column of a diff's pane, or of the file
//! beside one side by side, each row is tinted where the whole file has a
//! run of changes, green where it puts in, red where it takes out, yellow
//! both, as far down as the marker would be there, under the marker.
//! They're there only when it is, as the tints show otherwise. Each row
//! is two halves, each for half its lines, so changes apart show apart
//! (the user's, 2026-12-30: a row's run taken out and another put in
//! further down showed yellow, though neither did both); a front end
//! draws them as half blocks where the column is blank.
//!
//! New: the sideways marker (the user's, 2026-12-28), four columns in the
//! blank stretch of a pane's part of its mode line, between the name and
//! the buttons, so it covers nothing; there where lines don't wrap and one
//! on screen is cut off, or they're scrolled sideways, and the stretch is
//! long enough for it to move in. It goes by the widest line on screen.
//! Dragged sideways it scrolls the lines; up or down, the mode line moves,
//! as from anywhere else on it: the first cell the pointer goes to says
//! which. A click on it is a click on the mode line.

use crate::commands::CommandResult;
use crate::editor::Editor;
use crate::mouse::{Drag, Segment};
use crate::screen::Tint;
use crate::window::WindowId;

/// How many rows high it is, where the window has room for it to have
/// three places or more (at the start, between, at the end).
const ROWS: usize = 2;

/// How many columns wide the sideways marker is.
pub(crate) const SIDE_COLUMNS: usize = 4;

/// The least room it's shown in: twice its width.
pub(crate) const SIDE_TRACK: usize = 2 * SIDE_COLUMNS;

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

    /// Each row of window `w`'s change marks, its top half and its bottom:
    /// where its diff's runs of changes are in the whole file, by lines, or
    /// by characters where they wrap, placed where the marker's middle is
    /// when the change is in the middle of the window; a half with more
    /// than one kind yellow. Empty where it has none.
    /// A file's own, since saved, where a diff's aren't (`changes.rs`).
    pub(crate) fn change_marks(&self, w: WindowId) -> Vec<(Option<Tint>, Option<Tint>)> {
        let win = &self.windows[w];
        if win.height == 0 {
            return Vec::new();
        }
        let buffer = &self.buffers[win.buffer];
        let text = &buffer.text;
        // A file's own are measured already.
        let diff;
        let (hunks, measured) = match self.hunks_in(w) {
            Some((hunks, true)) => {
                diff = hunks;
                (&diff, false)
            }
            _ => match self.own_changes(w) {
                Some(c) if buffer.wrap => (&c.by_chars, true),
                Some(c) => (&c.by_lines, true),
                None => return Vec::new(),
            },
        };
        let measure = |pos: usize| match (measured, buffer.wrap) {
            (true, _) => pos,
            (false, true) => pos.min(text.len()),
            (false, false) => text.line_of(pos.min(text.len())),
        };
        // Where the marker's middle would be with the change in the middle
        // of the window, on the marker's own scale (`scroll_marker_in`), so
        // a change on screen is under it or by it (the user's, 2027-01-01:
        // by the whole column's, one on screen could be a row off it).
        let rows = if win.height >= ROWS + 4 { ROWS } else { 1 };
        let span = win.height.saturating_sub(rows);
        let (most, shown) = match buffer.wrap {
            true => {
                let top = buffer.pos(win.top);
                let end = (self.segments(w).iter().flatten().last()).map_or(top, |s| s.end);
                (text.len(), end.saturating_sub(top))
            }
            false => (text.line_count().saturating_sub(win.height), win.height),
        };
        let most = most.max(1);
        let halves = win.height * 2;
        let half = |pos: usize| {
            let top = measure(pos).saturating_sub(shown / 2).min(most);
            (2 * top * span / most + rows).min(halves - 1)
        };
        let mut marks = vec![None; halves];
        for &(ref r, tint) in hunks {
            let last = r.end.saturating_sub(1).max(r.start);
            for mark in &mut marks[half(r.start)..=half(last)] {
                *mark = match *mark {
                    Some(t) if t != tint => Some(Tint::Changed),
                    _ => Some(tint),
                };
            }
        }
        marks.chunks(2).map(|h| (h[0], h[1])).collect()
    }

    /// Where pane `w`'s sideways marker is in a stretch of `track` columns
    /// on its mode line: the column it starts at. None where lines wrap, or
    /// all on screen show whole and they aren't scrolled, or the stretch is
    /// too short.
    pub(crate) fn side_marker(&self, w: WindowId, track: usize) -> Option<usize> {
        let (now, most) = self.sideways_range(w)?;
        if track < SIDE_TRACK {
            return None;
        }
        let span = track - SIDE_COLUMNS;
        Some(match now {
            0 => 0,
            _ if now >= most => span,
            _ => ((now * span + most / 2) / most).clamp(1, span - 1),
        })
    }

    /// How far pane `w` is scrolled sideways and how far it can be, if
    /// there's anything to the side: lines don't wrap, and one on screen is
    /// cut off, or they're scrolled.
    fn sideways_range(&self, w: WindowId) -> Option<(usize, usize)> {
        let win = &self.windows[w];
        if self.buffers[win.buffer].wrap {
            return None;
        }
        let (most, longest) = self.sideways_room(w);
        let now = win.hscroll;
        let cut = longest >= self.text_width(w);
        let most = most.max(now);
        (most > 0 && (now > 0 || cut)).then_some((now, most))
    }

    /// Whether column `col` of the mode line at `line` in the window order
    /// is on a pane's sideways marker, which pane's, and how far along it.
    pub(crate) fn on_side_marker(&self, line: usize, col: usize) -> Option<(WindowId, usize)> {
        let &w = self.window_order.get(line)?;
        let (_, tracks) = self.mode_line_parts(w, self.width as usize);
        tracks.into_iter().find_map(|(pane, from, track)| {
            let start = from + self.side_marker(pane, track)?;
            (start..start + SIDE_COLUMNS)
                .contains(&col)
                .then_some((pane, col - start))
        })
    }

    /// `drag_side_marker`: the pane's lines scrolled sideways so its marker
    /// is where the pointer is, keeping hold of it where it was taken; at
    /// the left, they aren't scrolled, at the right, as far as they go. The
    /// cursor's line keeps the cursor in view, as the wheel's sideways
    /// scroll does.
    pub(crate) fn drag_side_marker(&mut self) -> CommandResult {
        let Some(Drag::SideMarker {
            pane, grab, line, ..
        }) = self.drag
        else {
            return Ok(());
        };
        let col = self.pointer.map_or(0, |p| p.col);
        let Some(&w) = self.window_order.get(line) else {
            return Ok(());
        };
        let (_, tracks) = self.mode_line_parts(w, self.width as usize);
        let Some((_, from, track)) = tracks.into_iter().find(|t| t.0 == pane) else {
            return Ok(());
        };
        let Some((now, most)) = self.sideways_range(pane) else {
            return Ok(());
        };
        let span = track - SIDE_COLUMNS;
        let at = col.saturating_sub(from + grab).min(span);
        let to = match at == span {
            true => most,
            false => (at * most + span / 2) / span,
        };
        let (right, columns) = (to > now, to.abs_diff(now));
        if self.find_window() == Some(pane) {
            self.note_find_scroll(pane);
            self.scroll_sideways_only(pane, right, columns);
        } else {
            self.scroll_sideways(pane, right, columns);
        }
        Ok(())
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
