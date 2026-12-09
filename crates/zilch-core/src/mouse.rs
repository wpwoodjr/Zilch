//! The mouse (new; the original ran on terminals without one). The front
//! end reports the left button and the wheel by screen row and column; the
//! core, which knows the layout, finds the window and text position
//! (plan section 3.8).
//!
//! - A click in a window's text makes it current and moves the cursor there,
//!   in any mode.
//! - Dragging across text sets marks 1 and 2, and highlights the region
//!   while the button is down.
//! - Dragging a mode line moves the boundary between two windows.
//! - The wheel scrolls the window under the pointer.
//! - A double-click in the buffer list, help or a preview is Return.

use crate::bindings::Mode;
use crate::editor::Editor;
use crate::keys::Key;
use crate::screen::columns;
use crate::window::WindowId;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseKind {
    /// The left button.
    Press,
    Drag,
    Release,
    ScrollUp,
    ScrollDown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mouse {
    pub kind: MouseKind,
    pub row: u16,
    pub col: u16,
}

/// What a drag is moving.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Drag {
    /// Text, from `anchor`; `moved` once the pointer has left it.
    Text {
        window: WindowId,
        anchor: usize,
        moved: bool,
    },
    /// The mode line of the window at this place in the window order.
    ModeLine(usize),
}

/// A row of a window: the text it shows, from `start` to `end`, after
/// `indent` blank columns (the insert-mode split line).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Segment {
    pub start: usize,
    pub end: usize,
    /// The column its text starts at, before sliding.
    pub indent: usize,
    pub with_cursor: bool,
    /// Columns slid off the left, to keep the cursor in view.
    pub skip: usize,
    /// A `$` at the left edge for what's slid off.
    pub dollar: bool,
    /// The line number it shows, on a line's first row.
    pub number: Option<usize>,
}

enum Hit {
    Text(WindowId, usize),
    ModeLine(usize),
}

/// Lines scrolled by one turn of the wheel.
const WHEEL_LINES: usize = 3;
/// Two presses on the same place within this many milliseconds are a
/// double-click.
const DOUBLE_CLICK_MS: u64 = 500;

impl Editor {
    pub fn handle_mouse(&mut self, m: Mouse) {
        // Not at prompts, in the calculator, or while macros run.
        if self.prompt.is_some() || self.mode == Mode::Calc || self.is_busy() {
            self.drag = None;
            return;
        }
        self.last_input = self.now;
        self.check_focus();
        match m.kind {
            MouseKind::Press => self.press(m),
            MouseKind::Drag => self.drag_to(m),
            MouseKind::Release => {
                self.drag_to(m);
                if let Some(Drag::Text {
                    moved: true,
                    anchor,
                    ..
                }) = self.drag
                {
                    let dot = self.dot();
                    let buffer = self.current_buffer();
                    buffer.set_mark(0, anchor);
                    buffer.set_mark(1, dot);
                    self.set_message("Marks 1 and 2 set.");
                }
                self.drag = None;
            }
            MouseKind::ScrollUp | MouseKind::ScrollDown => {
                // The window under the pointer, or whose mode line it's on.
                if let Some(w) = self.window_at(m.row) {
                    self.scroll_window(w, m.kind == MouseKind::ScrollDown);
                }
            }
        }
        self.check_focus();
        self.adjust_windows();
    }

    fn press(&mut self, m: Mouse) {
        let double = self.last_press.is_some_and(|(t, r, c)| {
            (r, c) == (m.row, m.col) && self.now.saturating_sub(t) <= DOUBLE_CLICK_MS
        });
        self.last_press = Some((self.now, m.row, m.col));
        match self.locate(m.row, m.col) {
            Some(Hit::Text(w, pos)) => {
                self.forget_cancel();
                self.seal_groups();
                self.current = w;
                self.set_dot(pos);
                self.drag = Some(Drag::Text {
                    window: w,
                    anchor: pos,
                    moved: false,
                });
                if double && (self.special.is_some() || self.in_preview()) {
                    self.last_press = None;
                    self.drag = None;
                    self.handle_key(Key::Char('\r'));
                }
            }
            Some(Hit::ModeLine(i)) if i + 1 < self.window_order.len() => {
                self.drag = Some(Drag::ModeLine(i));
            }
            _ => self.drag = None,
        }
    }

    fn drag_to(&mut self, m: Mouse) {
        match self.drag {
            Some(Drag::Text {
                window,
                anchor,
                moved,
            }) => {
                if self.current != window || !self.windows.contains_key(window) {
                    self.drag = None;
                    return;
                }
                // Beyond the window, it scrolls a line at a time.
                let (top, height) = self.rows_of(window);
                let row = if (m.row as usize) < top {
                    self.scroll_window(window, false);
                    top
                } else if m.row as usize >= top + height {
                    self.scroll_window(window, true);
                    top + height - 1
                } else {
                    m.row as usize
                };
                let pos = self.pos_at(window, row - top, m.col as usize);
                self.set_dot(pos);
                self.drag = Some(Drag::Text {
                    window,
                    anchor,
                    moved: moved || pos != anchor,
                });
            }
            Some(Drag::ModeLine(i)) => self.move_mode_line(i, m.row as usize),
            None => {}
        }
    }

    /// The first screen row of a window's text, and its height.
    fn rows_of(&self, w: WindowId) -> (usize, usize) {
        let mut row = 0;
        for &v in &self.window_order {
            let h = self.windows[v].height;
            if v == w {
                return (row, h);
            }
            row += h + 1;
        }
        (0, 0)
    }

    fn locate(&self, row: u16, col: u16) -> Option<Hit> {
        let row = row as usize;
        let mut top = 0;
        for (i, &w) in self.window_order.iter().enumerate() {
            let h = self.windows[w].height;
            if row < top + h {
                return Some(Hit::Text(w, self.pos_at(w, row - top, col as usize)));
            }
            if row == top + h {
                return Some(Hit::ModeLine(i));
            }
            top += h + 1;
        }
        None
    }

    fn window_at(&self, row: u16) -> Option<WindowId> {
        let mut top = 0;
        for &w in &self.window_order {
            top += self.windows[w].height + 1;
            if (row as usize) < top {
                return Some(w);
            }
        }
        None
    }

    /// The text position shown at a row of a window and a column: the
    /// character there, or the end of the line if the column is past it.
    fn pos_at(&self, w: WindowId, row: usize, col: usize) -> usize {
        let b = self.windows[w].buffer;
        let text = &self.buffers[b].text;
        let Some(Some(seg)) = self.segments(w).get(row).copied() else {
            return text.len();
        };
        // Past the line numbers, and before sliding.
        let col = col.saturating_sub(self.gutter(b)) + seg.skip;
        if col < seg.indent {
            return seg.start;
        }
        let line = text.line_of(seg.start);
        let s: String = text
            .line_chars(line, seg.start - text.line_start(line))
            .take(seg.end - seg.start)
            .collect();
        let (mut c, mut pos) = (seg.indent, seg.start);
        for g in s.graphemes(true) {
            let w = columns(g, c).max(1);
            if col < c + w {
                return pos;
            }
            c += w;
            pos += g.chars().count();
        }
        seg.end
    }

    /// Scrolls a window a few lines, keeping its cursor in it.
    fn scroll_window(&mut self, w: WindowId, down: bool) {
        let current = self.current;
        self.current = w;
        for _ in 0..WHEEL_LINES {
            let _ = if down {
                crate::commands::scroll_one_line_up_command(self)
            } else {
                crate::commands::scroll_one_line_down_command(self)
            };
        }
        self.current = current;
    }

    /// Moves the mode line of window `i` to `row`, between the window and
    /// the next, keeping each at least its minimum size (`w#`).
    fn move_mode_line(&mut self, i: usize, row: usize) {
        let (a, b) = (self.window_order[i], self.window_order[i + 1]);
        let (top, ha) = self.rows_of(a);
        let hb = self.windows[b].height;
        let (min_a, min_b) = (
            self.windows[a].min_height.max(1),
            self.windows[b].min_height.max(1),
        );
        let total = ha + hb;
        if total < min_a + min_b {
            return;
        }
        let new_a = row.saturating_sub(top).clamp(min_a, total - min_b);
        self.windows[a].height = new_a;
        self.windows[b].height = total - new_a;
    }

    /// The region being dragged out in a window, to highlight.
    pub(crate) fn dragged(&self, w: WindowId) -> Option<(usize, usize)> {
        match self.drag {
            Some(Drag::Text {
                window,
                anchor,
                moved: true,
            }) if window == w => {
                let dot = self.buffers[self.windows[w].buffer].pos(self.windows[w].dot);
                Some((anchor.min(dot), anchor.max(dot)))
            }
            _ => None,
        }
    }
}
