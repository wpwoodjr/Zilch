//! Windows and buffers (the original's `WINDOW.RAT` and `BUFFER.RAT`).
//!
//! The screen above the message line is divided between windows, top to
//! bottom; each has its text rows and a mode line. Buffers live until Zilch
//! exits, whether or not a window shows them.

use crate::buffer::{Buffer, BufferId, LoadState};
use crate::commands::{CommandError, CommandResult};
use crate::editor::{Editor, Listing, Pending};
use crate::prompt::{Purpose, Where};
use crate::requests::Request;
use crate::session::{SessionFit, session_squeezes, squeezes_of};
use crate::sizes::{Move, Squeeze};
use crate::stdin::STANDARD_INPUT;
use crate::window::{Window, WindowId};
use std::collections::HashMap;

pub(crate) const BUFFER_LIST: &str = "Buffer list";

/// The fewest lines a window gets when several files or buffers are opened
/// at once, unless `--window-lines` says.
pub const WINDOW_LINES: usize = 4;
const HELP_NAME: &str = "Help";

/// The buffer list or help, shown alone on the screen until Return (the
/// original showed them on page -1).
#[derive(Debug)]
pub struct Special {
    /// The windows to go back to, and which was current.
    order: Vec<WindowId>,
    current: WindowId,
    /// The list, or help.
    buffer: BufferId,
}

/// What fitting a window did: each window's height before, with what had been
/// taken from it, and after.
#[derive(Clone, Debug)]
pub struct Filled {
    window: WindowId,
    before: Vec<(WindowId, usize, Vec<Squeeze>)>,
    after: Vec<(WindowId, usize)>,
}

impl Filled {
    /// For a copy of the page, with its windows' copies.
    pub(crate) fn rename(&mut self, copies: &HashMap<WindowId, WindowId>) {
        let before = self.before.iter_mut().map(|b| &mut b.0);
        let after = self.after.iter_mut().map(|a| &mut a.0);
        for id in before.chain(after).chain([&mut self.window]) {
            *id = copies.get(id).copied().unwrap_or(*id);
        }
        for (_, _, squeezed) in &mut self.before {
            crate::sizes::rename(squeezed, copies);
        }
    }
}

impl Editor {
    /// Each window's height, from the top.
    fn heights(&self) -> Vec<(WindowId, usize)> {
        let order = self.window_order.iter();
        order.map(|&w| (w, self.windows[w].height)).collect()
    }

    /// Whether `toggle_fill_window` in a window would put the sizes back:
    /// it was the last fitted, and no window's size has changed since.
    /// Scrolling doesn't matter, so this is the same from the keys as from
    /// the screen.
    pub(crate) fn would_restore(&self, w: WindowId) -> bool {
        self.filled
            .as_ref()
            .is_some_and(|f| f.window == w && f.after == self.heights())
    }

    /// The sizes from before the last fit, if `would_restore` says so.
    fn put_sizes_back(&mut self) {
        for (w, height, squeezed) in self.filled.take().map(|f| f.before).unwrap_or_default() {
            let win = &mut self.windows[w];
            (win.height, win.squeezed) = (height, squeezed);
        }
    }

    /// Puts a window's top back where it was before it shrank, if it's only
    /// that that has moved it, and the cursor will show from there with the
    /// window as high as the others let it be.
    fn go_back_to_top_before_shrinking(&mut self, w: WindowId) {
        let others = self.window_order.iter().filter(|&&x| x != w);
        let spare: usize = others
            .map(|&x| &self.windows[x])
            .map(|x| x.height.saturating_sub(x.min_height))
            .sum();
        let win = &self.windows[w];
        let (b, most, t) = (win.buffer, win.height + spare, win.top);
        let buffer = &self.buffers[b];
        let Some((&last, before)) = win.shrunk_from.split_last() else {
            return;
        };
        if buffer.pos(last) != buffer.pos(t) {
            return;
        }
        let dot = buffer.pos(win.dot);
        let v = self.view(w);
        let mut before = before.iter().map(|&p| self.row_at(v, buffer.pos(p)).start);
        let back = before.find(|&top| self.rows_down(v, top, dot, most).is_some());
        if let Some(top) = back {
            self.buffers[b].set_pos(t, top);
            self.set_shrunk_from(w, &[]);
        }
    }

    /// The last fit on a page, for the session, if no size has changed since.
    pub(crate) fn session_fit(&self, page: i64, windows: &[WindowId]) -> Option<SessionFit> {
        let f = match page == self.page {
            true => self.filled.as_ref(),
            false => self.pages.get(&page)?.filled.as_ref(),
        }?;
        let now = windows.iter().map(|&w| (w, self.windows[w].height));
        if !now.eq(f.after.iter().copied()) {
            return None;
        }
        Some(SessionFit {
            window: windows.iter().position(|&w| w == f.window)?,
            before: f.before.iter().map(|b| b.1).collect(),
            squeezed: f
                .before
                .iter()
                .map(|b| session_squeezes(&b.2, windows))
                .collect(),
        })
    }

    /// Puts back a session's fit, on the page being restored, its windows as
    /// high as they were; not if the sizes before wouldn't fill the screen.
    pub(crate) fn restore_fit(&mut self, fit: &SessionFit) {
        let after = self.heights();
        let rows: usize = after.iter().map(|a| a.1).sum();
        if fit.before.len() == after.len()
            && fit.before.iter().sum::<usize>() == rows
            && let Some(&(window, _)) = after.get(fit.window)
        {
            let before = after.iter().zip(&fit.before).enumerate();
            let before = before.map(|(i, (&(w, _), &height))| {
                let squeezed = fit.squeezed.get(i).map_or(&[][..], |s| s);
                (w, height, squeezes_of(squeezed, &self.window_order))
            });
            self.filled = Some(Filled {
                window,
                before: before.collect(),
                after,
            });
        }
    }
}

/// The buffer name for a file: the last part of its path.
pub fn name_for_path(path: &str) -> &str {
    path.rsplit(['/', '\\'])
        .next()
        .filter(|n| !n.is_empty())
        .unwrap_or(path)
}

impl Special {
    /// The windows of the page underneath.
    pub fn order(&self) -> &[WindowId] {
        &self.order
    }

    /// The current window of the page underneath.
    pub fn current_window(&self) -> WindowId {
        self.current
    }
}

impl Editor {
    // ---- Buffers -------------------------------------------------------------

    /// Adds a buffer, numbering it for the buffer list.
    pub(crate) fn add_buffer(&mut self, mut buffer: Buffer) -> BufferId {
        buffer.serial = self.next_serial;
        self.next_serial += 1;
        let lang = self.language_for(buffer.path.as_deref());
        let b = self.buffers.insert(buffer);
        self.set_language(b, lang);
        b
    }

    /// A buffer name not yet used: `name`, else `name<2>`, `name<3>`, ...
    /// (`BUFFER.RAT:270-328`).
    pub(crate) fn unique_name(&self, name: &str) -> String {
        let used = |n: &str| self.buffer_named(n).is_some();
        if !used(name) {
            return name.to_string();
        }
        (2..)
            .map(|i| format!("{name}<{i}>"))
            .find(|n| !used(n))
            .expect("a free name")
    }

    /// The buffer with this name. Case counts, as in files' names, but not
    /// on Windows (the original ignored it, as VMS did, `BUFFER.RAT:196`).
    pub(crate) fn buffer_named(&self, name: &str) -> Option<BufferId> {
        let any_case = crate::paths::windows_like(&self.folders.here);
        let same = |b: &Buffer| match any_case {
            true => b.name.to_lowercase() == name.to_lowercase(),
            false => b.name == name,
        };
        self.buffers.iter().find(|(_, b)| same(b)).map(|(id, _)| id)
    }

    /// The buffer holding this file, or a new one for it, read when a
    /// window first shows it (from its checkpoint if `recover`).
    pub(crate) fn file_buffer(&mut self, path: &str, recover: bool) -> BufferId {
        if let Some(id) = self.buffer_for_file(path) {
            return id;
        }
        let name = self.unique_name(name_for_path(path));
        let mut buffer = Buffer::new(name, Some(path.to_string()));
        buffer.load_state = LoadState::Unread { recover };
        self.add_buffer(buffer)
    }

    /// The buffer of a file, however its name was written: `~/x`, a
    /// relative name and a full one are the same file (`Folders::full_name`).
    pub(crate) fn buffer_for_file(&self, path: &str) -> Option<BufferId> {
        let full = |p: &str| self.folders.full_name(p);
        let want = full(path);
        let same = |b: &Buffer| b.path.as_deref().is_some_and(|p| full(p) == want);
        self.buffers.iter().find(|(_, b)| same(b)).map(|(id, _)| id)
    }

    /// Starts reading the files shown on the screen that haven't been read
    /// (`pa_ready`): a file isn't read until its page is first shown. One
    /// only previewed there is read too, for the preview to show.
    pub(crate) fn read_shown_files(&mut self) {
        let shown: Vec<BufferId> = self
            .all_windows()
            .into_iter()
            .map(|w| self.windows[w].buffer)
            .collect();
        for b in shown {
            let b = self.preview_source(b).unwrap_or(b);
            self.start_read(b);
        }
    }

    /// Starts reading a buffer's file if it hasn't been read.
    fn start_read(&mut self, b: BufferId) {
        let buffer = &mut self.buffers[b];
        let LoadState::Unread { recover } = buffer.load_state else {
            return;
        };
        let Some(path) = buffer.path.clone() else {
            buffer.load_state = LoadState::Ready;
            return;
        };
        buffer.load_state = LoadState::Reading;
        let id = self.new_request_id();
        if recover {
            self.requests.push(Request::ReadCheckpoint { id, path });
            self.pending.insert(id, Pending::Recover(b));
        } else {
            self.requests.push(Request::ReadFile { id, path });
            self.pending.insert(id, Pending::Load(b));
        }
    }

    /// Forgets a buffer whose name turned out to be a folder: its windows
    /// go, or show another buffer if they're the only one.
    pub(crate) fn discard_buffer(&mut self, b: BufferId) {
        let showing: Vec<WindowId> = self
            .windows
            .iter()
            .filter(|(_, w)| w.buffer == b)
            .map(|(id, _)| id)
            .collect();
        for w in showing {
            // Gone with a window closed before it, as its pane.
            if !self.windows.contains_key(w) {
                continue;
            }
            if self.panes_of(w).len() > 1 && self.all_windows().contains(&w) {
                self.close_pane(w);
            } else if self.window_order.contains(&w) && self.window_order.len() > 1 {
                let _ = self.delete_window(w);
            } else {
                let other = self.other_buffer(b);
                self.show_buffer(w, other);
            }
        }
        self.buffers.remove(b);
    }

    /// The most recently made buffer other than `b`, or a new empty one.
    pub(crate) fn other_buffer(&mut self, b: BufferId) -> BufferId {
        let other = self
            .buffers
            .iter()
            .filter(|&(id, buf)| id != b && buf.name != BUFFER_LIST && buf.name != HELP_NAME)
            .max_by_key(|(_, buf)| (buf.path.is_some(), buf.serial))
            .map(|(id, _)| id);
        match other {
            Some(o) => o,
            None => {
                let name = self.unique_name("main");
                self.add_buffer(Buffer::new(name, None))
            }
        }
    }

    // ---- Windows and the buffers they show ------------------------------------

    /// Rows for windows and their mode lines: all but the message line.
    pub(crate) fn window_rows(&self) -> usize {
        (self.height as usize).saturating_sub(1).max(2)
    }

    pub(crate) fn used_rows(&self) -> usize {
        self.window_order
            .iter()
            .map(|&w| self.windows[w].height + 1)
            .sum()
    }

    /// Where in the stack of windows `w` is, or the window it's a pane of.
    pub(crate) fn index_of(&self, w: WindowId) -> usize {
        let w = self.row_of(w);
        self.window_order
            .iter()
            .position(|&x| x == w)
            .expect("window on screen")
    }

    /// Where a new window onto `b` starts: where another window on the
    /// screen shows it, else where it was last seen (`BUFFER.RAT:18-29`).
    fn view_of(&self, b: BufferId) -> (usize, usize) {
        let buffer = &self.buffers[b];
        if let Some(w) = self
            .all_windows()
            .into_iter()
            .map(|w| &self.windows[w])
            .find(|w| w.buffer == b)
        {
            return (buffer.pos(w.dot), buffer.pos(w.top));
        }
        buffer
            .view
            .map_or((0, 0), |(d, t)| (buffer.pos(d), buffer.pos(t)))
    }

    /// A window onto `b` filling the screen.
    pub(crate) fn full_window(&mut self, b: BufferId) -> WindowId {
        let height = self.window_rows() - 1;
        self.new_window(b, height)
    }

    pub(crate) fn new_window(&mut self, b: BufferId, height: usize) -> WindowId {
        let (dot, top) = self.view_of(b);
        let buffer = &mut self.buffers[b];
        let (dot, top) = (buffer.new_position(dot), buffer.new_position(top));
        self.windows.insert(Window {
            width: self.width as usize,
            ..Window::new(b, dot, top, height)
        })
    }

    /// The window stops showing its buffer. If no other window on the
    /// screen shows it, the buffer remembers the window's cursor and top.
    pub(crate) fn detach(&mut self, w: WindowId) {
        self.end_selection(w);
        self.set_shrunk_from(w, &[]);
        self.stop_following(w);
        let win = &self.windows[w];
        let b = win.buffer;
        let shown_elsewhere = self
            .all_windows()
            .iter()
            .any(|&x| x != w && self.windows[x].buffer == b);
        let buffer = &mut self.buffers[b];
        if shown_elsewhere {
            buffer.remove_position(win.dot);
            buffer.remove_position(win.top);
        } else {
            if let Some((d, t)) = buffer.view.take() {
                buffer.remove_position(d);
                buffer.remove_position(t);
            }
            buffer.view = Some((win.dot, win.top));
        }
    }

    /// Shows buffer `b` in window or pane `w`, its other panes staying as they
    /// are, a preview of what it showed too, till it's closed.
    pub(crate) fn show_buffer(&mut self, w: WindowId, b: BufferId) {
        self.show_one_buffer(w, b);
    }

    /// The buffers a window's panes show, a preview's being its file's:
    /// whether two windows show the same.
    fn shown_in(&self, w: WindowId) -> Vec<BufferId> {
        let shown = self.panes_of(w).into_iter().map(|p| self.windows[p].buffer);
        let mut shown: Vec<BufferId> = shown.map(|b| self.preview_source(b).unwrap_or(b)).collect();
        shown.sort();
        shown.dedup();
        shown
    }

    pub(crate) fn show_one_buffer(&mut self, w: WindowId, b: BufferId) {
        if self.windows[w].buffer == b {
            return;
        }
        self.detach(w);
        let (dot, top) = self.view_of(b);
        let buffer = &mut self.buffers[b];
        let (dot, top) = (buffer.new_position(dot), buffer.new_position(top));
        let win = &mut self.windows[w];
        (win.buffer, win.dot, win.top) = (b, dot, top);
        win.restore = None;
        win.placed = 0;
        (win.hscroll, win.slide) = (0, 0);
    }

    /// Removes a window and its panes.
    pub(crate) fn remove_window(&mut self, w: WindowId) {
        while let Some(p) = self.windows[w].panes.pop() {
            self.detach(p);
            self.windows.remove(p);
        }
        self.detach(w);
        self.window_order.retain(|&x| x != w);
        self.windows.remove(w);
    }

    /// Splits the current window: it keeps the top half and a copy below it
    /// becomes current (`WINDOW.RAT:8-31`).
    pub(crate) fn split_window(&mut self) -> Result<WindowId, CommandError> {
        let pane = self.current;
        let cur = self.row_of(pane);
        self.current = cur;
        let s = self.windows[cur].height;
        if s < 3 || self.new_windows_fit(cur) == 0 {
            self.current = pane;
            return Err(CommandError::msg("Can't split window!"));
        }
        self.windows[cur].height = s / 2;
        self.sized(cur);
        let w = self.new_window_below((s - 1) / 2);
        // Its mode line is where the current one's was.
        self.hand_over(cur, w);
        // What it shows is what a window this high did.
        self.windows[w].placed = s;
        // New: with the same panes, the copy of the current one current.
        let (width, narrowed) = (self.windows[cur].width, self.windows[cur].narrowed.clone());
        (self.windows[w].width, self.windows[w].narrowed) = (width, narrowed);
        let mut copies = HashMap::from([(cur, w)]);
        for p in self.windows[cur].panes.clone() {
            let b = self.windows[p].buffer;
            let c = self.new_window(b, self.windows[w].height);
            let buffer = &self.buffers[b];
            let (dot, top) = (
                buffer.pos(self.windows[p].dot),
                buffer.pos(self.windows[p].top),
            );
            let (cd, ct) = (self.windows[c].dot, self.windows[c].top);
            let buffer = &mut self.buffers[b];
            buffer.set_pos(cd, dot);
            buffer.set_pos(ct, top);
            let (width, narrowed) = (self.windows[p].width, self.windows[p].narrowed.clone());
            (self.windows[c].width, self.windows[c].narrowed) = (width, narrowed);
            self.windows[c].placed = s;
            self.windows[w].panes.push(c);
            copies.insert(p, c);
        }
        for c in self.panes_of(w) {
            crate::sizes::rename(&mut self.windows[c].narrowed, &copies);
        }
        if let Some(&c) = copies.get(&pane) {
            self.current = c;
            if c != w {
                self.windows[w].last_pane = Some(c);
            }
        }
        self.sync_panes();
        Ok(w)
    }

    /// A window below the current one, onto its buffer, which becomes
    /// current. Its lines are the caller's to find.
    fn new_window_below(&mut self, height: usize) -> WindowId {
        let w = self.new_window(self.windows[self.current].buffer, height);
        let i = self.index_of(self.current);
        self.window_order.insert(i + 1, w);
        self.current = w;
        w
    }

    /// How many new windows there's room for, halving `w`, every window
    /// having a line, squashed or not, or as many as `w#` keeps for it.
    pub(crate) fn new_windows_fit(&self, w: WindowId) -> usize {
        let others = self.window_order.iter().filter(|&&x| x != w);
        let kept: usize = others
            .map(|&x| {
                let win = &self.windows[x];
                win.height.min(win.min_height).max(1) + 1
            })
            .sum();
        (self.window_rows().saturating_sub(kept) / 2).saturating_sub(1)
    }

    /// Opens `w` if it's squashed, as high as it was, or `most` lines, or as
    /// near as the others can spare, and one at least.
    pub(crate) fn open_window(&mut self, w: WindowId, most: usize) {
        let pane = w;
        let w = self.row_of(w);
        if self.windows[w].height == 0 {
            self.grow_window(w, self.own_height(w).min(most).max(1));
        }
        self.sync_panes();
        if pane != w || !self.windows[w].panes.is_empty() {
            self.open_pane(pane);
        }
    }

    /// Lines for `w` until it has `height`: first those it's owed, from the
    /// windows their mode lines gave them to (`move_bar`); then by moving the
    /// mode line above it up, or its own down. The current window keeps a
    /// line, and the others their `w#` sizes, unless it would have none.
    pub(crate) fn grow_window(&mut self, w: WindowId, height: usize) {
        let w = self.row_of(w);
        let mut owed: Vec<_> = self.windows[w].squeezed.clone();
        owed.retain(|s| s.lines > 0);
        for s in owed.iter().rev() {
            let Some(by) = s.by.filter(|by| self.window_order.contains(by)) else {
                continue;
            };
            let wanted = height.saturating_sub(self.windows[w].height);
            let j = self.index_of(by);
            let lines = wanted.min(s.lines as usize);
            // The other way to when it took them.
            let down = self.index_of(w) <= j;
            self.move_bar(
                j,
                Move {
                    down,
                    lines,
                    to: Some(w),
                    ..Move::default()
                },
            );
        }
        let i = self.index_of(w);
        for least in [1, 0] {
            for (j, down) in [(i.wrapping_sub(1), false), (i, true)] {
                let wanted = height.saturating_sub(self.windows[w].height);
                if wanted > 0 && j < self.window_order.len() {
                    let m = Move {
                        down,
                        lines: wanted,
                        to: Some(w),
                        least,
                        ..Move::default()
                    };
                    self.move_bar(j, m);
                }
            }
        }
        // If the others are at their `w#` sizes, a line all the same: that
        // of the window the cursor was in, or the nearest.
        if self.windows[w].height == 0 {
            let from = self.focus.map(|(x, _)| x);
            let order = self.window_order.iter().copied();
            let current = self.row_of(self.current);
            let spare = |x: WindowId| self.windows[x].height > usize::from(x == current);
            let mut with = order.filter(|&x| x != w && spare(x));
            let nearest = with.clone().min_by_key(|&x| self.index_of(x).abs_diff(i));
            if let Some(x) = with.find(|&x| Some(x) == from).or(nearest) {
                // Owed by it, to have back when it closes (not by the
                // screen, which would give it back when it grows).
                self.take_lines(x, 1, Some(w));
                self.give_lines(w, 1);
            }
        }
    }

    /// Makes room for a new window below the current one, enlarging the
    /// current window first if it must (`WINDOW.RAT:87-94`).
    fn pop_up_window(&mut self) -> Result<WindowId, CommandError> {
        let w = self
            .split_with_room(false)
            .map_err(|_| CommandError::msg("Can't make a new window!"))?;
        // New: for another buffer, so one pane, not a copy of the current
        // window's.
        for p in self.windows[w].panes.clone() {
            self.close_pane(p);
        }
        self.windows[w].last_pane = None;
        self.current = w;
        Ok(w)
    }

    /// Splits the current window, the others giving it the lines it needs
    /// first if it's too low, which they have back when the new one closes;
    /// or if they're to be two `halves` onto the same buffer, either.
    pub(crate) fn split_with_room(&mut self, halves: bool) -> Result<WindowId, CommandError> {
        let cur = self.row_of(self.current);
        if self.new_windows_fit(cur) == 0 {
            return Err(CommandError::msg("Can't split window!"));
        }
        let mut given = Vec::new();
        if self.windows[cur].height < 3 {
            let order = self.window_order.iter();
            let before = order
                .map(|&x| (x, self.windows[x].height, self.windows[x].squeezed.clone()))
                .collect();
            while self.windows[cur].height < 3 && self.enlarge_window(cur, 1) {}
            self.sync_panes();
            given = self.owe_for_split(cur, before, halves);
        }
        let w = self.split_window()?;
        self.windows[w].squeezed = given;
        Ok(w)
    }

    /// The rows after the end of its file that `w` shows, which it can lose
    /// without hiding anything: it keeps the row the file ends on.
    pub(crate) fn blank_rows(&self, w: WindowId) -> usize {
        let win = &self.windows[w];
        let buffer = &self.buffers[win.buffer];
        if buffer.load_state != LoadState::Ready {
            return 0;
        }
        let top = buffer.pos(win.top);
        let end = self.rows_down(self.view(w), top, buffer.len(), win.height);
        end.map_or(0, |row| win.height - row - 1)
    }

    /// One more line for `w`, as if its mode line were dragged down, or if
    /// nothing below can spare one, the one above it up (`WINDOW.RAT:117-153`
    /// takes it from the first window below that can spare one, else above).
    /// New: first any it gave them, then rows after the end of their files,
    /// then the nearest; and the others are left `least` lines, or
    /// their `w#` sizes: 0 squashes them.
    fn enlarge_window(&mut self, w: WindowId, least: usize) -> bool {
        let w = self.row_of(w);
        let i = self.index_of(w);
        let m = Move {
            lines: 1,
            to: Some(w),
            least,
            ..Move::default()
        };
        self.move_bar(i, Move { down: true, ..m }) == 1 || (i > 0 && self.move_bar(i - 1, m) == 1)
    }

    /// One line less for `w`, given back by the mode line, its own or the
    /// one above, that last gave it lines, as if that were dragged back but
    /// only `w` gave the line; else by its own dragged up, or the bottom
    /// one's, the one above it down: to those that mode line took lines from,
    /// else to the window below, or above (`WINDOW.RAT:155-181`).
    pub(crate) fn shrink_window(&mut self, w: WindowId) -> bool {
        let w = self.row_of(w);
        let i = self.index_of(w);
        if self.windows[w].height <= 1 || self.window_order.len() == 1 {
            return false;
        }
        let above = i.checked_sub(1).map(|j| self.window_order[j]);
        let given = self.windows[w].squeezed.iter().rev().find(|s| s.lines < 0);
        let last = i + 1 == self.window_order.len();
        let up = match given.and_then(|s| s.by) {
            Some(by) if by == w && !last => true,
            Some(by) if Some(by) == above => false,
            _ => !last,
        };
        let m = Move {
            lines: 1,
            only: Some(w),
            ..Move::default()
        };
        let moved = match up {
            true => self.move_bar(i, m),
            false => self.move_bar(i - 1, Move { down: true, ..m }),
        };
        moved == 1
    }

    /// Deletes a window; its lines go to the neighbour that becomes current
    /// (`WINDOW.RAT:203-228`); new: or would, if it were current, unless
    /// that's squashed, then to the nearest that isn't; and first to those it took
    /// lines from, or if it's fitted, as they were before, unless the neighbour
    /// shows the same buffer, which then has all of them. The only one on its page goes with the page
    /// (new), if there's another.
    pub(crate) fn delete_window(&mut self, w: WindowId) -> CommandResult {
        let w = self.row_of(w);
        let was_current = self.row_of(self.current) == w;
        let n = self.window_order.len();
        if n == 1 {
            return self.delete_page();
        }
        if self.would_restore(w) {
            self.put_sizes_back();
        }
        let i = self.index_of(w);
        let same = {
            let shown = self.shown_in(w);
            move |e: &Editor, x: WindowId| e.shown_in(x) == shown
        };
        let heir = if i == 0 {
            self.window_order[1]
        } else if i == n - 1 {
            self.window_order[i - 1]
        } else {
            let (prev, next) = (self.window_order[i - 1], self.window_order[i + 1]);
            if !same(self, prev) && same(self, next) {
                next
            } else {
                prev
            }
        };
        let mut lines = self.windows[w].height + 1;
        let joins = same(self, heir) && self.windows[heir].height > 0;
        if joins {
            lines = self.repay_split(w, heir, lines);
            // What other mode lines gave it or took from it, the other has.
            for s in self.windows[w].squeezed.clone() {
                if s.by != Some(w) && s.by != Some(heir) {
                    self.windows[heir].squeezed.push(s);
                }
            }
            self.merge_squeezes(heir);
            self.hand_over(w, heir);
        } else {
            lines = self.close_lines(w, lines);
        }
        if was_current && self.windows[heir].height == 0 && lines > 0 {
            // About to be gone into, and not given its lines back: those
            // left, or what opening it takes.
            let opened = self.own_height(heir).clamp(1, lines);
            self.give_lines(heir, opened);
            lines -= opened;
        }
        let mut to = heir;
        if !was_current && self.windows[heir].height == 0 {
            let order = self.window_order.iter().enumerate();
            let open = order.filter(|&(_, &x)| x != w && self.windows[x].height > 0);
            to = open
                .min_by_key(|(j, _)| j.abs_diff(i))
                .map_or(heir, |(_, &x)| x);
        }
        // Not paying anything back: what mode lines took from it, they owe
        // it still.
        self.windows[to].height += lines;
        self.remove_window(w);
        if was_current {
            self.current = self.windows[heir].last_pane.unwrap_or(heir);
        }
        self.sync_panes();
        Ok(())
    }

    /// Shares the lines out evenly, spare ones to the top windows
    /// (`WINDOW.RAT:283-297`).
    pub(crate) fn equalize_windows(&mut self) {
        let mut ss = self.window_rows();
        let mut nw = self.window_order.len();
        for w in self.window_order.clone() {
            let size = (ss / nw + (ss % nw).min(1)).saturating_sub(1).max(1);
            self.windows[w].height = size;
            self.windows[w].squeezed.clear();
            ss = ss.saturating_sub(size + 1);
            nw -= 1;
        }
        // On a screen too small for a line each.
        self.fit_windows();
    }

    /// The same for those that aren't squashed.
    pub(crate) fn equalize_open_windows(&mut self) {
        let order = self.window_order.iter().copied();
        let open: Vec<_> = order
            .filter(|&w| self.windows[w].height > 0 || self.squashed_by_screen(w))
            .collect();
        let squashed = self.window_order.len() - open.len();
        self.share_rows(&open, self.window_rows().saturating_sub(squashed));
    }

    /// After a resize: the bottom window takes up the difference; on a
    /// smaller screen, windows shrink from the bottom, and those that can't
    /// fit go (their buffers stay). New: before any go, all but the current
    /// one are squashed, from the bottom; and on a larger one, those it took
    /// lines from have them back first, the last taken first.
    pub(crate) fn fit_windows(&mut self) {
        let rows = self.window_rows();
        let last = |e: &Editor, height: fn(usize) -> bool, or_current: bool| {
            let current = e.row_of(e.current);
            let mut order = e.window_order.iter().rev();
            order
                .find(|&&w| height(e.windows[w].height) && (or_current || w != current))
                .copied()
        };
        // New: every window gives in proportion to its height, keeping a
        // line; only then the last ones as before.
        let over = self.used_rows().saturating_sub(rows);
        if over > 0 {
            let order = self.window_order.clone();
            self.take_in_proportion(crate::sizes::Axis::Rows, &order, over);
        }
        while self.used_rows() > rows {
            if let Some(w) = last(self, |h| h > 1, true) {
                self.take_lines(w, 1, None);
            } else if let Some(w) = last(self, |h| h == 1, false) {
                self.take_lines(w, 1, None);
            } else if let Some(w) = last(self, |_| true, false) {
                self.remove_window(w);
            } else {
                break;
            }
        }
        let spare = rows.saturating_sub(self.used_rows());
        let spare = self.free_lines(spare, None, &self.window_order.clone());
        // New: what's left in proportion to the windows' heights.
        let order = self.window_order.clone();
        if spare > 0 && !self.give_in_proportion(crate::sizes::Axis::Rows, &order, spare) {
            let w = self.row_of(self.current);
            self.windows[w].height += spare;
        }
        self.fit_panes();
        self.sync_panes();
    }

    // ---- The buffer list and help ---------------------------------------------

    /// Shows `b` alone on the screen until Return.
    fn enter_special(&mut self, b: BufferId, what: &str) -> CommandResult {
        if self.special.is_some() {
            return Err(CommandError::msg(format!("Can't enter {what}!")));
        }
        let message = self.view_message(b, true);
        let order = std::mem::take(&mut self.window_order);
        let w = self.full_window(b);
        self.special = Some(Special {
            order,
            current: self.current,
            buffer: b,
        });
        self.window_order = vec![w];
        self.current = w;
        self.message = message.unwrap_or_default();
        Ok(())
    }

    /// Whether the cursor is in the buffer list or help, for the keys that
    /// close them, rather than in a file opened beside them to look at. If
    /// that has taken their place, the keys close it all.
    pub(crate) fn in_special(&self) -> bool {
        self.special.as_ref().is_some_and(|s| {
            let shows = |w: &WindowId| self.windows[*w].buffer == s.buffer;
            shows(&self.current) || !self.all_windows().iter().any(shows)
        })
    }

    /// Whether closing window `w` leaves the buffer list or help: it's the
    /// last showing it, or the last of all.
    pub(crate) fn closes_special(&self, w: WindowId) -> bool {
        self.special.as_ref().is_some_and(|s| {
            // With panes, any of the window's.
            let shows = |w: WindowId| {
                self.panes_of(w)
                    .iter()
                    .any(|&p| self.windows[p].buffer == s.buffer)
            };
            let w = self.row_of(w);
            let mut others = self.window_order.iter().filter(|&&o| o != w);
            self.window_order.len() == 1 || (shows(w) && !others.any(|&o| shows(o)))
        })
    }

    /// Return in the buffer list or help: back to the windows as they were.
    /// Returns false if neither is showing.
    /// Leaves help or the buffer list, if it's the one named that's open.
    fn leave_special_named(&mut self, name: &str) {
        let open = self.special.as_ref().map(|s| s.buffer);
        if open.is_some_and(|b| self.buffers.get(b).is_some_and(|b| b.name == name)) {
            self.leave_special();
        }
    }

    pub(crate) fn leave_special(&mut self) -> bool {
        let Some(s) = self.special.take() else {
            return false;
        };
        // With no windows on the screen, each buffer remembers where its
        // window was, so help opens where it was left.
        for w in std::mem::take(&mut self.window_order) {
            self.detach(w);
            self.windows.remove(w);
        }
        self.window_order = s.order;
        self.current = s.current;
        self.fit_windows();
        self.message.clear();
        // New: leaving the buffer list, which shows every page's buffers,
        // says which page it's back on, when there are several.
        let list = self
            .buffers
            .get(s.buffer)
            .is_some_and(|b| b.name == BUFFER_LIST);
        if list && !self.pages.is_empty() {
            self.message = format!("Page {}", self.page);
        }
        true
    }

    /// The buffer list, in Markdown (`BUFFER.RAT:355-444`, as a table):
    /// files first, then other buffers, each with its language, size and
    /// every page showing it (new: its lines and encoding too). As in the original, `M` marks a changed buffer
    /// (new: `R` one in readonly mode, or with `--readonly`, `W` one that
    /// isn't), and `*`
    /// after this page's number the current window's buffer, whose name is
    /// also in bold. And the buffers, in the order of its rows.
    fn buffer_list_markdown(&self) -> (String, Vec<BufferId>) {
        let ids = self.listed_buffers();
        let current = self.buffer_behind();
        // Marked are the exceptions: readonly buffers, or with
        // `--readonly`, the ones that can be changed.
        let mostly_readonly = self.readonly_files && self.bindings.nowrite_start().is_some();
        let header = match mostly_readonly {
            true => "MW",
            false => "MR",
        };
        let mut s = format!(
            "| {header} | Name | Language | Size | Pages | Lines | Encoding | File |\n|---|---|---|--:|---|--:|---|---|\n",
        );
        for &id in &ids {
            let b = &self.buffers[id];
            // A file not read yet may be going to be readonly, if it exists.
            let will_be = b.restore.as_ref().is_some_and(|r| r.readonly);
            let readonly = will_be || self.readonly_if_exists(id) || self.in_nowrite_map(id);
            let second = match (mostly_readonly, readonly) {
                (true, false) => "W",
                (false, true) => "R",
                _ => "",
            };
            // M first and the other second, always: alone, it's after a
            // no-break space, which the table doesn't trim.
            let first = match (b.is_modified(), second) {
                (true, _) => "M",
                (false, "") => "",
                (false, _) => "\u{a0}",
            };
            let flag = format!("{first}{second}");
            let mut name = escape_markdown(&b.name);
            if id == current {
                name = format!("**{name}**");
            }
            // What `display_window_status` says of it too. Its lines as `wc
            // -l` counts them, not the empty one after the last newline.
            let t = &b.text;
            let last_empty = t.line_start(t.line_count() - 1) == t.len();
            let (size, lines, format) = match b.load_state {
                LoadState::Ready => (
                    b.len().to_string(),
                    (t.line_count() - usize::from(last_empty)).to_string(),
                    b.format.describe(),
                ),
                _ => Default::default(),
            };
            let mut pages = self.pages_showing(id);
            pages.retain(|&n| n >= 0);
            pages.sort_unstable();
            let pages: Vec<String> = pages
                .iter()
                .map(|&n| {
                    if id == current && n == self.page {
                        format!("{n}\\*")
                    } else {
                        n.to_string()
                    }
                })
                .collect();
            let file = escape_markdown(b.path.as_deref().unwrap_or(""));
            let language = escape_markdown(&self.languages[b.language].name);
            s.push_str(&format!(
                "| {flag} | {name} | {language} | {size} | {} | {lines} | {format} | {file} |\n",
                pages.join(", ")
            ));
        }
        let key = match mostly_readonly {
            true => "W: writable, as the others aren't.",
            false => "R: in readonly mode.",
        };
        s.push_str(&format!(
            "\nM: changed since it was read or written. {key} \\* after a page, and in bold: the buffer in the current window. This is page {}.\n",
            self.page
        ));
        (s, ids)
    }

    /// The current buffer, or behind help or the buffer list, the one that
    /// was.
    pub(crate) fn buffer_behind(&self) -> BufferId {
        match &self.special {
            Some(s) => self.windows[s.current].buffer,
            None => self.buffer_id(),
        }
    }

    /// The buffers as listed, files first, each in the order made.
    pub(crate) fn listed_buffers(&self) -> Vec<BufferId> {
        let mut ids: Vec<_> = self
            .buffers
            .iter()
            .filter(|(_, b)| b.name != BUFFER_LIST)
            .map(|(id, b)| (b.path.is_none(), b.serial, id))
            .collect();
        ids.sort();
        ids.into_iter().map(|(_, _, id)| id).collect()
    }

    /// Whether the buffer list is showing.
    pub(crate) fn in_buffer_list(&self) -> bool {
        self.special.is_some() && self.current_buffer_ref().name == BUFFER_LIST
    }

    /// Goes to the buffer on the buffer list's line at `pos`: to a window
    /// showing it, on this page if one is, else on another; or in a new
    /// window below the current one, as `visit_buffer` does.
    pub(crate) fn open_listed(&mut self, pos: usize) -> CommandResult {
        // After the table's header and the line under it.
        let row = self
            .preview_source_line(pos)
            .and_then(|line| line.checked_sub(2));
        let b = row
            .and_then(|r| self.listed.get(r).copied())
            .filter(|&b| self.buffers.contains_key(b))
            .ok_or_else(|| CommandError::msg("There's no buffer on this line."))?;
        self.leave_special();
        if self.buffers[b].name == HELP_NAME {
            return help(self);
        }
        // The current window if it shows it, then the top one that does
        // (with panes, any of them).
        let showing = |e: &Editor| {
            let order = e.all_windows().into_iter();
            std::iter::once(e.current)
                .chain(order)
                .find(|&w| e.windows[w].buffer == b)
        };
        let pages = self.pages_showing(b).into_iter();
        let here = self.page;
        if let Some(page) = pages.min_by_key(|&n| (n != here, n < 0, n)) {
            if page != here {
                self.switch_to_page(page);
            }
            if let Some(w) = showing(self) {
                self.current = w;
                return self.log_visited();
            }
        }
        let w = self.pop_up_window()?;
        self.show_buffer(w, b);
        self.log_visited()
    }

    // ---- Start-up --------------------------------------------------------------

    /// Opens the files given on the command line. Each group (a word of
    /// the command line) starts a page; its files share the page, each
    /// window with at least `window_lines` lines, and those that don't
    /// fit go on the pages after. Files are read when their page is first
    /// shown. (The original had spaces for windows and commas for pages,
    /// `EDIT.RAT:146-165`; but a shell expands `*` into words.)
    pub(crate) fn open_layout(&mut self, groups: &[Vec<String>], recover: bool) {
        let all: Vec<&str> = groups.iter().flatten().map(String::as_str).collect();
        if all.is_empty() {
            return;
        }
        // Prompt recall starts with the file names (`pr_add_to_recall`).
        let typed = |g: &Vec<String>| -> String {
            let names = g.iter().filter(|f| *f != STANDARD_INPUT);
            let names: Vec<_> = names.map(|f| crate::prompt::quoted(f)).collect();
            names.join(",")
        };
        let mut names: Vec<String> = groups.iter().map(typed).collect();
        names.retain(|n| !n.is_empty());
        self.recall.add(&names.join(" "));
        let start = self.windows[self.current].buffer;
        let first_page = self.page;
        let max_windows = (self.window_rows() / (self.window_lines + 1)).max(1);
        let mut page = first_page;
        let mut on_page = 0;
        for (i, group) in groups.iter().enumerate() {
            for (j, path) in group.iter().enumerate() {
                let b = if path == STANDARD_INPUT {
                    self.input_buffer()
                } else {
                    self.file_buffer(path, recover)
                };
                let new_page = (i > 0 && j == 0) || on_page == max_windows;
                if i == 0 && j == 0 {
                    self.show_buffer(self.current, b);
                    on_page = 1;
                } else if !new_page && let Ok(w) = self.pop_up_window() {
                    self.show_buffer(w, b);
                    on_page += 1;
                } else {
                    self.finish_start_page();
                    page = self.next_free_page(page);
                    self.start_page(page, b);
                    on_page = 1;
                }
            }
        }
        self.finish_start_page();
        self.show_page(first_page);
        // Drop the empty start-up buffer.
        let shown = self.windows.values().any(|w| w.buffer == start);
        let b = &self.buffers[start];
        if !shown && b.path.is_none() && b.is_empty() && !b.is_modified() {
            self.buffers.remove(start);
        }
        if all.len() > 1 {
            let n = all.len();
            let pages = self.page_count();
            self.opened_several = true;
            self.message = match self.page_keys() {
                _ if pages == 1 => format!("Opened {n} files."),
                Some(keys) => format!("Opened {n} files on {pages} pages; {keys} go through them."),
                None => format!("Opened {n} files on {pages} pages."),
            };
        }
        self.start_in_its_map();
        self.read_shown_files();
    }

    /// A page made at start-up: windows equal, the top one current.
    fn finish_start_page(&mut self) {
        self.equalize_windows();
        self.current = self.window_order[0];
    }

    /// The first unused page number after `n` (`pa_generate`).
    fn next_free_page(&self, n: i64) -> i64 {
        (n + 1..)
            .find(|k| *k != self.page && !self.pages.contains_key(k))
            .expect("a free page")
    }

    fn page_count(&self) -> usize {
        self.pages.keys().filter(|&&n| n >= 0).count() + usize::from(self.page >= 0)
    }
}

// ---- Commands ------------------------------------------------------------------

/// `wh`
pub fn split_window(e: &mut Editor) -> CommandResult {
    // From the mouse, the window it's on.
    if e.pointer.is_some_and(|p| p.window.is_some()) {
        e.switch_to_window_at_pointer()?;
    }
    e.split_with_room(true).map(|_| ())
}

/// `wd`
/// New: with panes, the current one, as the mode line's `×` does.
pub fn delete_window(e: &mut Editor) -> CommandResult {
    crate::panes::close_pane(e)
}

/// New: the window, with all its panes (the `—` menu's "Close this
/// window"); help or the buffer list in it closes as `×` would close it.
pub fn delete_whole_window(e: &mut Editor) -> CommandResult {
    e.seal_groups();
    let w = e.row_of(e.current);
    if e.closes_special(w) {
        e.leave_special();
        return Ok(());
    }
    e.delete_window(w)
}

/// `wo`
pub fn delete_other_windows(e: &mut Editor) -> CommandResult {
    let row = e.row_of(e.current);
    let others: Vec<_> = e
        .window_order
        .iter()
        .copied()
        .filter(|&w| w != row)
        .collect();
    for w in others {
        e.delete_window(w)?;
    }
    Ok(())
}

/// `wn`
pub fn next_window(e: &mut Editor) -> CommandResult {
    step_window(e, true)
}

/// `wp`
pub fn previous_window(e: &mut Editor) -> CommandResult {
    step_window(e, false)
}

/// Window to window, each to the pane last current in it; `next_pane` and
/// `previous_pane` go between panes. (Till 2026-12-23 these went through
/// every pane too.)
fn step_window(e: &mut Editor, forward: bool) -> CommandResult {
    let order = e.window_order.clone();
    let n = order.len();
    let row = e.row_of(e.current);
    let i = order.iter().position(|&w| w == row).unwrap_or(0);
    let to = order[if forward {
        (i + 1) % n
    } else {
        (i + n - 1) % n
    }];
    e.current = e.current_pane_of(to);
    Ok(())
}

/// `we`: a message, not an error, when it can't. New: it squashes the others
/// if it needs their last lines, as dragging a mode line does.
pub fn enlarge_window(e: &mut Editor) -> CommandResult {
    if !e.enlarge_window(e.current, 0) {
        e.set_message("Can't enlarge window!");
    }
    Ok(())
}

/// `ws`
pub fn shrink_window(e: &mut Editor) -> CommandResult {
    if !e.shrink_window(e.current) {
        e.set_message("Can't shrink window!");
    }
    Ok(())
}

/// `wf`: just big enough to show the end of the buffer, if there's room,
/// and still the cursor (`WINDOW.RAT:250-266`). New: the sizes before are
/// kept, for `toggle_fill_window` to put back; those before the first fit,
/// if it's fitted again from where it's been scrolled to. And it squashes
/// the others if it needs their last lines. And if the window has scrolled
/// only because it shrank, it's fitted from where it was before.
pub fn fill_window(e: &mut Editor) -> CommandResult {
    // With panes, the window's height for the current pane's text.
    let pane = e.current;
    let w = e.row_of(pane);
    let heights = e.heights();
    let before = match e.filled.take_if(|f| f.window == w && f.after == heights) {
        Some(f) => f.before,
        None => {
            let squeezed = |w: WindowId| e.windows[w].squeezed.clone();
            heights.iter().map(|&(w, h)| (w, h, squeezed(w))).collect()
        }
    };
    let height = e.windows[w].height;
    e.sized(w);
    e.go_back_to_top_before_shrinking(pane);
    let end = e.text().len();
    let would_show = |e: &Editor, height| {
        let win = &e.windows[pane];
        let top = e.buffers[win.buffer].pos(win.top);
        e.rows_down(e.view(pane), top, end, height).is_some()
    };
    while would_show(e, e.windows[w].height.saturating_sub(1)) {
        if !e.shrink_window(w) {
            break;
        }
        e.sync_panes();
    }
    while !e.window_shows_pos(pane, end) {
        if !e.enlarge_window(w, 0) {
            break;
        }
        e.sync_panes();
    }
    if !e.window_shows_pos(pane, e.dot()) {
        e.enlarge_window(w, 0);
        e.sync_panes();
    }
    // The size is for this top, so growing doesn't bring back an older one.
    if e.windows[w].height > height {
        e.set_shrunk_from(pane, &[]);
    }
    let after = e.heights();
    // A fit that changed nothing leaves another window's to be put back.
    if after != before.iter().map(|b| (b.0, b.1)).collect::<Vec<_>>() {
        e.filled = Some(Filled {
            window: w,
            before,
            after,
        });
    }
    Ok(())
}

/// New: `fill_window`, then the sizes from before it, if no window's size
/// has changed since, however the window has been scrolled: to fit it again
/// from there, put the sizes back first, or use `fill_window`.
pub fn toggle_fill_window(e: &mut Editor) -> CommandResult {
    // From the mouse, for the window it's on.
    if e.pointer.is_some_and(|p| p.window.is_some()) {
        e.switch_to_window_at_pointer()?;
    }
    if e.would_restore(e.row_of(e.current)) {
        e.put_sizes_back();
        return Ok(());
    }
    fill_window(e)
}

/// `wq`
pub fn equalize_windows(e: &mut Editor) -> CommandResult {
    e.equalize_windows();
    Ok(())
}

/// `w#`
pub fn set_minimum_size_of_window(e: &mut Editor) -> CommandResult {
    let w = e.row_of(e.current);
    let n = e.windows[w].height;
    e.windows[w].min_height = n;
    let s = if n == 1 { "" } else { "s" };
    e.set_message(&format!(
        "Window size will not be pushed below {n} line{s}."
    ));
    Ok(())
}

/// `wv`
pub fn visit_file(e: &mut Editor) -> CommandResult {
    e.ask("Visit file: ", Purpose::VisitFile { to: Where::Below });
    Ok(())
}

/// `visit_file_beside`: in a new pane.
pub fn visit_file_beside(e: &mut Editor) -> CommandResult {
    let to = beside(e)?;
    e.ask("Visit file beside: ", Purpose::VisitFile { to });
    Ok(())
}

/// `visit_buffer_beside`
pub fn visit_buffer_beside(e: &mut Editor) -> CommandResult {
    let to = beside(e)?;
    e.ask("Visit buffer beside: ", Purpose::VisitBuffer { to });
    Ok(())
}

/// Before asking what to show there: whether there's room.
fn beside(e: &Editor) -> Result<Where, CommandError> {
    match e.pane_splits(e.current) {
        true => Ok(Where::Beside),
        false => Err(CommandError::msg("No room for another pane!")),
    }
}

/// `wc`
pub fn change_file(e: &mut Editor) -> CommandResult {
    e.ask("Change to file: ", Purpose::VisitFile { to: Where::Here });
    Ok(())
}

/// `wb`
pub fn visit_buffer(e: &mut Editor) -> CommandResult {
    e.ask("Visit buffer: ", Purpose::VisitBuffer { to: Where::Below });
    Ok(())
}

/// `wx`
pub fn change_buffer(e: &mut Editor) -> CommandResult {
    e.ask(
        "Change to buffer: ",
        Purpose::VisitBuffer { to: Where::Here },
    );
    Ok(())
}

impl Editor {
    /// The answer to `wv` or `wc`: files' names, separated as on the command
    /// line by commas or, for another page, spaces, perhaps with wildcards
    /// (`multi_visit_file`, `BUFFER.RAT:65-98`). Their folders are listed
    /// first, one at a time, unless it's just a name.
    pub(crate) fn open_named(
        &mut self,
        answer: String,
        to: Where,
        mut folders: Vec<(String, Listing)>,
    ) -> CommandResult {
        let pages = self.files_named(&answer);
        // A file whose name has spaces, commas or quotes is that file.
        let whole = answer
            .contains(crate::prompt::SEVERAL)
            .then(|| self.file_named(&answer));
        let wild = |n: &&String| crate::prompt::is_pattern(n);
        let next = whole
            .iter()
            .chain(pages.iter().flatten().filter(wild))
            .map(|n| crate::paths::split_path(n).0)
            .find(|f| folders.iter().all(|(listed, _)| listed != f));
        if let Some(path) = next.map(String::from) {
            let id = self.new_request_id();
            folders.push((path.clone(), None));
            self.requests.push(Request::ListFolder { id, path });
            let pending = Pending::OpenNamed {
                answer,
                to,
                folders,
            };
            self.pending.insert(id, pending);
            return Ok(());
        }
        let listing = |path: &str| {
            let of = folders.iter().find(|(f, _)| f == path);
            of.and_then(|(_, listing)| listing.as_ref())
        };
        let exists = |n: &String| {
            let (path, name) = crate::paths::split_path(n);
            matches!(listing(path), Some(Ok(entries)) if entries.iter().any(|e| e.name == name))
        };
        let pages = match whole.filter(exists) {
            Some(file) => vec![vec![file]],
            None => pages,
        };
        // Those that open, by page, and what's wrong with the rest. The
        // first a name's wildcards match goes on its page, and the others
        // have pages of their own after it.
        let (mut groups, mut problems) = (Vec::new(), Vec::new());
        for names in pages {
            let (mut here, mut others) = (Vec::new(), Vec::new());
            for n in names {
                let (path, name) = crate::paths::split_path(&n);
                // A file or folder of that very name isn't a pattern.
                if !wild(&&n) || exists(&n) {
                    here.push(n);
                    continue;
                }
                let entries = match listing(path) {
                    Some(Ok(entries)) => entries.as_slice(),
                    Some(Err(_)) if path.contains(['*', '?']) => {
                        problems.push("Wildcards go in the file's name, not its folder's.".into());
                        continue;
                    }
                    Some(Err(e)) if crate::prompt::is_pattern(name) => {
                        problems.push(format!("Can't list {path}: {}", e.message));
                        continue;
                    }
                    _ => &[],
                };
                let files = crate::prompt::wild_files(entries, name, &self.folders.here);
                let mut files = files.into_iter().map(|f| format!("{path}{f}"));
                match files.next() {
                    Some(first) => here.push(first),
                    None if name.contains(['*', '?']) => {
                        problems.push(format!("No files match {n}."));
                    }
                    // `[id].tsx` may be a new file's.
                    None => here.push(n.clone()),
                }
                others.extend(files.map(|f| vec![f]));
            }
            groups.push(here);
            groups.extend(others);
        }
        groups.retain(|g| !g.is_empty());
        let problems = problems.join(" ");
        if groups.is_empty() {
            return match problems.is_empty() {
                true => Ok(()),
                false => Err(CommandError::msg(problems)),
            };
        }
        let others = groups.split_off(1);
        let file = |e: &mut Editor, path: &str| e.file_buffer(path, false);
        self.open_visited(groups.remove(0), others, to, "files", file)?;
        if !problems.is_empty() {
            self.message = format!("{problems} {}", self.message).trim_end().into();
        }
        Ok(())
    }

    /// Opens files for `wv` or `wc`, or buffers for `wb` or `wx` (`what`
    /// they are, and `buffer` the one with a name): `here` in windows of the same height,
    /// the first current, in the room the current window has (and with
    /// `new_window`, shared with it), those there isn't room for on a new
    /// page; then each group of `others` on a new page.
    fn open_visited(
        &mut self,
        mut here: Vec<String>,
        mut others: Vec<Vec<String>>,
        to: Where,
        what: &str,
        buffer: fn(&mut Editor, &str) -> BufferId,
    ) -> CommandResult {
        let n = here.len() + others.iter().map(Vec::len).sum::<usize>();
        let kept = usize::from(to == Where::Below);
        let room = |e: &Editor| {
            let rows = e.windows[e.current].height + 1;
            (rows / (e.window_lines + 1))
                .min(e.new_windows_fit(e.current) + 1)
                .saturating_sub(kept)
                .max(1)
        };
        // Pages are made of the windows behind help or the buffer list.
        if !others.is_empty() || here.len() > room(self) {
            self.leave_special();
        }
        let over = here.split_off(room(self).min(here.len()));
        if !over.is_empty() {
            others.insert(0, over);
        }
        let mut shared = vec![self.row_of(self.current)];
        let rows = self.windows[self.current].height + 1;
        let first = match to {
            Where::Here => self.current,
            Where::Below => self.pop_up_window()?,
            Where::Beside => self.split_pane(self.current)?,
        };
        let b = buffer(self, &here[0]);
        self.show_buffer(first, b);
        self.current = first;
        match to {
            Where::Below => shared.push(first),
            Where::Here | Where::Beside => shared[0] = self.row_of(first),
        }
        for path in &here[1..] {
            // Not split from one, as they may be too low to, with all the
            // room they share.
            let w = self.new_window_below(0);
            let b = buffer(self, path);
            self.show_buffer(w, b);
            shared.push(w);
            self.share_rows(&shared, rows);
        }
        self.current = first;
        if n == 1 {
            return Ok(());
        }
        let page_here = self.page;
        let on_new: usize = others.iter().map(Vec::len).sum();
        let max_windows = (self.window_rows() / (self.window_lines + 1)).max(1);
        let mut page = page_here;
        for files in others.iter().flat_map(|g| g.chunks(max_windows)) {
            page = self.next_free_page(page);
            for (i, path) in files.iter().enumerate() {
                let b = buffer(self, path);
                if i == 0 {
                    self.start_page(page, b);
                } else {
                    let w = self.pop_up_window()?;
                    self.show_buffer(w, b);
                }
            }
            self.finish_start_page();
        }
        if page != page_here {
            self.show_page(page_here);
        }
        self.opened_several = true;
        self.message = match self.page_keys() {
            _ if on_new == 0 => format!("Opened {n} {what}."),
            Some(keys) => {
                format!("Opened {n} {what}, {on_new} on new pages; {keys} go through them.")
            }
            None => format!("Opened {n} {what}, {on_new} on new pages."),
        };
        Ok(())
    }

    /// Makes windows the same height, `rows` being theirs with their mode
    /// lines.
    fn share_rows(&mut self, windows: &[WindowId], mut rows: usize) {
        for (i, &w) in windows.iter().enumerate() {
            let size = rows.div_ceil(windows.len() - i).saturating_sub(1).max(1);
            self.windows[w].height = size;
            self.windows[w].squeezed.clear();
            rows = rows.saturating_sub(size + 1);
        }
    }

    /// The answer to `wb` or `wx`: buffers' names, separated as files' are
    /// at `wv`. Each is an existing buffer, or a new empty one.
    pub(crate) fn visit_buffer_answer(&mut self, answer: &str, to: Where) -> CommandResult {
        let mut groups: Vec<Vec<String>> = vec![Vec::new()];
        // A buffer whose name has spaces, commas or quotes is that buffer.
        if self.buffer_named(answer).is_some() {
            groups[0].push(answer.to_string());
        } else {
            for n in crate::prompt::names(answer) {
                if n.page {
                    groups.push(Vec::new());
                }
                if let Some(page) = groups.last_mut()
                    && !n.text.is_empty()
                {
                    page.push(n.text);
                }
            }
        }
        groups.retain(|g| !g.is_empty());
        if groups.is_empty() {
            return Ok(());
        }
        let others = groups.split_off(1);
        let buffer = |e: &mut Editor, name: &str| match e.buffer_named(name) {
            Some(b) => b,
            None => e.add_buffer(Buffer::new(name, None)),
        };
        self.open_visited(groups.remove(0), others, to, "buffers", buffer)
    }
}

/// `wl`: the buffer list, alone on the screen until it's left. The cursor
/// starts on the buffer edited before this one, if there is one.
pub fn list_buffers(e: &mut Editor) -> CommandResult {
    // New (the user's, 2026-12-27): from help, the list takes its place,
    // going back, when it closes, to where help was opened from.
    e.leave_special_named(HELP_NAME);
    if e.special.is_some() {
        return Err(CommandError::msg("Can't enter Buffer list!"));
    }
    let (text, listed) = e.buffer_list_markdown();
    e.listed = listed;
    let b = match e.buffer_named(BUFFER_LIST) {
        Some(b) => {
            e.set_preview_text(b, &text);
            b
        }
        None => e.new_preview(
            BUFFER_LIST.into(),
            crate::preview::Source::Text(text.as_str().into()),
        ),
    };
    e.enter_special(b, BUFFER_LIST)?;
    e.set_dot(0);
    e.set_top(0);
    e.update_previews();
    // The one before may be gone: Zilch's first, once a file is opened.
    let row_of = |b: Option<BufferId>| e.listed.iter().position(|&l| Some(l) == b);
    if let Some(row) = row_of(e.recent.1).or_else(|| row_of(e.recent.0)) {
        let pos = e.preview_line_pos(row + 2);
        e.set_dot(pos);
    }
    Ok(())
}

/// `?`: the help text, alone on the screen until Return.
pub fn help(e: &mut Editor) -> CommandResult {
    // From the buffer list, as the list from help.
    e.leave_special_named(BUFFER_LIST);
    if e.special.is_some() {
        return Err(CommandError::msg("Can't enter Help!"));
    }
    let b = match e.buffer_named(HELP_NAME) {
        Some(b) => b,
        None => e.new_preview(HELP_NAME.into(), crate::preview::Source::Text("".into())),
    };
    // With the keys of the bindings loaded.
    let help = e.help_markdown();
    e.set_preview_text(b, &help);
    e.enter_special(b, HELP_NAME)
}

/// Text that Markdown shows as it is: ASCII punctuation escaped.
fn escape_markdown(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_ascii_punctuation() {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_from_paths() {
        assert_eq!(name_for_path("/a/b/notes.txt"), "notes.txt");
        assert_eq!(name_for_path("c:\\x\\y.rat"), "y.rat");
        assert_eq!(name_for_path("plain"), "plain");
    }
}
