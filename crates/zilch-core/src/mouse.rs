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

use crate::bindings::{Lookup, Mode};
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
    /// New: a sideways wheel or swipe, where the terminal sends one.
    ScrollLeft,
    ScrollRight,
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
    /// On the mode line, one of its window's buttons, which are for its
    /// current pane, not the one they're over.
    pub button: bool,
    /// On the mode line, one of a pane's own: its `R`, `*`, name, `│` or
    /// `×` (the rightmost pane's at the end); `window` is the pane.
    pub own: bool,
    pub row: usize,
    pub col: usize,
    /// Whether it's a drag, which may be beyond the window.
    pub dragging: bool,
}

/// A press on a scroll marker (`Editor::pressed_marker`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct MarkerPress {
    pub moved: bool,
    /// New: it took the marker to where it was pressed, off the marker.
    pub jumped: bool,
    pub last_press: Option<(u64, u16, u16)>,
    pub clicks: u8,
}

/// What a drag is moving.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Drag {
    /// Text in a window.
    Text { window: WindowId },
    /// The mode line of the window at this place in the window order.
    ModeLine(usize),
    /// New: the divider after a pane.
    Divider(WindowId),
    /// New: a pane's scroll marker, taken hold of `grab` rows down it.
    ScrollMarker { pane: WindowId, grab: usize },
    /// New: a pane's sideways marker, on the mode line at `line` in the
    /// window order, taken hold of `grab` columns along it; `sideways` once
    /// the pointer's first move says whether it scrolls the lines, or moves
    /// the mode line.
    SideMarker {
        pane: WindowId,
        grab: usize,
        line: usize,
        sideways: Option<bool>,
    },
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
    Divider(WindowId),
}

/// Columns scrolled sideways by one turn of the wheel.
const WHEEL_COLUMNS: usize = 8;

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

/// A scroll this soon after the last is the same swipe, and scrolls the
/// same window: a touch screen says each is where the finger is now.
const SWIPE_MS: u64 = 300;

impl Editor {
    /// New (the user's, 2026-12-26): in an answer on the message line, a
    /// press puts the cursor there and a drag selects, as in the text; in
    /// the find box's fields too, once a press there began it. Whether it
    /// was that.
    fn answer_mouse(&mut self, m: Mouse) -> bool {
        if let Some(anchor) = self.answer_drag {
            if !matches!(
                m.kind,
                MouseKind::Drag | MouseKind::Release | MouseKind::Move
            ) {
                self.answer_drag = None;
            } else if self.prompt.is_none() {
                self.answer_drag = None;
                return false;
            } else {
                if m.kind != MouseKind::Move {
                    match self.find_window() {
                        Some(w) => self.find_drag(
                            w,
                            anchor,
                            (m.col as usize).saturating_sub(self.pane_left(w)),
                        ),
                        None => {
                            let width = self.width as usize;
                            if let Some(p) = &mut self.prompt {
                                let i = crate::editor::answer_place(p, width, m.col as usize);
                                p.cursor = i;
                                p.mark = (i != anchor).then_some(anchor);
                            }
                        }
                    }
                }
                if m.kind != MouseKind::Drag {
                    self.answer_drag = None;
                }
                return true;
            }
        }
        let on_question = (m.row as usize) + 1 == self.height as usize;
        if !on_question || m.kind != MouseKind::Press || m.button != Button::Left || self.is_busy()
        {
            return false;
        }
        let width = self.width as usize;
        let Some(p) = self.prompt.as_mut().filter(|p| !p.purpose.is_find()) else {
            return false;
        };
        let i = crate::editor::answer_place(p, width, m.col as usize);
        p.cursor = i;
        p.fresh = false;
        p.mark = None;
        self.answer_drag = Some(i);
        true
    }

    pub fn handle_mouse(&mut self, mut m: Mouse) {
        // The rest of a press that closed the find box: where the text was.
        // A new press, if its release was lost, isn't.
        if m.kind == MouseKind::Press {
            self.mouse_shift = None;
            self.end_sizing_run();
            self.end_code();
        }
        if let Some((from, by)) = self.mouse_shift {
            if m.row >= from {
                m.row -= by;
            }
            if m.kind == MouseKind::Release {
                self.mouse_shift = None;
            }
        }
        if self.answer_mouse(m) {
            self.track_prompt();
            return;
        }
        if self.menu.is_some() && !self.menu_for_another(m) {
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
        // The find box: a click on it turns a toggle on or off; anywhere
        // else closes it, and does what it does.
        if let Some(w) = self.find_window()
            && m.kind == MouseKind::Press
            && m.button == Button::Left
            && !self.is_busy()
        {
            let (top, left) = (self.rows_of(w).0, self.pane_left(w));
            let (row, col) = (m.row as usize, m.col as usize);
            if row >= top && col >= left && self.find_click(w, row - top, col - left) {
                self.track_prompt();
                return;
            }
            // Where the box took rows above the text, the text moves up as
            // it closes: the click is on the line it was over.
            let pushed = self.segments(w).iter().take_while(|s| s.is_none()).count();
            let height = self.windows[w].height;
            self.close_find(false);
            if pushed > 0 && row >= top + pushed && row < top + height {
                m.row -= pushed as u16;
                self.mouse_shift = Some(((top + pushed) as u16, pushed as u16));
            }
        }
        // New (the user's, 2026-12-26): a press in the text, or anywhere
        // but the question's row, cancels a question, as Esc does, and
        // then does what it does.
        if self.prompt.is_some()
            && m.kind == MouseKind::Press
            && (m.row as usize) + 1 < self.height as usize
            && !self.is_busy()
        {
            // A macro being remembered leaves the question out, as the
            // click isn't in it.
            let asked = self.prompt.as_ref().and_then(|p| p.recorded);
            if let (Some(rec), Some((start, _))) = (&mut self.recording, asked) {
                rec.truncate(start);
            }
            let _ = self.finish_prompt(false);
        }
        // Not at prompts, but the wheel (the user's, 2026-12-27), in the
        // calculator, or while macros run.
        let wheel = matches!(
            m.kind,
            MouseKind::ScrollUp
                | MouseKind::ScrollDown
                | MouseKind::ScrollLeft
                | MouseKind::ScrollRight
        );
        if (self.prompt.is_some() && !wheel) || self.mode == Mode::Calc || self.is_busy() {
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
                self.pressed_divider = None;
                self.pressed_marker = None;
                self.drag_repeat = None;
                self.drag_scrolled = None;
            }
            MouseKind::Drag if matches!(self.drag, Some(Drag::Text { .. })) => {
                self.drag_repeat = Some(self.now + DRAG_REPEAT_MS);
            }
            _ => {}
        }
        // A press off the scroll marker in its column, taking it there.
        let mut jump = false;
        let event = match kind {
            MouseKind::Press => {
                self.cancel_prefix();
                let before = (self.last_press, self.clicks);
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
                        (Some(pane), _, _) if area == Area::Divider => {
                            self.pressed_divider = Some((pane, false, row));
                            Some(Drag::Divider(pane))
                        }
                        (Some(pane), _, _) if area == Area::ScrollMarker => {
                            let on = self.on_scroll_marker(pane, row, col);
                            jump = on.is_none();
                            let grab = on.unwrap_or_else(|| self.marker_middle(pane));
                            self.pressed_marker = Some(MarkerPress {
                                moved: false,
                                jumped: jump,
                                last_press: before.0,
                                clicks: before.1,
                            });
                            Some(Drag::ScrollMarker { pane, grab })
                        }
                        (Some(window), Some(_), _) => Some(Drag::Text { window }),
                        (_, _, Some(i)) => match self.side_marker_taken(i, col) {
                            Some((pane, grab)) => Some(Drag::SideMarker {
                                pane,
                                grab,
                                line: i,
                                sideways: None,
                            }),
                            None => Some(Drag::ModeLine(i)),
                        },
                        _ => None,
                    };
                    self.drag_start = match self.drag {
                        Some(Drag::ModeLine(_) | Drag::SideMarker { .. }) => Some(DragStart {
                            sizes: self.sizes_to_put_back(),
                            widths: Vec::new(),
                            current: self.current,
                        }),
                        Some(Drag::Divider(pane)) => Some(DragStart {
                            sizes: Vec::new(),
                            widths: (self.panes_of(pane).into_iter())
                                .map(|p| (p, self.windows[p].width))
                                .collect(),
                            current: self.current,
                        }),
                        _ => None,
                    };
                }
                // A button is clicked as often as it's pressed, and doesn't
                // begin a double-click on what it leaves under the pointer.
                if area.is_button() {
                    self.clicks = 1;
                    self.last_press = None;
                }
                let gesture = match (m.button, self.clicks) {
                    // Off the marker, in its column: it goes there, and is
                    // dragged from there.
                    _ if jump => Gesture::Drag,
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
                        let col = col.saturating_sub(self.pane_left(window));
                        pointer.pos = Some(self.pos_at(window, row - top, col));
                    }
                    Some((Area::Text, Gesture::Drag))
                }
                Some(Drag::ModeLine(i)) => {
                    pointer.mode_line = Some(i);
                    pointer.window = self.window_order.get(i).copied();
                    Some((Area::ModeLine, Gesture::Drag))
                }
                // Along its mode line, the lines scroll; up or down from
                // it, the mode line moves, as from anywhere else on it.
                Some(Drag::SideMarker {
                    pane,
                    grab,
                    line,
                    sideways,
                }) if self.windows.contains_key(pane) => {
                    let along = self.window_order.get(line).is_some_and(|&w| {
                        let (top, height) = self.rows_of(w);
                        row == top + height
                    });
                    match sideways.unwrap_or(along) {
                        true => {
                            self.drag = Some(Drag::SideMarker {
                                pane,
                                grab,
                                line,
                                sideways: Some(true),
                            });
                            // Not a click on the mode line.
                            if let Some((_, dragged)) = &mut self.pressed_mode_line {
                                *dragged = true;
                            }
                            pointer.window = Some(pane);
                            Some((Area::SideMarker, Gesture::Drag))
                        }
                        false => {
                            self.drag = Some(Drag::ModeLine(line));
                            pointer.mode_line = Some(line);
                            pointer.window = self.window_order.get(line).copied();
                            Some((Area::ModeLine, Gesture::Drag))
                        }
                    }
                }
                // New: first up or down, the scroll marker of the pane to its
                // left, as part of its column; first sideways, the divider
                // (the user's, 2026-12-31).
                Some(Drag::Divider(pane))
                    if self.windows.contains_key(pane)
                        && let Some((_, false, from)) = self.pressed_divider
                        && from != row
                        && col == self.pane_left(pane) + self.windows[pane].width
                        && self.marker_draggable(pane) =>
                {
                    let edge = col - 1;
                    let grab = (self.on_scroll_marker(pane, from, edge))
                        .unwrap_or_else(|| self.marker_middle(pane));
                    self.drag = Some(Drag::ScrollMarker { pane, grab });
                    self.drag_start = None;
                    self.pressed_divider = None;
                    self.pressed_marker = Some(MarkerPress {
                        moved: true,
                        jumped: false,
                        last_press: None,
                        clicks: 0,
                    });
                    pointer.window = Some(pane);
                    Some((Area::ScrollMarker, Gesture::Drag))
                }
                Some(Drag::Divider(pane)) if self.windows.contains_key(pane) => {
                    pointer.window = Some(pane);
                    if let Some((_, moved, _)) = &mut self.pressed_divider {
                        *moved = true;
                    }
                    Some((Area::Divider, Gesture::Drag))
                }
                Some(Drag::ScrollMarker { pane, .. }) if self.windows.contains_key(pane) => {
                    pointer.window = Some(pane);
                    if let Some(press) = &mut self.pressed_marker {
                        press.moved = true;
                    }
                    Some((Area::ScrollMarker, Gesture::Drag))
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
                Some(Drag::Divider(pane)) => {
                    pointer.window = Some(pane);
                    Some((Area::Divider, Gesture::Release))
                }
                Some(Drag::ScrollMarker { pane, .. }) => {
                    pointer.window = Some(pane);
                    Some((Area::ScrollMarker, Gesture::Release))
                }
                Some(Drag::SideMarker {
                    pane,
                    sideways: Some(true),
                    ..
                }) => {
                    pointer.window = Some(pane);
                    Some((Area::SideMarker, Gesture::Release))
                }
                // Let go without moving: a click on the mode line.
                Some(Drag::SideMarker { line, .. }) => {
                    pointer.mode_line = Some(line);
                    pointer.window = self.window_order.get(line).copied();
                    Some((Area::ModeLine, Gesture::Release))
                }
                None => None,
            },
            MouseKind::Move => None,
            MouseKind::ScrollUp
            | MouseKind::ScrollDown
            | MouseKind::ScrollLeft
            | MouseKind::ScrollRight => {
                // New: a phone's terminal, scrolled by touch, says each scroll
                // is at the top left, wherever it was; one there scrolls the
                // current window (or pane), as a mouse is hardly ever there.
                let swipe = self.last_wheel.filter(|&(t, w, _)| {
                    self.now.saturating_sub(t) <= SWIPE_MS && self.windows.get(w).is_some()
                });
                let area = if let Some((_, w, area)) = swipe {
                    // New: a swipe that goes on over another window still
                    // scrolls the one it began in.
                    pointer.window = Some(w);
                    area
                } else if m.row == 0 && m.col == 0 {
                    pointer.window = Some(self.current);
                    Area::Text
                } else {
                    self.hit(&mut pointer)
                };
                // The window (or pane) under the pointer, or whose mode line
                // it's on.
                if pointer.window.is_none() {
                    pointer.window = self.window_at(m.row);
                }
                self.last_wheel = pointer.window.map(|w| (self.now, w, area));
                let gesture = match m.kind {
                    MouseKind::ScrollUp => Gesture::WheelUp,
                    MouseKind::ScrollDown => Gesture::WheelDown,
                    MouseKind::ScrollLeft => Gesture::WheelLeft,
                    _ => Gesture::WheelRight,
                };
                Some((area, gesture))
            }
        };
        let key = |area, g| Key::with(m.mods, Base::Named(Named::Mouse(area, g)));
        // The `R`, the `*`, the name and `│` do what their pane's map says, for
        // it.
        if let Some((
            Area::Readonly
            | Area::Modified
            | Area::Name
            | Area::SplitPane
            | Area::LeftDollar
            | Area::RightDollar,
            Gesture::Click,
        )) = event
            && let Some(w) = pointer.window
            && w != self.current
        {
            self.seal_groups();
            self.current = w;
            self.check_focus();
        }
        if let Some((Area::Name, Gesture::Click)) = event {
            self.open_current_window();
        }
        if let Some((area, gesture)) = event
            && let Some(key) = key(area, gesture)
        {
            pointer.dragging = gesture == Gesture::Drag;
            self.pointer = Some(pointer);
            self.fire_key(key);
            self.pointer = None;
        }
        // A press in the marker's column that took it there makes its pane
        // current, as a click on the divider does (the user's, 2026-12-31).
        if jump
            && let Some(w) = pointer.window
            && w != self.current
            && self.windows.contains_key(w)
        {
            self.seal_groups();
            self.current = w;
            self.open_current_window();
        }
        if m.kind == MouseKind::Release {
            self.drag_start = None;
            self.drag = None;
            self.drag_cell = None;
            self.drag_repeat = None;
            self.finish_mode_line_click();
            self.finish_divider_click();
            // A scroll marker let go where it was pressed is a click on
            // what's under it: the text, or a `$`.
            if let Some(press) = self.pressed_marker.take()
                && !press.moved
                && !press.jumped
            {
                self.last_press = press.last_press;
                self.clicks = press.clicks;
                self.past_marker = true;
                for kind in [MouseKind::Press, MouseKind::Release] {
                    self.handle_mouse(Mouse { kind, ..m });
                }
                self.past_marker = false;
                return;
            }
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

    /// What at a place on the screen has a menu when it's clicked, a button or
    /// a name, and the window or pane it's for.
    pub(crate) fn menu_at(&self, row: u16, col: u16) -> Option<(Area, WindowId)> {
        let mut p = Pointer {
            row: row as usize,
            col: col as usize,
            ..Pointer::default()
        };
        let area = self.hit(&mut p);
        let w = match p.window.filter(|_| area.is_button())? {
            w if p.button => self.current_pane_of(w),
            w => w,
        };
        let click = Key::Named(Named::Mouse(area, Gesture::Click));
        let map = self.map_of(self.windows[w].buffer);
        let has = area == Area::Menu || self.bindings.lookup(map, &[click]) == Lookup::Prefix;
        has.then_some((area, w))
    }

    /// Fills in where a press or the wheel is, and says which area it's in.
    pub(crate) fn hit(&self, p: &mut Pointer) -> Area {
        match self.locate(p.row as u16, p.col as u16) {
            Some(Hit::Text(w, pos)) => {
                p.window = Some(w);
                p.pos = Some(pos);
                // On the marker, or (new, the user's, 2026-12-31) a blank
                // cell of its column, which takes it there.
                let on = self.on_scroll_marker(w, p.row, p.col).is_some();
                if !self.past_marker
                    && (on || self.in_marker_column(w, p.row, p.col))
                    && self.marker_draggable(w)
                {
                    return Area::ScrollMarker;
                }
                self.dollar_at(w, p.row as u16, p.col as u16)
                    .unwrap_or(Area::Text)
            }
            Some(Hit::Divider(pane)) => {
                p.window = Some(pane);
                Area::Divider
            }
            Some(Hit::ModeLine(i)) => {
                p.mode_line = Some(i);
                p.window = self.window_order.get(i).copied();
                let Some(w) = p.window else {
                    return Area::ModeLine;
                };
                let mut end = 0;
                let parts = self.mode_line_layout(w, self.width as usize);
                let part = parts.iter().find(|(text, _, _)| {
                    end += text.width();
                    p.col < end
                });
                let Some(&(_, Some(area), pane)) = part else {
                    return Area::ModeLine;
                };
                match area {
                    // A press on it is on the mode line (`side_marker_taken`).
                    Area::SideMarker => return Area::ModeLine,
                    Area::Name if !self.names_are_buttons(pane) => return Area::ModeLine,
                    // New: these are a pane's own.
                    Area::Readonly
                    | Area::Modified
                    | Area::Name
                    | Area::SplitPane
                    | Area::Close => {
                        p.window = Some(pane);
                        p.own = true;
                    }
                    _ => p.button = true,
                }
                area
            }
            None => Area::MessageLine,
        }
    }

    /// Whether window or pane `w`'s map binds dragging its scroll marker.
    fn marker_draggable(&self, w: WindowId) -> bool {
        let drag = Key::Named(Named::Mouse(Area::ScrollMarker, Gesture::Drag));
        let map = self.map_of(self.windows[w].buffer);
        self.bindings.lookup(map, &[drag]) != Lookup::Unbound
    }

    /// Where to hold the marker of `w` that's taken to where it's clicked:
    /// by its middle.
    fn marker_middle(&self, w: WindowId) -> usize {
        self.scroll_marker(w).map_or(0, |(_, rows)| rows / 2)
    }

    /// New: whether screen cell `row`, `col` is in `w`'s last column, off
    /// its scroll marker, with nothing of the text in it: one with a
    /// character in it is the text's (the user's, 2026-12-31).
    fn in_marker_column(&self, w: WindowId, row: usize, col: usize) -> bool {
        let right = self.pane_left(w) + self.windows[w].width;
        if col + 1 != right || self.scroll_marker(w).is_none() {
            return false;
        }
        let frame = self.render();
        let Some(spans) = frame.rows.get(row).map(|r| &r.spans) else {
            return false;
        };
        !spans.iter().any(|s| {
            let n = s.text.chars().count();
            (s.col as usize..s.col as usize + n).contains(&col)
                && s.text
                    .chars()
                    .nth(col - s.col as usize)
                    .is_some_and(|c| c != ' ')
        })
    }

    /// The pane whose sideways marker is at column `col` of the mode line at
    /// `line` in the window order, and how far along it, if its map binds a
    /// drag of it.
    fn side_marker_taken(&self, line: usize, col: usize) -> Option<(WindowId, usize)> {
        let (pane, grab) = self.on_side_marker(line, col)?;
        let drag = Key::Named(Named::Mouse(Area::SideMarker, Gesture::Drag));
        let map = self.map_of(self.windows[pane].buffer);
        (self.bindings.lookup(map, &[drag]) != Lookup::Unbound).then_some((pane, grab))
    }

    /// New: the `$` at `row` and `col`, at a line's left or right edge in
    /// window `w`, if a click on it is bound there.
    fn dollar_at(&self, w: WindowId, row: u16, col: u16) -> Option<Area> {
        let frame = self.render();
        let spans = &frame.rows.get(row as usize)?.spans;
        // Under the scroll marker too.
        let on = spans.iter().any(|s| {
            matches!(
                s.style,
                crate::screen::Style::Truncated | crate::screen::Style::ScrollMarker(_)
            ) && s.col == col
                && s.text == "$"
        });
        if !on {
            return None;
        }
        let middle = self.pane_left(w) + self.windows[w].width / 2;
        let area = match (col as usize) < middle {
            true => Area::LeftDollar,
            false => Area::RightDollar,
        };
        let click = Key::Named(Named::Mouse(area, Gesture::Click));
        let map = self.map_of(self.windows[w].buffer);
        (self.bindings.lookup(map, &[click]) != Lookup::Unbound).then_some(area)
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
        // New: on a mode line, the pane whose `×` it is, if there are
        // several; else the window's current pane.
        let p = self.pointer()?;
        let pane = match p.mode_line.is_some() && !p.own {
            true => self.current_pane_of(w),
            false => w,
        };
        if self.panes_of(pane).len() > 1 {
            self.close_pane(pane);
            return Ok(());
        }
        self.delete_window(self.row_of(pane))
    }

    /// The pane of window `w` that's current, or was last.
    pub(crate) fn current_pane_of(&self, w: WindowId) -> WindowId {
        let lead = self.row_of(w);
        if self.row_of(self.current) == lead {
            return self.current;
        }
        let last = self.windows[lead].last_pane;
        last.filter(|p| self.panes_of(lead).contains(p))
            .unwrap_or(lead)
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
        let p = self.pointer()?;
        let w = p.window.ok_or_else(CommandError::bell)?;
        // On a mode line, the pane above where it is (new).
        let w = match p.mode_line {
            Some(_) if p.button => self.current_pane_of(w),
            Some(_) if p.own => w,
            Some(_) => self.pane_at(self.row_of(w), p.col).0,
            None => w,
        };
        if w == self.current {
            // Its mode line again, after a click opened it: it's put away
            // again if the button's let go without a drag.
            if let Some(Drag::ModeLine(i)) = self.drag
                && self.window_order.get(i) == Some(&self.row_of(w))
                && self
                    .peeked
                    .as_ref()
                    .is_some_and(|p| p.window == self.row_of(w))
            {
                self.pressed_mode_line = Some((w, false));
            }
            return Ok(());
        }
        // A press on a mode line may be to drag it, which doesn't change the
        // window: a click is known when the button's let go.
        if let Some(Drag::ModeLine(i) | Drag::SideMarker { line: i, .. }) = self.drag
            && self.window_order.get(i) == Some(&self.row_of(w))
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
        let col = p.col.saturating_sub(self.pane_left(window));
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
        self.pos_at(window, row, col)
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
        if self.windows[w].height == 0 || self.windows[w].width == 0 {
            return Ok(());
        }
        // In the find box's window, the text only: the cursor stays on the
        // match, out of sight perhaps, until a key brings it back (the
        // user's, 2026-12-27).
        if self.find_window() == Some(w) {
            self.note_find_scroll(w);
            let current = self.current;
            self.current = w;
            for _ in 0..WHEEL_LINES {
                match down {
                    true => crate::commands::scroll_one_line_up(self),
                    false => crate::commands::scroll_one_line_down(self),
                }
            }
            self.current = current;
            return Ok(());
        }
        self.scroll_window(w, down, WHEEL_LINES);
        Ok(())
    }

    /// `scroll_left_at_pointer` and `scroll_right_at_pointer` (new): the
    /// window under the pointer a few columns sideways, the cursor staying.
    pub(crate) fn scroll_sideways_at_pointer(&mut self, right: bool) -> CommandResult {
        let w = self.pointer()?.window.ok_or_else(CommandError::bell)?;
        // In the find box's window, as up and down: the text only.
        if self.find_window() == Some(w) {
            self.note_find_scroll(w);
            self.scroll_sideways_only(w, right, WHEEL_COLUMNS);
            return Ok(());
        }
        self.scroll_sideways(w, right, WHEEL_COLUMNS);
        Ok(())
    }

    /// `move_mode_line`: a mode line dragged to the pointer's row. The bottom
    /// one stays where it is, but it's not a click either.
    pub(crate) fn move_mode_line_to_pointer(&mut self) -> CommandResult {
        let p = self.pointer()?;
        let i = p.mode_line.ok_or_else(CommandError::bell)?;
        if i + 1 < self.window_order.len() {
            self.put_back_drag_start();
            self.move_mode_line(i, p.row);
        } else if let Some((w, dragged)) = self.pressed_mode_line {
            let (top, height) = self.rows_of(w);
            self.pressed_mode_line = Some((w, dragged || p.row != top + height));
        }
        Ok(())
    }

    /// `move_divider`: a divider dragged to the pointer's column.
    pub(crate) fn move_divider_to_pointer(&mut self) -> CommandResult {
        let p = self.pointer()?;
        let pane = p.window.ok_or_else(CommandError::bell)?;
        if p.dragging {
            self.put_back_drag_start();
            self.move_divider(pane, p.col);
        }
        Ok(())
    }

    /// The first screen row of a window's text, and its height.
    pub(crate) fn rows_of(&self, w: WindowId) -> (usize, usize) {
        let w = self.row_of(w);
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
                let (pane, divider) = self.pane_at(w, col as usize);
                if divider {
                    return Some(Hit::Divider(pane));
                }
                let col = (col as usize).saturating_sub(self.pane_left(pane));
                return Some(Hit::Text(pane, self.pos_at(pane, row - top, col)));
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
        let col = col.saturating_sub(self.window_gutter(w)) + seg.skip;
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

    /// Moves the mode line of window `i` to `row`, as far as the windows that
    /// way can give lines (`Editor::move_bar`).
    fn move_mode_line(&mut self, i: usize, row: usize) {
        let at = self.window_order[..=i]
            .iter()
            .map(|&w| self.windows[w].height + 1)
            .sum::<usize>()
            - 1;
        if row == at {
            return;
        }
        if let Some((_, dragged)) = &mut self.pressed_mode_line {
            *dragged = true;
        }
        let m = crate::sizes::Move {
            down: row > at,
            lines: row.abs_diff(at),
            ..Default::default()
        };
        self.move_bar(i, m);
    }

    /// A window gone into with fewer than two lines opens as high as it was
    /// when last open, and a pane with fewer than two columns as wide, as one
    /// line is often a window on its way to being squashed (the user's,
    /// 2026-12-28); and the current window always has a line, opened if it's
    /// squashed however that happened (`check_focus` sees to both after every
    /// key). Not at one line in a window already current, which the user may
    /// have made so.
    pub(crate) fn open_current_window(&mut self) {
        let entered = self.entered.replace(self.current) != Some(self.current);
        self.open_window(self.current, usize::MAX, if entered { 2 } else { 1 });
    }

    /// The current window is what it is, not gone into: after a page or a
    /// session is put on the screen, or help or the buffer list is left.
    pub(crate) fn back_in_current_window(&mut self) {
        self.entered = Some(self.current);
    }

    /// The button let go after a press on a mode line: if it wasn't dragged,
    /// its window becomes current, opened if it's squashed (and if it's
    /// current, having been opened so, it's squashed again).
    fn finish_mode_line_click(&mut self) {
        if let Some((w, false)) = self.pressed_mode_line.take()
            && self.windows.contains_key(w)
            && self.window_order.contains(&self.row_of(w))
        {
            if w == self.current {
                self.put_back_peeked();
                return;
            }
            let row = self.row_of(w);
            let before = (self.windows[row].height <= 1).then(|| self.sizes_to_put_back());
            let (back_to, heights) = (self.current, self.heights());
            self.seal_groups();
            self.current = w;
            self.open_current_window();
            let opened = self.heights() != heights;
            self.peeked = before.filter(|_| opened).map(|before| Peek {
                window: row,
                back_to,
                before,
                after: self.heights(),
            });
        }
    }

    /// What opening a squashed window changes: the windows' heights and
    /// what's been taken from them, and the others' tops, which shrinking
    /// may have scrolled.
    fn sizes_to_put_back(&self) -> Vec<Sized> {
        let sized = |&w: &WindowId| {
            let win = &self.windows[w];
            let buffer = &self.buffers[win.buffer];
            Sized {
                window: w,
                height: win.height,
                squeezed: win.squeezed.clone(),
                top: buffer.pos(win.top),
                shrunk_from: win.shrunk_from.iter().map(|&t| buffer.pos(t)).collect(),
                placed: win.placed,
            }
        };
        self.window_order.iter().map(sized).collect()
    }

    /// Whether a mode line or divider is being dragged.
    pub(crate) fn dragging_a_bar(&self) -> bool {
        matches!(self.drag, Some(Drag::ModeLine(_) | Drag::Divider(_)))
    }

    /// Each step of dragging a mode line or divider starts from the sizes
    /// at the press, so dragging it back undoes it until it's let go (new).
    fn put_back_drag_start(&mut self) {
        let Some(start) = self.drag_start.take() else {
            return;
        };
        let there = |e: &Editor, w: WindowId| e.windows.contains_key(w);
        let windows = start.sizes.iter().map(|s| s.window);
        if windows
            .chain(start.widths.iter().map(|w| w.0))
            .all(|w| there(self, w))
        {
            self.put_sizes(&start.sizes, None);
            for &(p, width) in &start.widths {
                self.windows[p].width = width;
            }
            self.sync_panes();
            if self.current != start.current && there(self, start.current) {
                self.seal_groups();
                self.current = start.current;
            }
        }
        self.drag_start = Some(start);
    }

    /// A second click on the mode line of a window a click opened: it's
    /// squashed again, and the window that was current before is again,
    /// if the sizes are as opening it left them (new; the user's,
    /// 2026-12-28).
    fn put_back_peeked(&mut self) {
        let Some(p) = self.peeked.take() else {
            return;
        };
        if self.heights() != p.after || !self.windows.contains_key(p.back_to) {
            return;
        }
        self.put_sizes(&p.before, Some(p.window));
        self.sync_panes();
        self.seal_groups();
        self.current = p.back_to;
    }

    /// Puts back the windows' heights, and but for `except`'s their tops and
    /// the heights they were drawn at, which say how they scroll next.
    fn put_sizes(&mut self, sizes: &[Sized], except: Option<WindowId>) {
        for s in sizes {
            let win = &mut self.windows[s.window];
            win.height = s.height;
            win.squeezed.clone_from(&s.squeezed);
            if Some(s.window) != except {
                let (b, top) = (win.buffer, win.top);
                win.placed = s.placed;
                let at = s.top.min(self.buffers[b].text.len());
                self.buffers[b].set_pos(top, at);
                self.set_shrunk_from(s.window, &s.shrunk_from);
            }
        }
    }

    /// The button let go after a press on a divider: if it wasn't dragged,
    /// a pane squashed to nothing beside it opens, the one it's after first,
    /// and the window's last pane used is current.
    fn finish_divider_click(&mut self) {
        let Some((pane, false, row)) = self.pressed_divider.take() else {
            return;
        };
        if !self.windows.contains_key(pane) {
            return;
        }
        let panes = self.panes_of(pane);
        let i = panes.iter().position(|&p| p == pane).unwrap_or(0);
        let next = panes.get(i + 1).copied();
        let squashed = std::iter::once(pane)
            .chain(next)
            .find(|&p| self.windows[p].width == 0);
        if let Some(p) = squashed {
            self.open_pane(p, 1);
        } else if self.marker_draggable(pane) && self.scroll_marker(pane).is_some() {
            // New: the pane to its left to that place, as a click in its
            // marker's column does (the user's, 2026-12-31).
            let grab = self.marker_middle(pane);
            self.drag = Some(Drag::ScrollMarker { pane, grab });
            self.pointer = Some(Pointer {
                row,
                col: self.pane_left(pane) + self.windows[pane].width - 1,
                window: Some(pane),
                dragging: true,
                ..Pointer::default()
            });
            let drag = Key::Named(Named::Mouse(Area::ScrollMarker, Gesture::Drag));
            self.fire_key(drag);
            (self.pointer, self.drag) = (None, None);
            // And it's current (the user's, 2026-12-31).
            if pane != self.current {
                self.seal_groups();
                self.current = pane;
                self.open_current_window();
            }
            return;
        }
        // Its window's last pane used is current, as clicking its mode line
        // makes the one above current.
        let last = self.current_pane_of(pane);
        if last != self.current {
            self.seal_groups();
            self.current = last;
            self.open_current_window();
        }
    }
}

/// A squashed window opened by a click on its mode line (`Editor::peeked`).
pub(crate) struct Peek {
    /// The window (its leftmost pane).
    window: WindowId,
    /// The one current before.
    back_to: WindowId,
    /// The sizes before it opened, to put back.
    before: Vec<Sized>,
    /// The heights it left, for knowing nothing's changed them since.
    after: Vec<(WindowId, usize)>,
}

/// The sizes when a mode line or divider was pressed (`Editor::drag_start`):
/// every window's, or the panes' widths, and the current window.
pub(crate) struct DragStart {
    sizes: Vec<Sized>,
    widths: Vec<(WindowId, usize)>,
    current: WindowId,
}

/// A window's size, to put back (`Peek`, `DragStart`).
struct Sized {
    window: WindowId,
    height: usize,
    squeezed: Vec<Squeeze>,
    top: usize,
    shrunk_from: Vec<usize>,
    placed: usize,
}
