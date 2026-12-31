//! Screen rows (new): how a buffer's lines fill a window's rows.
//!
//! In a buffer that wraps (`%wrap`, toggled with `wu`), a line too long for
//! the window goes on over more rows, broken after a space where it can be,
//! and each row after the first starts under the line's indentation (and
//! under a list marker, by `%wrap_indent`). Otherwise a line is one row,
//! cut off with `$`; the cursor's own row slides sideways to keep the
//! cursor in view, with a `$` at its left edge (see `Editor::segments`).
//!
//! Line numbers (`wk`) take a column at the left of each window; only a
//! line's first row shows its number.
//!
//! Moving up and down, scrolling and paging go by these rows, so in a
//! buffer that wraps they move through a long line a row at a time.

use crate::buffer::{Buffer, BufferId};
use crate::editor::Editor;
use crate::screen::columns;
use crate::text::Text;
use crate::window::WindowId;
use std::collections::HashMap;
use std::rc::Rc;
use unicode_segmentation::UnicodeSegmentation;

/// Lines' rows by buffer, line and width, each with what it was worked out for:
/// the buffer's edits, the width, the language and whether it wraps. A
/// long line is asked for its rows many times after each key; wrapping it
/// again each time would be slow.
#[derive(Debug, Default)]
pub(crate) struct RowCache {
    lines: HashMap<(BufferId, usize, usize), Cached>,
}

/// A line's rows, and what they were worked out for.
type Cached = (CacheKey, Rc<[RowSpan]>);

/// The buffer's edits, the width, the language, and whether it wraps.
type CacheKey = (u64, usize, usize, bool);

/// A buffer as a window shows it: wrapped to its columns for text.
#[derive(Clone, Copy, Debug)]
pub(crate) struct View {
    pub b: BufferId,
    pub columns: usize,
}

/// One screen row of a line: its text, and the column its text starts at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RowSpan {
    pub start: usize,
    pub end: usize,
    pub indent: usize,
    /// The line's first row.
    pub first: bool,
    /// The line's last row.
    pub last: bool,
}

impl RowSpan {
    /// Whether `pos` is shown on this row (a line's end is on its last).
    pub fn holds(&self, pos: usize) -> bool {
        pos >= self.start && (pos < self.end || (self.last && pos == self.end))
    }
}

/// The text from `start` to `end` (within one line) in rows `width`
/// columns wide, the first starting at column `first_col` and the others at
/// `hang`. Breaks after the last space that fits, else where the row is
/// full; a row always takes at least one character.
pub(crate) fn wrap(
    text: &Text,
    start: usize,
    end: usize,
    first_col: usize,
    hang: usize,
    width: usize,
) -> Vec<(usize, usize, usize)> {
    let line = text.line_of(start);
    let s: String = text
        .line_chars(line, start - text.line_start(line))
        .take(end - start)
        .collect();
    let graphemes: Vec<(usize, &str)> = {
        let mut pos = start;
        s.graphemes(true)
            .map(|g| {
                let p = pos;
                pos += g.chars().count();
                (p, g)
            })
            .collect()
    };
    let mut rows = Vec::new();
    let (mut i, mut row_start, mut col) = (0, start, first_col);
    let mut row_indent = first_col;
    // The grapheme after the last space in this row, and its index.
    let mut after_space: Option<(usize, usize)> = None;
    while i < graphemes.len() {
        let (pos, g) = graphemes[i];
        let w = columns(g, col).max(1);
        if col + w > width && pos > row_start {
            let (brk, at) = match after_space {
                Some((p, j)) if p > row_start => (p, j),
                _ => (pos, i),
            };
            rows.push((row_start, brk, row_indent));
            row_start = brk;
            row_indent = hang;
            col = hang;
            after_space = None;
            i = at;
            continue;
        }
        col += w;
        i += 1;
        if g == " " || g == "\t" {
            after_space = Some((pos + 1, i));
        }
    }
    rows.push((row_start, end, row_indent));
    rows
}

/// The column reached from column `col` at `from` by the text up to `to`
/// (within one line).
pub(crate) fn advance(text: &Text, from: usize, to: usize, mut col: usize) -> usize {
    let line = text.line_of(from);
    let s: String = text
        .line_chars(line, from - text.line_start(line))
        .take(to - from)
        .collect();
    for g in s.graphemes(true) {
        col += columns(g, col);
    }
    col
}

impl Editor {
    /// Columns the line numbers take in windows showing buffer `b`: none in
    /// a preview or a diff, but side by side, the old side has the old
    /// file's, as its lines are the old file's (the user's, 2026-12-31).
    pub(crate) fn gutter(&self, b: BufferId) -> usize {
        let buffer = &self.buffers[b];
        if !self.numbers_shown(b) {
            // New: with no numbers, a column for change marks, and a
            // space before the text (the user's, 2026-12-31).
            return 2 * usize::from(self.mark_column(b));
        }
        let digits = buffer.text.line_count().max(1).ilog10() as usize + 1;
        digits.max(3) + 1
    }

    /// Whether buffer `b` shows line numbers: with them on, but not in a
    /// preview, unless it's the old side of a diff side by side.
    pub(crate) fn numbers_shown(&self, b: BufferId) -> bool {
        self.line_numbers && (self.buffers[b].preview.is_none() || self.is_side_by_side(b))
    }

    /// The columns before window `w`'s text: its line numbers; or, in a
    /// pane after a divider without them, a blank one, to keep the text off
    /// the divider (new). None in a pane too narrow for them and a column of
    /// text, so the numbers don't spill into the next pane, and a column's
    /// left for a line's `$`.
    pub(crate) fn window_gutter(&self, w: WindowId) -> usize {
        let g = match self.gutter(self.windows[w].buffer) {
            0 if self.row_of(w) != w => 1,
            g => g,
        };
        if g < self.windows[w].width { g } else { 0 }
    }

    /// What window `w` shows, for working out its rows.
    pub(crate) fn view(&self, w: WindowId) -> View {
        let win = &self.windows[w];
        View {
            b: win.buffer,
            columns: win.width.saturating_sub(self.window_gutter(w)).max(2),
        }
    }

    /// Columns for text in window `w`.
    pub(crate) fn text_width(&self, w: WindowId) -> usize {
        self.view(w).columns
    }

    /// The rows of line `line` of a buffer, as a view of it shows them.
    pub(crate) fn line_rows(&self, v: View, line: usize) -> Rc<[RowSpan]> {
        let b = v.b;
        let buffer = &self.buffers[b];
        if !buffer.wrap {
            let start = buffer.text.line_start(line);
            let end = buffer.text.eol(start);
            return Rc::new([RowSpan {
                start,
                end,
                indent: 0,
                first: true,
                last: true,
            }]);
        }
        let key = (buffer.edits, v.columns, buffer.language, buffer.wrap);
        if let Some((k, rows)) = self.row_cache.borrow().lines.get(&(b, line, v.columns))
            && *k == key
        {
            return rows.clone();
        }
        let rows: Rc<[RowSpan]> = self.wrap_line(v, line).into();
        let mut cache = self.row_cache.borrow_mut();
        if cache.lines.len() > 1000 {
            cache.lines.clear();
        }
        cache
            .lines
            .insert((b, line, v.columns), (key, rows.clone()));
        rows
    }

    fn wrap_line(&self, v: View, line: usize) -> Vec<RowSpan> {
        let buffer = &self.buffers[v.b];
        let text = &buffer.text;
        let start = text.line_start(line);
        let end = text.eol(start);
        let spans = if buffer.wrap {
            let width = v.columns - 1;
            wrap(text, start, end, 0, self.hang(buffer, start, width), width)
        } else {
            vec![(start, end, 0)]
        };
        let n = spans.len();
        spans
            .into_iter()
            .enumerate()
            .map(|(i, (start, end, indent))| RowSpan {
                start,
                end,
                indent,
                first: i == 0,
                last: i + 1 == n,
            })
            .collect()
    }

    /// Where a wrapped line's rows after the first start: under its
    /// indentation and anything its language's `%wrap_indent` matches there,
    /// unless that's more than half the row.
    fn hang(&self, buffer: &Buffer, start: usize, width: usize) -> usize {
        let text = &buffer.text;
        let line: String = text
            .line_chars(text.line_of(start), 0)
            .take_while(|&c| c != '\n')
            .take(200)
            .collect();
        let body = line.trim_start_matches([' ', '\t']);
        let mut prefix = &line[..line.len() - body.len()];
        if let Some(m) = self.languages[buffer.language]
            .wrap_indent
            .as_ref()
            .and_then(|re| re.find(body))
            .filter(|m| m.start() == 0)
        {
            prefix = &line[..line.len() - body.len() + m.end()];
        }
        let mut col = 0;
        for g in prefix.graphemes(true) {
            col += columns(g, col);
        }
        if col * 2 > width { 0 } else { col }
    }

    /// The row of a view that shows `pos`.
    pub(crate) fn row_at(&self, v: View, pos: usize) -> RowSpan {
        let text = &self.buffers[v.b].text;
        let rows = self.line_rows(v, text.line_of(pos));
        rows.iter()
            .copied()
            .find(|r| r.holds(pos))
            .unwrap_or(rows[rows.len() - 1])
    }

    /// The start of the row after the one showing `pos`, if there is one.
    pub(crate) fn next_row(&self, v: View, pos: usize) -> Option<usize> {
        let row = self.row_at(v, pos);
        let text = &self.buffers[v.b].text;
        if !row.last {
            Some(row.end)
        } else if row.end < text.len() {
            Some(row.end + 1)
        } else {
            None
        }
    }

    /// The start of the row before the one showing `pos`, if there is one.
    pub(crate) fn previous_row(&self, v: View, pos: usize) -> Option<usize> {
        let row = self.row_at(v, pos);
        if !row.first {
            return Some(self.row_at(v, row.start - 1).start);
        }
        if row.start == 0 {
            return None;
        }
        let text = &self.buffers[v.b].text;
        let line = text.line_of(row.start) - 1;
        self.line_rows(v, line).last().map(|r| r.start)
    }

    /// How many rows down from the row starting at `top` the row showing
    /// `pos` is, if it's fewer than `limit`.
    pub(crate) fn rows_down(&self, v: View, top: usize, pos: usize, limit: usize) -> Option<usize> {
        if pos < top {
            return None;
        }
        let buffer = &self.buffers[v.b];
        let text = &buffer.text;
        let (top_line, pos_line) = (text.line_of(top), text.line_of(pos));
        if !buffer.wrap {
            let n = pos_line - top_line;
            return (n < limit).then_some(n);
        }
        let mut n = 0;
        for line in top_line..=pos_line {
            for &r in self.line_rows(v, line).iter() {
                // Rows of the top line above the top.
                if r.start < top {
                    continue;
                }
                if r.holds(pos) {
                    return (n < limit).then_some(n);
                }
                n += 1;
                if n >= limit {
                    return None;
                }
            }
        }
        None
    }

    /// Whether window `w` shows `pos`.
    pub(crate) fn window_shows_pos(&self, w: WindowId, pos: usize) -> bool {
        let win = &self.windows[w];
        let top = self.buffers[win.buffer].pos(win.top);
        self.rows_down(self.view(w), top, pos, win.height).is_some()
    }

    /// The screen column of `pos` in its row (not counting line numbers).
    pub(crate) fn row_column(&self, v: View, pos: usize) -> usize {
        let row = self.row_at(v, pos);
        let text = &self.buffers[v.b].text;
        let mut col = row.indent;
        let line = text.line_of(row.start);
        let s: String = text
            .line_chars(line, row.start - text.line_start(line))
            .take(pos - row.start)
            .collect();
        for g in s.graphemes(true) {
            col += columns(g, col);
        }
        col
    }

    /// The position in the row starting at `start` at screen column `col`:
    /// the character covering it, else the row's end (for a row that goes
    /// on to another, its last character).
    pub(crate) fn pos_in_row(&self, v: View, start: usize, col: usize) -> usize {
        let row = self.row_at(v, start);
        let text = &self.buffers[v.b].text;
        let line = text.line_of(row.start);
        let s: String = text
            .line_chars(line, row.start - text.line_start(line))
            .take(row.end - row.start)
            .collect();
        let (mut c, mut pos) = (row.indent, row.start);
        for g in s.graphemes(true) {
            let w = columns(g, c);
            if col < c + w {
                return pos;
            }
            c += w;
            pos += g.chars().count();
        }
        if row.last || row.end == row.start {
            row.end
        } else {
            text.prev_grapheme(row.end)
        }
    }

    /// The window's top moved to the start of its row, and the window
    /// recentred on its cursor if it doesn't show it, the cursor's row
    /// `(height-1)/2` rows from the top (`SCREEN.RAT:128-137`). New: if
    /// that was only because the window shrank, its old top comes back as
    /// soon as it has grown enough to show the cursor from there, unless
    /// it's been scrolled since. Every change of size comes through here
    /// once the commands waiting have run, so none of them sees to it.
    ///
    /// New: with the cursor on the last line of a shell's log, that line goes
    /// at the bottom of the window, as in a terminal, and stays there as the
    /// window grows.
    pub(crate) fn place_window(&mut self, w: WindowId) {
        let win = &self.windows[w];
        // Squashed: as it was, for when it's opened.
        if win.height == 0 || win.width == 0 {
            return;
        }
        let (b, mut height, placed) = (win.buffer, win.height, win.placed);
        // The find box may take the top rows: the cursor stays off the
        // last.
        let box_rows = self.find_rows(w);
        if height > box_rows {
            height -= box_rows;
        }
        let buffer = &self.buffers[b];
        let (old, dot) = (buffer.pos(win.top), buffer.pos(win.dot));
        let v = self.view(w);
        // As it was placed last: a pane may have been narrower or wider.
        let was = View {
            columns: match win.placed_columns {
                0 => v.columns,
                c => c,
            },
            ..v
        };
        let grew = height > placed || v.columns > was.columns;
        let shrank = height < placed || v.columns < was.columns;
        let start = |pos| self.row_at(v, pos).start;
        let shows = |top, height| self.rows_down(v, top, dot, height).is_some();
        let showed = |top| self.rows_down(was, top, dot, placed).is_some();
        let mut top = start(old);
        // The tops before it shrank, while it's where shrinking put it.
        let mut before: Vec<usize> = win
            .shrunk_from
            .iter()
            .map(|&t| start(buffer.pos(t)))
            .collect();
        if before.pop() != Some(top) {
            before.clear();
        }
        if grew && let Some(i) = before.iter().position(|&back| shows(back, height)) {
            top = before[i];
            before.truncate(i);
        }
        let last_line = buffer.like_terminal && buffer.text.eol(dot) == buffer.len();
        // Scrolled by the wheel with the find box open: as it was put.
        let scrolled = self.find_scrolled.is_some() && self.find_window() == Some(w);
        if (!shows(top, height) && !scrolled) || (last_line && grew) {
            if shrank && showed(top) {
                before.push(top);
            } else {
                before.clear();
            }
            top = start(dot);
            let above = height.saturating_sub(1);
            for _ in 0..if last_line { above } else { above / 2 } {
                match self.previous_row(v, top) {
                    Some(p) => top = p,
                    None => break,
                }
            }
        }
        let t = self.windows[w].top;
        self.buffers[b].set_pos(t, top);
        if !before.is_empty() {
            before.push(top);
        }
        self.set_shrunk_from(w, &before);
        self.windows[w].placed = height;
        self.windows[w].placed_columns = v.columns;
        // The cursor's line slides as little as it can (only the current
        // window's does).
        let buffer = &self.buffers[b];
        let slide = if scrolled {
            self.windows[w].slide
        } else if buffer.wrap || w != self.current {
            0
        } else {
            let (text, dot) = (&buffer.text, buffer.pos(self.windows[w].dot));
            let col = crate::column::column_of(text, dot);
            let end = crate::column::column_of(text, text.eol(dot));
            let win = &self.windows[w];
            crate::editor::line_skip(win.hscroll, win.slide, col, end, self.text_width(w))
        };
        self.windows[w].slide = slide;
    }

    /// New: scrolls window `w` sideways by `columns`, right (showing what's
    /// further right) or left, no further than the longest line it shows
    /// needs. The cursor comes along to the nearest column still shown, as
    /// scrolling up and down keeps it in the window, so its line goes with
    /// the others (the user's choice). Whether it moved.
    pub(crate) fn scroll_sideways(&mut self, w: WindowId, right: bool, columns: usize) -> bool {
        let moved = self.scroll_sideways_only(w, right, columns);
        self.bring_cursor_sideways(w);
        moved
    }

    /// Scrolls window `w` sideways, leaving its cursor where it is, as the
    /// wheel does with the find box open there; whether it moved.
    pub(crate) fn scroll_sideways_only(
        &mut self,
        w: WindowId,
        right: bool,
        columns: usize,
    ) -> bool {
        if self.buffers[self.windows[w].buffer].wrap {
            return false;
        }
        let (most, _) = self.sideways_room(w);
        let now = self.windows[w].hscroll;
        let to = match right {
            true => now.saturating_add(columns).min(most.max(now)),
            false => now.saturating_sub(columns),
        };
        let win = &mut self.windows[w];
        (win.hscroll, win.slide) = (to, to);
        to != now
    }

    /// How far window `w` can scroll sideways, by the lines it shows: till
    /// the widest's end is halfway across; and how wide that is.
    pub(crate) fn sideways_room(&self, w: WindowId) -> (usize, usize) {
        let win = &self.windows[w];
        let buffer = &self.buffers[win.buffer];
        let text = &buffer.text;
        let first = text.line_of(buffer.pos(win.top));
        let last = (first + win.height).min(text.line_count());
        let longest = (first..last)
            .map(|l| crate::column::column_of(text, text.eol(text.line_start(l))))
            .max()
            .unwrap_or(0);
        let room = self.text_width(w).saturating_sub(2).max(1);
        (longest.saturating_sub(room / 2), longest)
    }

    /// The cursor of window `w` to the nearest column shown at its sideways
    /// scroll, on its line; at the line's end if that's short of them.
    fn bring_cursor_sideways(&mut self, w: WindowId) {
        let room = self.text_width(w).saturating_sub(2).max(1);
        let win = &self.windows[w];
        let h = win.hscroll;
        let buffer = &self.buffers[win.buffer];
        let (text, dot) = (&buffer.text, buffer.pos(win.dot));
        let col = crate::column::column_of(text, dot);
        let (first, last) = (if h == 0 { 0 } else { h + 1 }, h + room);
        if (first..=last).contains(&col) {
            return;
        }
        let to = match col < first {
            true => crate::column::pos_at_column(text, dot, first),
            false => crate::column::line_graphemes(text, dot)
                .filter(|&(_, c, _)| c <= last)
                .last()
                .map_or(text.bol(dot), |(p, _, _)| p),
        };
        let current = self.current;
        self.current = w;
        self.set_dot(to);
        self.current = current;
    }

    /// `scroll_screen_left` and `scroll_screen_right`: the current window a
    /// screen sideways.
    pub(crate) fn scroll_screen(&mut self, right: bool) -> crate::commands::CommandResult {
        let w = self.current;
        let room = self.text_width(w).saturating_sub(2).max(1);
        self.scroll_current_sideways(right, room)
    }

    /// `scroll_sideways_to_start` and `scroll_sideways_to_end`: the current
    /// window as far sideways as it goes.
    pub(crate) fn scroll_sideways_all_the_way(
        &mut self,
        right: bool,
    ) -> crate::commands::CommandResult {
        self.scroll_current_sideways(right, usize::MAX)
    }

    fn scroll_current_sideways(
        &mut self,
        right: bool,
        columns: usize,
    ) -> crate::commands::CommandResult {
        let w = self.current;
        if self.buffers[self.windows[w].buffer].wrap {
            return Err(crate::commands::CommandError::msg(
                "Lines wrap here: there's nothing to the side.",
            ));
        }
        match self.scroll_sideways(w, right, columns) {
            true => Ok(()),
            false => Err(crate::commands::CommandError::bell()),
        }
    }

    /// Sets a window's tops before and after it shrank, or none, kept in
    /// its buffer so that they move with edits.
    pub(crate) fn set_shrunk_from(&mut self, w: WindowId, tops: &[usize]) {
        let win = &mut self.windows[w];
        let buffer = &mut self.buffers[win.buffer];
        for t in win.shrunk_from.drain(..) {
            buffer.remove_position(t);
        }
        win.shrunk_from = tops.iter().map(|&t| buffer.new_position(t)).collect();
    }
}
