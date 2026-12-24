//! Who gets lines when windows change size (new).
//!
//! Lines move between windows when a mode line moves: dragged, or by `we`
//! and `ws`, or to open a squashed window. The windows on the side it moves
//! into give them: first rows after the end of their files, which aren't
//! owed back, then any it gave them earlier, then lines of text, the nearest
//! window first (dragged up, its own). Those it took lines from on the other
//! side have them back, the nearest first, and the window next to it the
//! rest. So moving it all the way back undoes it, but for blank rows,
//! in the same drag or a later one. A squashed window is one with no lines.
//!
//! Each window keeps a list of [`Squeeze`]s: how many lines each mode line
//! has taken from it, or given it, and which the screen getting smaller
//! took. Closing a window gives what it was given back where it came from,
//! and what it took back to those it took it from; and if it was owed lines
//! it couldn't pay, the window that took them from it owes them instead.

use crate::editor::Editor;
use crate::window::WindowId;
use std::collections::HashMap;

/// Lines a mode line, or the screen, has taken from a window, or if less
/// than nothing, given it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Squeeze {
    pub lines: isize,
    /// The window whose mode line it was (which may be gone, or no window,
    /// `WindowId::default()`); none for the screen getting smaller.
    pub by: Option<WindowId>,
    /// For the order they were taken in.
    pub when: u64,
    /// To make room to split a window in two onto the same buffer (`wh`):
    /// they go back when either half closes, though the other half gets the
    /// rest.
    pub for_split: bool,
}

/// For a copy of a page: the windows that took lines are their copies.
pub(crate) fn rename(squeezed: &mut [Squeeze], copies: &HashMap<WindowId, WindowId>) {
    for by in squeezed.iter_mut().filter_map(|s| s.by.as_mut()) {
        *by = copies.get(by).copied().unwrap_or(*by);
    }
}

/// Which way sizes go: windows' heights, moved by mode lines, or the widths
/// of a window's panes (that of its leftmost), moved by dividers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Axis {
    #[default]
    Rows,
    Columns(WindowId),
}

/// A mode line moving, or a divider.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Move {
    pub axis: Axis,
    pub down: bool,
    pub lines: usize,
    /// Only this window gives lines (`ws`).
    pub only: Option<WindowId>,
    /// This window has them (`we`, or opening one).
    pub to: Option<WindowId>,
    /// The fewest lines those that give are left (a new window leaves 1).
    pub least: usize,
}

impl Editor {
    /// The windows sized that way: those in the stack, or a window's panes.
    pub(crate) fn order_of(&self, ax: Axis) -> Vec<WindowId> {
        match ax {
            Axis::Rows => self.window_order.clone(),
            Axis::Columns(w) => self.panes_of(w),
        }
    }

    /// A window's height, or a pane's width.
    pub(crate) fn size_of(&self, ax: Axis, w: WindowId) -> usize {
        match ax {
            Axis::Rows => self.windows[w].height,
            Axis::Columns(_) => self.windows[w].width,
        }
    }

    fn size_mut(&mut self, ax: Axis, w: WindowId) -> &mut usize {
        match ax {
            Axis::Rows => &mut self.windows[w].height,
            Axis::Columns(_) => &mut self.windows[w].width,
        }
    }

    /// What's been taken from a window's height, or a pane's width.
    pub(crate) fn ledger(&self, ax: Axis, w: WindowId) -> &Vec<Squeeze> {
        match ax {
            Axis::Rows => &self.windows[w].squeezed,
            Axis::Columns(_) => &self.windows[w].narrowed,
        }
    }

    fn ledger_mut(&mut self, ax: Axis, w: WindowId) -> &mut Vec<Squeeze> {
        match ax {
            Axis::Rows => &mut self.windows[w].squeezed,
            Axis::Columns(_) => &mut self.windows[w].narrowed,
        }
    }

    /// Lines `by` has taken from `w`, or given it if less than nothing:
    /// first undoing the last it did the other way, then as a new entry,
    /// one with the last if nothing's happened in between.
    pub(crate) fn note_in(&mut self, ax: Axis, w: WindowId, lines: isize, by: Option<WindowId>) {
        let mut left = lines;
        let squeezed = self.ledger_mut(ax, w);
        for s in squeezed.iter_mut().rev() {
            if left == 0 {
                break;
            }
            if s.by == by && s.lines.signum() == -left.signum() {
                let back = s.lines.abs().min(left.abs()) * left.signum();
                s.lines += back;
                left -= back;
            }
        }
        squeezed.retain(|s| s.lines != 0);
        if left == 0 {
            return;
        }
        let latest = self.squeezes;
        let squeezed = self.ledger_mut(ax, w);
        match squeezed.last_mut() {
            Some(s)
                if s.by == by
                    && s.when == latest
                    && !s.for_split
                    && s.lines.signum() == left.signum() =>
            {
                s.lines += left;
            }
            _ => {
                let when = latest + 1;
                squeezed.push(Squeeze {
                    lines: left,
                    by,
                    when,
                    for_split: false,
                });
                self.squeezes = when;
            }
        }
    }

    /// Takes lines from `w`, to give back when there are some free.
    /// New (notes2, the user's): takes `lines` from `windows` in proportion
    /// to their sizes on `ax`, each keeping one, as the screen shrinks; what
    /// each gives is noted as the screen's, to have back as it grows. Ties
    /// go to the later. What couldn't be taken.
    pub(crate) fn take_in_proportion(
        &mut self,
        ax: Axis,
        windows: &[WindowId],
        lines: usize,
    ) -> usize {
        let sizes: Vec<usize> = windows.iter().map(|&w| *self.size_mut(ax, w)).collect();
        let mut taken = vec![0; windows.len()];
        for _ in 0..lines {
            // The one that's lost least of its size, for its size.
            let mut best: Option<usize> = None;
            for i in (0..windows.len()).rev() {
                let left = sizes[i] - taken[i];
                if left <= 1 {
                    continue;
                }
                let better = best.is_none_or(|b| {
                    let b_left = sizes[b] - taken[b];
                    left * sizes[b] > b_left * sizes[i]
                });
                if better {
                    best = Some(i);
                }
            }
            match best {
                Some(i) => taken[i] += 1,
                None => break,
            }
        }
        for (i, &w) in windows.iter().enumerate() {
            if taken[i] > 0 {
                self.take_in(ax, w, taken[i], None);
            }
        }
        lines - taken.iter().sum::<usize>()
    }

    /// New: gives `lines` to the open ones of `windows` in proportion to
    /// their sizes on `ax`; ties go to the later. Whether there was one.
    pub(crate) fn give_in_proportion(
        &mut self,
        ax: Axis,
        windows: &[WindowId],
        lines: usize,
    ) -> bool {
        let open: Vec<WindowId> = windows
            .iter()
            .copied()
            .filter(|&w| *self.size_mut(ax, w) > 0)
            .collect();
        if open.is_empty() {
            return false;
        }
        let sizes: Vec<usize> = open.iter().map(|&w| *self.size_mut(ax, w)).collect();
        let mut given = vec![0; open.len()];
        for _ in 0..lines {
            // The one that's grown least, for its size.
            let mut best = open.len() - 1;
            for i in (0..open.len()).rev() {
                let (now, b_now) = (sizes[i] + given[i], sizes[best] + given[best]);
                if now * sizes[best] < b_now * sizes[i] {
                    best = i;
                }
            }
            given[best] += 1;
        }
        for (i, &w) in open.iter().enumerate() {
            *self.size_mut(ax, w) += given[i];
        }
        true
    }

    pub(crate) fn take_lines(&mut self, w: WindowId, lines: usize, by: Option<WindowId>) {
        self.take_in(Axis::Rows, w, lines, by);
    }

    pub(crate) fn take_in(&mut self, ax: Axis, w: WindowId, lines: usize, by: Option<WindowId>) {
        *self.size_mut(ax, w) -= lines;
        self.note_in(ax, w, lines as isize, by);
    }

    /// Gives `w` lines, which make up for the last taken from it.
    pub(crate) fn give_lines(&mut self, w: WindowId, lines: usize) {
        self.give_in(Axis::Rows, w, lines);
    }

    pub(crate) fn give_in(&mut self, ax: Axis, w: WindowId, lines: usize) {
        *self.size_mut(ax, w) += lines;
        let mut left = lines as isize;
        let squeezed = self.ledger_mut(ax, w);
        for s in squeezed.iter_mut().rev().filter(|s| s.lines > 0) {
            let back = s.lines.min(left);
            s.lines -= back;
            left -= back;
        }
        squeezed.retain(|s| s.lines != 0);
    }

    /// Gives lines back to those of `windows` that `by` took them from: a
    /// mode line's to the first of `windows` first, the nearest, the
    /// screen's the last taken first. How many are left.
    pub(crate) fn free_lines(
        &mut self,
        lines: usize,
        by: Option<WindowId>,
        windows: &[WindowId],
    ) -> usize {
        self.free_in(Axis::Rows, lines, by, windows)
    }

    pub(crate) fn free_in(
        &mut self,
        ax: Axis,
        mut lines: usize,
        by: Option<WindowId>,
        windows: &[WindowId],
    ) -> usize {
        while lines > 0 {
            let owed = windows.iter().enumerate().flat_map(|(n, &w)| {
                let squeezed = self.ledger(ax, w).iter().enumerate();
                let by_it = squeezed.filter(move |(_, s)| s.by == by && s.lines > 0);
                by_it.map(move |(i, s)| (n, s.when, w, i))
            });
            let first = match by {
                Some(_) => owed.max_by_key(|o| (std::cmp::Reverse(o.0), o.1)),
                None => owed.max_by_key(|o| o.1),
            };
            let Some((_, _, w, i)) = first else {
                break;
            };
            let back = (self.ledger(ax, w)[i].lines as usize).min(lines);
            *self.size_mut(ax, w) += back;
            let squeezed = self.ledger_mut(ax, w);
            squeezed[i].lines -= back as isize;
            if squeezed[i].lines == 0 {
                squeezed.remove(i);
            }
            lines -= back;
        }
        lines
    }

    /// Moves the mode line of the `i`th window of the page: see the top of
    /// this file. How many lines it moved.
    pub(crate) fn move_bar(&mut self, i: usize, m: Move) -> usize {
        let ax = m.axis;
        let order = self.order_of(ax);
        let Some(&bar) = order.get(i) else { return 0 };
        let above: Vec<WindowId> = order[..=i].iter().rev().copied().collect();
        let below: Vec<WindowId> = order[i + 1..].to_vec();
        let (gives, gets) = match m.down {
            true => (below, above),
            false => (above, below),
        };
        let gives: Vec<WindowId> = gives
            .into_iter()
            .filter(|&w| m.only.is_none_or(|o| o == w))
            .collect();
        if gets.is_empty() {
            return 0;
        }
        // How low each may go: the current window keeps a line, the others
        // their `w#` sizes, but a window's own mode line dragged can take it
        // lower, as can `ws`. Panes can all go (`move_divider`), but for
        // their own `#` sizes.
        let floor = |e: &Editor, w: WindowId, text: bool| {
            let own = (w == bar && m.to.is_none()) || m.only == Some(w);
            let set = match ax {
                Axis::Rows => e.windows[w].min_height,
                Axis::Columns(_) => e.windows[w].min_width,
            };
            let min = if own { 0 } else { set.max(m.least) };
            let min = if text { min } else { min.max(1) };
            // With panes, the current one's window.
            min.max(usize::from(ax == Axis::Rows && w == e.row_of(e.current)))
        };
        let mut wanted = m.lines;
        // Rows after the end of their files first, the nearest first (its
        // own window, dragged up, being the nearest): they hide nothing, so
        // they aren't owed, except as much as this mode line gave them.
        for &w in &gives {
            if ax != Axis::Rows {
                break;
            }
            let spare = self.windows[w].height.saturating_sub(floor(self, w, false));
            let taken = spare.min(self.blank_rows(w)).min(wanted);
            let given: usize = self.windows[w]
                .squeezed
                .iter()
                .filter(|s| s.by == Some(bar) && s.lines < 0)
                .map(|s| s.lines.unsigned_abs())
                .sum();
            self.take_lines(w, taken.min(given), Some(bar));
            self.windows[w].height -= taken - taken.min(given);
            wanted -= taken;
        }
        // Then what it gave them, the last first.
        let mut given: Vec<(u64, WindowId, usize)> = gives
            .iter()
            .flat_map(|&w| {
                let squeezed = self.ledger(ax, w).iter();
                let by_it = squeezed.filter(|s| s.by == Some(bar) && s.lines < 0);
                by_it.map(move |s| (s.when, w, s.lines.unsigned_abs()))
            })
            .collect();
        given.sort_by_key(|g| std::cmp::Reverse(g.0));
        for (_, w, lines) in given {
            let keep = floor(self, w, true);
            let taken = lines.min(self.size_of(ax, w).saturating_sub(keep));
            let taken = taken.min(wanted);
            self.take_in(ax, w, taken, Some(bar));
            wanted -= taken;
        }
        // Then lines of text, the nearest first.
        for &w in &gives {
            let spare = self.size_of(ax, w).saturating_sub(floor(self, w, true));
            let taken = spare.min(wanted);
            self.take_in(ax, w, taken, Some(bar));
            wanted -= taken;
        }
        let lines = m.lines - wanted;
        match m.to {
            Some(to) => {
                *self.size_mut(ax, to) += lines;
                self.note_in(ax, to, -(lines as isize), Some(bar));
            }
            None => {
                let left = self.free_in(ax, lines, Some(bar), &gets);
                *self.size_mut(ax, gets[0]) += left;
                self.note_in(ax, gets[0], -(left as isize), Some(bar));
            }
        }
        lines
    }

    /// `w` is closing, with `lines` free, its mode line's among them: what
    /// it was given goes back where it came from, then what it took. If it
    /// was owed lines it can't have back, the window that took them owes
    /// them instead, if they're on its side of that one's mode line. How
    /// many are left.
    pub(crate) fn close_lines(&mut self, w: WindowId, lines: usize) -> usize {
        self.close_in(Axis::Rows, w, lines)
    }

    pub(crate) fn close_in(&mut self, ax: Axis, w: WindowId, mut lines: usize) -> usize {
        let order = self.order_of(ax);
        let index = |x: WindowId| order.iter().position(|&o| o == x).expect("in order");
        let others: Vec<WindowId> = order.iter().copied().filter(|&x| x != w).collect();
        let squeezed = self.ledger(ax, w).clone();
        // As if those mode lines went back: to what they took from the other
        // side, else to the window next to them there.
        for s in squeezed.iter().rev().filter(|s| s.lines < 0) {
            let Some(by) = s.by.filter(|by| others.contains(by)) else {
                continue;
            };
            let j = index(by);
            let below = index(w) > j;
            let order = order.iter().copied();
            let mut side: Vec<WindowId> = match below {
                true => order.take(j + 1).collect(),
                false => order.skip(j + 1).filter(|&x| x != w).collect(),
            };
            if below {
                side.reverse();
            }
            let Some(&next) = side.first() else { continue };
            let most = s.lines.unsigned_abs().min(lines);
            let left = self.free_in(ax, most, Some(by), &side);
            *self.size_mut(ax, next) += left;
            self.note_in(ax, next, -(left as isize), Some(by));
            lines -= most;
        }
        // Then what its own took, the nearest first.
        let at = index(w);
        let mut near = others.clone();
        near.sort_by_key(|&x| {
            let j = index(x);
            (j.abs_diff(at), j < at)
        });
        lines = self.free_in(ax, lines, Some(w), &near);
        let taker = squeezed
            .iter()
            .rev()
            .filter(|s| s.lines > 0)
            .filter_map(|s| s.by)
            .find(|by| others.contains(by));
        let side = |x: WindowId, of: WindowId| index(x) <= index(of);
        let moved: Vec<(WindowId, bool)> = others
            .iter()
            .map(|&x| (x, taker.is_some_and(|t| side(x, t) == side(w, t) && x != t)))
            .collect();
        for (x, move_it) in moved {
            let squeezed = self.ledger_mut(ax, x);
            for s in squeezed.iter_mut().filter(|s| s.by == Some(w)) {
                if move_it && s.lines > 0 {
                    s.by = taker;
                } else {
                    s.lines = 0;
                }
            }
            squeezed.retain(|s| s.lines != 0);
            squeezed.sort_by_key(|s| s.when);
        }
        lines
    }

    /// What was taken from each window since `before`, to split `w`, is as if
    /// it had been taken directly: owed in full, blank rows too, whatever
    /// the mode lines that moved had given it, by `w`'s mode line, or for a
    /// window above, the one above `w`'s, for the half below to give back.
    /// That half's side of it. `halves`: they'll show the same buffer.
    pub(crate) fn owe_for_split(
        &mut self,
        w: WindowId,
        before: Vec<(WindowId, usize, Vec<Squeeze>)>,
        halves: bool,
    ) -> Vec<Squeeze> {
        let at = self.index_of(w);
        let above = at.checked_sub(1).map(|i| self.window_order[i]);
        self.squeezes += 1;
        let when = self.squeezes;
        let mut given = Vec::new();
        for (x, height, squeezed) in before {
            let win = &mut self.windows[x];
            win.squeezed = squeezed;
            let lines = height.saturating_sub(win.height) as isize;
            if x == w || lines == 0 {
                continue;
            }
            let is_above = self.index_of(x) < at;
            let owed = Squeeze {
                lines,
                by: if is_above { above } else { Some(w) },
                when,
                for_split: halves,
            };
            self.windows[x].squeezed.push(owed);
            if is_above {
                given.push(Squeeze {
                    lines: -lines,
                    ..owed
                });
            }
        }
        given
    }

    /// `w` is closing and `heir`, onto the same buffer, will have its lines,
    /// `lines` of them: but if they're two halves the others made room for,
    /// those have back what they gave. How many are left.
    pub(crate) fn repay_split(&mut self, w: WindowId, heir: WindowId, mut lines: usize) -> usize {
        let mut bars = vec![Some(w), Some(heir)];
        for half in [w, heir] {
            let squeezed = &mut self.windows[half].squeezed;
            let given = squeezed.iter().filter(|s| s.for_split && s.lines < 0);
            bars.extend(given.map(|s| s.by));
            squeezed.retain(|s| !(s.for_split && s.lines < 0));
        }
        for x in self.window_order.clone() {
            if x == w || x == heir {
                continue;
            }
            let win = &mut self.windows[x];
            for s in &mut win.squeezed {
                if s.for_split && s.lines > 0 && bars.contains(&s.by) {
                    let back = lines.min(s.lines as usize);
                    s.lines -= back as isize;
                    win.height += back;
                    lines -= back;
                }
            }
            win.squeezed.retain(|s| s.lines != 0);
        }
        lines
    }

    /// Entries from two windows, in the order they were made.
    pub(crate) fn merge_squeezes(&mut self, w: WindowId) {
        let squeezed = &mut self.windows[w].squeezed;
        squeezed.retain(|s| s.lines != 0);
        squeezed.sort_by_key(|s| s.when);
    }

    /// What `w`'s mode line has done is `to`'s, as it's now where `w`'s was
    /// (splitting), or `to` has all `w`'s lines (closing one of two halves).
    pub(crate) fn hand_over(&mut self, w: WindowId, to: WindowId) {
        self.hand_over_in(Axis::Rows, w, to);
    }

    pub(crate) fn hand_over_in(&mut self, ax: Axis, w: WindowId, to: WindowId) {
        for x in self.order_of(ax) {
            let squeezed = self.ledger_mut(ax, x);
            if x == to {
                squeezed.retain(|s| s.by != Some(w));
            } else {
                for s in squeezed.iter_mut().filter(|s| s.by == Some(w)) {
                    s.by = Some(to);
                }
            }
        }
    }

    /// The user has sized `w`: it's as high as it should be, so it isn't
    /// owed any; but what mode lines gave it is still theirs to take back.
    pub(crate) fn sized(&mut self, w: WindowId) {
        self.windows[w].squeezed.retain(|s| s.lines < 0);
    }

    /// The height `w` would have if nothing had been taken from it since the
    /// user last sized it.
    pub(crate) fn own_height(&self, w: WindowId) -> usize {
        let win = &self.windows[w];
        let taken = win.squeezed.iter().filter(|s| s.lines > 0);
        win.height + taken.map(|s| s.lines as usize).sum::<usize>()
    }

    /// Whether it was the screen getting smaller that took a window's last
    /// line.
    pub(crate) fn squashed_by_screen(&self, w: WindowId) -> bool {
        let win = &self.windows[w];
        win.height == 0
            && win
                .squeezed
                .iter()
                .rfind(|s| s.lines > 0)
                .is_some_and(|s| s.by.is_none())
    }

    /// A page restored from a session, saved when the screen had `rows`
    /// rows and now another size. On a smaller one, the highest windows give
    /// up lines, to have them back if it grows. On a larger one, windows the
    /// screen had squeezed have theirs back; but if it's larger than it was
    /// when they had them, they're all made the same height.
    pub(crate) fn fit_to_new_screen(&mut self, rows: u16) {
        let rows = rows as usize;
        let now = self.height as usize;
        if now < rows {
            while self.used_rows() > self.window_rows() {
                let order = self.window_order.iter().copied();
                let highest = order.max_by_key(|&w| self.windows[w].height);
                match highest.filter(|&w| self.windows[w].height > 1) {
                    Some(w) => self.take_lines(w, 1, None),
                    None => break,
                }
            }
        } else {
            let order = self.window_order.iter();
            let squeezes = order.flat_map(|&w| &self.windows[w].squeezed);
            let by_screen = squeezes.filter(|s| s.by.is_none());
            if by_screen.map(|s| s.lines.max(0) as usize).sum::<usize>() < now - rows {
                self.equalize_open_windows();
            }
        }
        self.fit_windows();
    }
}
