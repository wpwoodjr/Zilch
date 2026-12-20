//! The mouse (new; the original ran on terminals without one). The front
//! end reports buttons and the wheel by screen row and column; the core,
//! which knows the layout, finds the window and text position, and sends
//! the event to the bindings as a key: `<Click>`, `<DoubleClick>`,
//! `<Drag>`, `<WheelUp>`, `<ModeLineDrag>` and so on, with Shift, Ctrl or
//! Alt if held (plan section 3.8). Where it happened is kept in
//! `Editor::pointer` for the command bound to it (`move_to_pointer`,
//! `select_to_pointer`, `scroll_up_at_pointer`, `move_mode_line`).
//!
//! A press starts a drag of the text or of a mode line, whichever it was
//! on; `<Drag>` then comes each time the pointer reaches another cell, and
//! `<Release>` when the button is let go. Unbound events do nothing.

use crate::bindings::Mode;
use crate::commands::{CommandError, CommandResult};
use crate::editor::Editor;
use crate::keys::{Area, Base, Gesture, Key, Mods, Named};
use crate::screen::columns;
use crate::sizes::Squeeze;
use crate::window::WindowId;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseKind {
    Press,
    Drag,
    Release,
    /// The pointer moved with no button held. Terminals don't always report
    /// a release beyond their edges; this ends a drag in its place.
    Move,
    ScrollUp,
    ScrollDown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mouse {
    pub kind: MouseKind,
    /// For a press: drags and releases are the left button's.
    pub button: Button,
    pub mods: Mods,
    pub row: u16,
    pub col: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Left,
    Middle,
    Right,
}

impl Mouse {
    /// The left button, with no modifiers.
    pub fn left(kind: MouseKind, row: u16, col: u16) -> Mouse {
        Mouse {
            kind,
            button: Button::Left,
            mods: Mods(0),
            row,
            col,
        }
    }
}

/// Where a mouse event happened.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Pointer {
    /// The window whose text or mode line it was on.
    pub window: Option<WindowId>,
    /// The text position, for an event on text.
    pub pos: Option<usize>,
    /// The mode line, by place in the window order.
    pub mode_line: Option<usize>,
    pub row: usize,
    pub col: usize,
    /// Whether it's a drag, which may be beyond the window.
    pub dragging: bool,
}

/// What a drag is moving.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Drag {
    /// Text in a window.
    Text { window: WindowId },
    /// The mode line of the window at this place in the window order.
    ModeLine(usize),
}

/// The windows' heights, from the top, for dragging mode lines.
#[derive(Clone, Debug, Default)]
pub(crate) struct WindowSizes {
    heights: Vec<(WindowId, usize)>,
    /// How many rows each has after the end of its file.
    blank: Vec<usize>,
    /// What's been taken from each (sizes.rs).
    squeezed: Vec<Vec<Squeeze>>,
}

impl WindowSizes {
    /// Whether they're for the same windows, filling as many rows.
    fn same_screen(&self, other: &WindowSizes) -> bool {
        let windows = |s: &WindowSizes| s.heights.iter().map(|h| h.0).collect::<Vec<_>>();
        let rows = |s: &WindowSizes| s.heights.iter().map(|h| h.1).sum::<usize>();
        windows(self) == windows(other) && rows(self) == rows(other)
    }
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
/// While the button is held after a drag across text, `<Drag>` comes again
/// this often, so dragging past a window's edge scrolls without moving.
const DRAG_REPEAT_MS: u64 = 50;
/// How often dragging scrolls a line: on the window's top or bottom row,
/// one row beyond it, and further (never from the screen's last row).
const DRAG_SCROLL_MS: [u64; 3] = [100, 66, 33];
/// Two presses on the same place within this many milliseconds are a
/// double-click.
const DOUBLE_CLICK_MS: u64 = 500;

impl Editor {
    pub fn handle_mouse(&mut self, mut m: Mouse) {
        if self.menu.is_some() {
            self.menu_mouse(m);
            self.track_prompt();
            return;
        }
        // A move with no button held: the button was let go, if a drag
        // didn't hear it, where the drag last was.
        if m.kind == MouseKind::Move {
            let (Some(_), Some((row, col))) = (self.drag, self.drag_cell) else {
                return;
            };
            m = Mouse {
                kind: MouseKind::Release,
                row,
                col,
                ..m
            };
        }
        // Not at prompts, in the calculator, or while macros run.
        if self.prompt.is_some() || self.mode == Mode::Calc || self.is_busy() {
            self.drag = None;
            return;
        }
        self.last_input = self.now;
        self.check_focus();
        let (row, col) = (m.row as usize, m.col as usize);
        let mut pointer = Pointer {
            row,
            col,
            ..Pointer::default()
        };
        // A release somewhere new is the drag's last move, then the release.
        if m.kind == MouseKind::Release
            && self.drag.is_some()
            && self.drag_cell != Some((m.row, m.col))
        {
            self.handle_mouse(Mouse {
                kind: MouseKind::Drag,
                ..m
            });
        }
        let kind = m.kind;
        if matches!(kind, MouseKind::Press | MouseKind::Drag) {
            self.drag_cell = Some((m.row, m.col));
        }
        match kind {
            MouseKind::Press => {
                self.drag_mods = m.mods;
                self.pressed_mode_line = None;
                self.drag_repeat = None;
                self.drag_scrolled = None;
            }
            MouseKind::Drag if matches!(self.drag, Some(Drag::Text { .. })) => {
                self.drag_repeat = Some(self.now + DRAG_REPEAT_MS);
            }
            _ => {}
        }
        let event = match kind {
            MouseKind::Press => {
                self.cancel_prefix();
                let same = self.last_press.is_some_and(|(t, r, c)| {
                    (r, c) == (m.row, m.col) && self.now.saturating_sub(t) <= DOUBLE_CLICK_MS
                });
                self.last_press = Some((self.now, m.row, m.col));
                self.clicks = if same && self.clicks < 3 {
                    self.clicks + 1
                } else {
                    1
                };
                // The rest of a run of clicks on a mode line are on it too,
                // wherever sizing its window moved it.
                let started = self
                    .clicked_mode_line
                    .filter(|_| self.clicks > 1)
                    .and_then(|w| self.window_order.iter().position(|&x| x == w));
                let area = if let Some(i) = started {
                    pointer.mode_line = Some(i);
                    pointer.window = self.clicked_mode_line;
                    Area::ModeLine
                } else {
                    self.hit(&mut pointer)
                };
                self.clicked_mode_line = pointer.window.filter(|_| area == Area::ModeLine);
                if m.button == Button::Left {
                    self.drag = match (pointer.window, pointer.pos, pointer.mode_line) {
                        _ if started.is_some() || area.is_button() => None,
                        (Some(window), Some(_), _) => Some(Drag::Text { window }),
                        (_, _, Some(i)) => Some(Drag::ModeLine(i)),
                        _ => None,
                    };
                    self.drag_sizes = self.window_sizes();
                }
                // A button is clicked as often as it's pressed, and doesn't
                // begin a double-click on what it leaves under the pointer.
                if area.is_button() {
                    self.clicks = 1;
                    self.last_press = None;
                }
                let gesture = match (m.button, self.clicks) {
                    (Button::Middle, _) => Gesture::MiddleClick,
                    (Button::Right, _) => Gesture::RightClick,
                    (Button::Left, 1) => Gesture::Click,
                    (Button::Left, 2) => Gesture::DoubleClick,
                    (Button::Left, _) => Gesture::TripleClick,
                };
                Some((area, gesture))
            }
            MouseKind::Drag => match self.drag {
                Some(Drag::Text { window, .. }) if self.windows.contains_key(window) => {
                    // The text position only while it's in the window
                    // dragged in; beyond it, the row says which way.
                    let (top, height) = self.rows_of(window);
                    pointer.window = Some(window);
                    if (top..top + height).contains(&row) {
                        pointer.pos = Some(self.pos_at(window, row - top, col));
                    }
                    Some((Area::Text, Gesture::Drag))
                }
                Some(Drag::ModeLine(i)) => {
                    pointer.mode_line = Some(i);
                    pointer.window = self.window_order.get(i).copied();
                    Some((Area::ModeLine, Gesture::Drag))
                }
                _ => None,
            },
            MouseKind::Release => match self.drag {
                Some(Drag::Text { window, .. }) => {
                    pointer.window = Some(window);
                    Some((Area::Text, Gesture::Release))
                }
                Some(Drag::ModeLine(i)) => {
                    pointer.mode_line = Some(i);
                    pointer.window = self.window_order.get(i).copied();
                    Some((Area::ModeLine, Gesture::Release))
                }
                None => None,
            },
            MouseKind::Move => None,
            MouseKind::ScrollUp | MouseKind::ScrollDown => {
                let area = self.hit(&mut pointer);
                // The window under the pointer, or whose mode line it's on.
                pointer.window = self.window_at(m.row);
                let up = m.kind == MouseKind::ScrollUp;
                Some((
                    area,
                    if up {
                        Gesture::WheelUp
                    } else {
                        Gesture::WheelDown
                    },
                ))
            }
        };
        let key = |area, g| Key::with(m.mods, Base::Named(Named::Mouse(area, g)));
        // The `R` and the `*` do what their window's map says.
        if let Some((Area::Readonly | Area::Modified, Gesture::Click)) = event
            && let Some(w) = pointer.window
            && w != self.current
        {
            self.seal_groups();
            self.current = w;
            self.check_focus();
        }
        if let Some((area, gesture)) = event
            && let Some(key) = key(area, gesture)
        {
            pointer.dragging = gesture == Gesture::Drag;
            self.pointer = Some(pointer);
            self.fire_key(key);
            self.pointer = None;
        }
        if m.kind == MouseKind::Release {
            self.drag = None;
            self.drag_cell = None;
            self.drag_repeat = None;
            self.finish_mode_line_click();
        }
        self.check_focus();
        self.update_shown();
        self.place_windows();
    }

    /// `<Drag>` again, with the pointer where it is, while the button is
    /// held after a drag across text.
    pub(crate) fn repeat_drag(&mut self) {
        let (Some(due), Some((row, col))) = (self.drag_repeat, self.drag_cell) else {
            return;
        };
        if self.now < due {
            return;
        }
        self.handle_mouse(Mouse {
            kind: MouseKind::Drag,
            button: Button::Left,
            mods: self.drag_mods,
            row,
            col,
        });
    }

    /// Fills in where a press or the wheel is, and says which area it's in.
    fn hit(&self, p: &mut Pointer) -> Area {
        match self.locate(p.row as u16, p.col as u16) {
            Some(Hit::Text(w, pos)) => {
                p.window = Some(w);
                p.pos = Some(pos);
                Area::Text
            }
            Some(Hit::ModeLine(i)) => {
                p.mode_line = Some(i);
                p.window = self.window_order.get(i).copied();
                let Some(w) = p.window else {
                    return Area::ModeLine;
                };
                let mut end = 0;
                let parts = self.mode_line_layout(w, self.width as usize);
                let part = parts.iter().find(|(text, _)| {
                    end += text.width();
                    p.col < end
                });
                part.and_then(|&(_, area)| area).unwrap_or(Area::ModeLine)
            }
            None => Area::MessageLine,
        }
    }

    fn pointer(&self) -> Result<Pointer, CommandError> {
        self.pointer.ok_or_else(CommandError::bell)
    }

    /// `delete_window_at_pointer`: the window whose mode line (or text) the
    /// pointer is on; its buffer stays. The buffer list's or help's closes
    /// it, as does the only window there.
    pub(crate) fn delete_window_at_pointer(&mut self) -> CommandResult {
        let w = self.pointer()?.window.ok_or_else(CommandError::bell)?;
        self.seal_groups();
        if self.closes_special(w) {
            self.leave_special();
            return Ok(());
        }
        self.delete_window(w)
    }

    /// `move_to_pointer`: the window clicked in becomes current, with the
    /// cursor where the pointer is.
    pub(crate) fn move_to_pointer(&mut self) -> CommandResult {
        let p = self.pointer()?;
        let (Some(w), Some(pos)) = (p.window, p.pos) else {
            return Err(CommandError::bell());
        };
        self.seal_groups();
        self.current = w;
        self.set_dot(pos);
        Ok(())
    }

    /// `switch_to_window_at_pointer`: the window whose mode line (or text)
    /// the pointer is on becomes current, its cursor and selection as they
    /// were.
    pub(crate) fn switch_to_window_at_pointer(&mut self) -> CommandResult {
        let w = self.pointer()?.window.ok_or_else(CommandError::bell)?;
        if w == self.current {
            return Ok(());
        }
        // A press on a mode line may be to drag it, which doesn't change the
        // window: a click is known when the button's let go.
        if let Some(Drag::ModeLine(i)) = self.drag
            && self.window_order.get(i) == Some(&w)
        {
            self.pressed_mode_line = Some((w, false));
            return Ok(());
        }
        self.seal_groups();
        self.current = w;
        self.open_current_window();
        Ok(())
    }

    /// Where a drag in `window` has reached. On the window's top or bottom
    /// row, or beyond, it scrolls that way at a steady pace, faster the
    /// further beyond, and the position is on the nearest row of the
    /// window. Not from the screen's last row: terminals report a pointer
    /// below the screen there, and may not report letting go down there, so
    /// it wouldn't stop.
    fn drag_pos(&mut self, p: &Pointer, window: WindowId) -> usize {
        let (top, height) = self.rows_of(window);
        let bottom = top + height.saturating_sub(1);
        let edge = height >= 3;
        let last_row = p.row + 1 >= self.height as usize;
        let scroll = if p.row < top || (edge && p.row == top) {
            Some((false, top - p.row.min(top)))
        } else if last_row {
            None
        } else if p.row > bottom || (edge && p.row == bottom) {
            Some((true, p.row - bottom))
        } else {
            None
        };
        if let Some((down, beyond)) = scroll {
            let pace = DRAG_SCROLL_MS[beyond.min(2)];
            if self.drag_scrolled.is_none_or(|t| self.now >= t + pace) {
                self.scroll_window(window, down, 1);
                self.drag_scrolled = Some(self.now);
            }
        }
        let row = p.row.clamp(top, bottom) - top;
        self.pos_at(window, row, p.col)
    }

    /// `select_to_pointer`: the selection extended to the pointer, starting
    /// one at the cursor if there's none: bound to `<Drag>`, after a click
    /// has put the cursor where it was pressed, and to `<S-Click>`. A click
    /// in another window makes it current first.
    pub(crate) fn select_to_pointer(&mut self) -> CommandResult {
        let p = self.pointer()?;
        let Some(w) = p.window else {
            return Err(CommandError::bell());
        };
        let pos = if p.dragging {
            if self.current != w {
                return Ok(());
            }
            self.drag_pos(&p, w)
        } else {
            let Some(pos) = p.pos else {
                return Err(CommandError::bell());
            };
            if self.current != w {
                self.seal_groups();
                self.current = w;
            }
            pos
        };
        self.begin_selecting();
        self.set_dot(pos);
        self.extend_selection();
        Ok(())
    }

    /// `select_word` and `select_line`: the word or line at the pointer. In
    /// the buffer list, `select_word` opens the buffer there.
    pub(crate) fn select_at_pointer(&mut self, line: bool) -> CommandResult {
        let p = self.pointer()?;
        let (Some(w), Some(pos)) = (p.window, p.pos) else {
            return Err(CommandError::bell());
        };
        self.seal_groups();
        self.current = w;
        if !line && self.in_buffer_list() {
            return self.open_listed(pos);
        }
        let (start, end) = if line {
            let t = self.text();
            (t.bol(pos), (t.eol(pos) + 1).min(t.len()))
        } else {
            crate::selection::word_at(self.text(), pos)
        };
        self.select_range(start, end);
        Ok(())
    }

    /// `scroll_up_at_pointer` and `scroll_down_at_pointer`: the window under
    /// the pointer, a few lines; not one that's squashed.
    pub(crate) fn scroll_at_pointer(&mut self, down: bool) -> CommandResult {
        let w = self.pointer()?.window.ok_or_else(CommandError::bell)?;
        if self.windows[w].height == 0 {
            return Ok(());
        }
        self.scroll_window(w, down, WHEEL_LINES);
        Ok(())
    }

    /// `move_mode_line`: a mode line dragged to the pointer's row. The bottom
    /// one stays where it is, but it's not a click either.
    pub(crate) fn move_mode_line_to_pointer(&mut self) -> CommandResult {
        let p = self.pointer()?;
        let i = p.mode_line.ok_or_else(CommandError::bell)?;
        if i + 1 < self.window_order.len() {
            self.move_mode_line(i, p.row);
        } else if let Some((w, dragged)) = self.pressed_mode_line {
            let (top, height) = self.rows_of(w);
            self.pressed_mode_line = Some((w, dragged || p.row != top + height));
        }
        Ok(())
    }

    /// The first screen row of a window's text, and its height.
    pub(crate) fn rows_of(&self, w: WindowId) -> (usize, usize) {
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

    /// Scrolls a window some lines, keeping its cursor in it.
    fn scroll_window(&mut self, w: WindowId, down: bool, lines: usize) {
        let current = self.current;
        self.current = w;
        for _ in 0..lines {
            let _ = if down {
                crate::commands::scroll_one_line_up_command(self)
            } else {
                crate::commands::scroll_one_line_down_command(self)
            };
        }
        self.current = current;
    }

    /// Moves the mode line of window `i` to `row`. The windows that way give
    /// it lines: window `i` itself first, shrinking by its own mode line, to
    /// nothing (the current window to one line); then the others, those after the end of their files, then
    /// any, down to their `w#` sizes, which are how far others push them, or
    /// else to nothing but their mode lines (the current window to one line),
    /// the nearest first each time. They get them back, the nearest first,
    /// when it comes back, in this drag or a later one; the nearest window on
    /// the other side gets the rest, rather than any others have squeezed, as
    /// its edge is what's being dragged. If the mode line is a squashed
    /// window's, and it was others that squashed it, it stays squashed, and
    /// all this is as if the mode line were that of the nearest open window
    /// above, if there is one, but for its `w#` size, which holds. In a drag, the sizes are worked out
    /// from those it began with, so going back undoes it.
    fn move_mode_line(&mut self, i: usize, row: usize) {
        // The screen's size or the windows changed: from here.
        let now = self.window_sizes();
        if !self.drag_sizes.same_screen(&now) {
            self.drag_sizes = now;
        }
        let WindowSizes {
            heights,
            blank,
            squeezed,
        } = self.drag_sizes.clone();
        for (&(w, height), squeezed) in heights.iter().zip(squeezed) {
            let win = &mut self.windows[w];
            (win.height, win.squeezed) = (height, squeezed);
        }
        let at = heights[..=i].iter().map(|h| h.1).sum::<usize>() + i;
        if row == at {
            return;
        }
        if let Some((_, dragged)) = &mut self.pressed_mode_line {
            *dragged = true;
        }
        // The window whose mode line it is; but a squashed one that others
        // squashed just goes along with that of the nearest open one above.
        let last = self.windows[heights[i].0].squeezed.last();
        let by_others = heights[i].1 == 0 && last.is_none_or(|s| s.by != Some(heights[i].0));
        let open = (0..i).rev().find(|&j| by_others && heights[j].1 > 0);
        let owner = open.unwrap_or(i);
        let (bar, height) = heights[owner];
        let squashed = height == 0;
        // Each side of the mode line, the nearest window first.
        let below: Vec<usize> = (i + 1..heights.len()).collect();
        let above: Vec<usize> = (0..=owner).rev().collect();
        let grows = row > at;
        let (gives, gets) = if grows {
            (below, above)
        } else {
            (above, below)
        };
        // Whether it's been made smaller in pushing those above it, and that
        // hasn't all been undone.
        let pushed = self.squeezed_itself(bar).is_some();
        if !squashed {
            let squeezed = &mut self.windows[bar].squeezed;
            squeezed.retain(|s| s.by == Some(bar));
        }
        let mut wanted = row.abs_diff(at);
        let mut lines = 0;
        // Itself, then what hides nothing, then the rest.
        let itself = gives
            .iter()
            .filter(|&&j| j == owner)
            .map(|&j| (j, usize::MAX));
        let blanks = gives.iter().map(|&j| (j, blank[j]));
        let rest = gives.iter().map(|&j| (j, usize::MAX));
        for (j, most) in itself.chain(blanks).chain(rest) {
            let w = heights[j].0;
            let (height, min) = (self.windows[w].height, self.windows[w].min_height);
            let least = match w {
                // Its own mode line can make it less than its `w#` size.
                _ if w == bar && owner == i => usize::from(w == self.current),
                w if w == self.current => min.max(1),
                _ if most < usize::MAX => min.max(1),
                _ => min,
            };
            let taken = height.saturating_sub(least).min(most).min(wanted);
            match w == bar {
                true => self.windows[w].height -= taken,
                false => self.take_lines(w, taken, Some(bar)),
            }
            wanted -= taken;
            lines += taken;
        }
        let itself = height - self.windows[bar].height;
        if itself > 0 && (pushed || itself < lines || itself == height) {
            // By the user, so it's only to be as high when it's opened, or
            // the mode line's dragged back.
            self.windows[bar].height = height;
            self.take_lines(bar, itself, Some(bar));
        }
        let gets: Vec<WindowId> = gets.iter().map(|&j| heights[j].0).collect();
        // Down, its own window grows; but if the mode line was dragged up as
        // far as the window goes, and pushed those above, that's undone first:
        // its own window, the nearest, then those.
        let left = if grows && height > 1 && !pushed {
            lines
        } else {
            let left = match grows {
                true => lines - self.give_back_to_itself(bar, lines),
                false => lines,
            };
            self.free_lines(left, Some(bar), &gets)
        };
        if left > 0 {
            self.give_lines(gets[0], left);
        }
        let took = |s: &crate::sizes::Squeeze| s.by == Some(bar) && s.lines > 0;
        let mut above = heights[..owner].iter().map(|h| &self.windows[h.0].squeezed);
        let owes = self.squeezed_itself(bar).is_some() && above.any(|s| s.iter().any(took));
        if self.windows[bar].height > 0 && !owes {
            self.sized(bar);
        }
    }

    /// The current window always has a line: opens it if it's squashed,
    /// however it became current (`check_focus` sees to it after every key).
    pub(crate) fn open_current_window(&mut self) {
        self.open_window(self.current, usize::MAX);
    }

    /// The button let go after a press on a mode line: if it wasn't dragged,
    /// its window becomes current, opened if it's squashed.
    fn finish_mode_line_click(&mut self) {
        if let Some((w, false)) = self.pressed_mode_line.take()
            && self.window_order.contains(&w)
        {
            self.seal_groups();
            self.current = w;
            self.open_current_window();
        }
    }

    /// Each window's height, from the top, and what's been taken from it.
    fn window_sizes(&self) -> WindowSizes {
        let order = || self.window_order.iter().copied();
        WindowSizes {
            heights: order().map(|w| (w, self.windows[w].height)).collect(),
            blank: order().map(|w| self.blank_rows(w)).collect(),
            squeezed: order().map(|w| self.windows[w].squeezed.clone()).collect(),
        }
    }
}
