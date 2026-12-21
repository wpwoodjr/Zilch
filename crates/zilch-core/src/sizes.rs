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
}

/// For a copy of a page: the windows that took lines are their copies.
pub(crate) fn rename(squeezed: &mut [Squeeze], copies: &HashMap<WindowId, WindowId>) {
    for by in squeezed.iter_mut().filter_map(|s| s.by.as_mut()) {
        *by = copies.get(by).copied().unwrap_or(*by);
    }
}

/// A mode line moving.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Move {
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
    /// Lines `by` has taken from `w`, or given it if less than nothing:
    /// first undoing the last it did the other way, then as a new entry,
    /// one with the last if nothing's happened in between.
    fn note(&mut self, w: WindowId, lines: isize, by: Option<WindowId>) {
        let mut left = lines;
        let squeezed = &mut self.windows[w].squeezed;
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
        match squeezed.last_mut() {
            Some(s) if s.by == by && s.when == latest && s.lines.signum() == left.signum() => {
                s.lines += left;
            }
            _ => {
                self.squeezes += 1;
                let when = self.squeezes;
                squeezed.push(Squeeze {
                    lines: left,
                    by,
                    when,
                });
            }
        }
    }

    /// Takes lines from `w`, to give back when there are some free.
    pub(crate) fn take_lines(&mut self, w: WindowId, lines: usize, by: Option<WindowId>) {
        self.windows[w].height -= lines;
        self.note(w, lines as isize, by);
    }

    /// Gives `w` lines, which make up for the last taken from it.
    pub(crate) fn give_lines(&mut self, w: WindowId, lines: usize) {
        self.windows[w].height += lines;
        let mut left = lines as isize;
        let squeezed = &mut self.windows[w].squeezed;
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
        mut lines: usize,
        by: Option<WindowId>,
        windows: &[WindowId],
    ) -> usize {
        while lines > 0 {
            let owed = windows.iter().enumerate().flat_map(|(n, &w)| {
                let squeezed = self.windows[w].squeezed.iter().enumerate();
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
            let win = &mut self.windows[w];
            let back = (win.squeezed[i].lines as usize).min(lines);
            win.height += back;
            win.squeezed[i].lines -= back as isize;
            if win.squeezed[i].lines == 0 {
                win.squeezed.remove(i);
            }
            lines -= back;
        }
        lines
    }

    /// Moves the mode line of the `i`th window of the page: see the top of
    /// this file. How many lines it moved.
    pub(crate) fn move_bar(&mut self, i: usize, m: Move) -> usize {
        let order = self.window_order.clone();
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
        // lower, as can `ws`.
        let floor = |e: &Editor, w: WindowId, text: bool| {
            let win = &e.windows[w];
            let own = (w == bar && m.to.is_none()) || m.only == Some(w);
            let min = if own { 0 } else { win.min_height.max(m.least) };
            let min = if text { min } else { min.max(1) };
            min.max(usize::from(w == e.current))
        };
        let mut wanted = m.lines;
        // Rows after the end of their files first, the nearest first (its
        // own window, dragged up, being the nearest): they hide nothing, so
        // they aren't owed, except as much as this mode line gave them.
        for &w in &gives {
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
                let squeezed = self.windows[w].squeezed.iter();
                let by_it = squeezed.filter(|s| s.by == Some(bar) && s.lines < 0);
                by_it.map(move |s| (s.when, w, s.lines.unsigned_abs()))
            })
            .collect();
        given.sort_by_key(|g| std::cmp::Reverse(g.0));
        for (_, w, lines) in given {
            let keep = floor(self, w, true);
            let taken = lines.min(self.windows[w].height.saturating_sub(keep));
            let taken = taken.min(wanted);
            self.take_lines(w, taken, Some(bar));
            wanted -= taken;
        }
        // Then lines of text, the nearest first.
        for &w in &gives {
            let spare = self.windows[w].height.saturating_sub(floor(self, w, true));
            let taken = spare.min(wanted);
            self.take_lines(w, taken, Some(bar));
            wanted -= taken;
        }
        let lines = m.lines - wanted;
        match m.to {
            Some(to) => {
                self.windows[to].height += lines;
                self.note(to, -(lines as isize), Some(bar));
            }
            None => {
                let left = self.free_lines(lines, Some(bar), &gets);
                self.windows[gets[0]].height += left;
                self.note(gets[0], -(left as isize), Some(bar));
            }
        }
        lines
    }

    /// `w` is closing, with `lines` free, its mode line's among them: what
    /// it was given goes back where it came from, then what it took. If it
    /// was owed lines it can't have back, the window that took them owes
    /// them instead, if they're on its side of that one's mode line. How
    /// many are left.
    pub(crate) fn close_lines(&mut self, w: WindowId, mut lines: usize) -> usize {
        let others: Vec<WindowId> = self
            .window_order
            .iter()
            .copied()
            .filter(|&x| x != w)
            .collect();
        let squeezed = self.windows[w].squeezed.clone();
        // As if those mode lines went back: to what they took from the other
        // side, else to the window next to them there.
        for s in squeezed.iter().rev().filter(|s| s.lines < 0) {
            let Some(by) = s.by.filter(|by| others.contains(by)) else {
                continue;
            };
            let j = self.index_of(by);
            let below = self.index_of(w) > j;
            let order = self.window_order.iter().copied();
            let mut side: Vec<WindowId> = match below {
                true => order.take(j + 1).collect(),
                false => order.skip(j + 1).filter(|&x| x != w).collect(),
            };
            if below {
                side.reverse();
            }
            let Some(&next) = side.first() else { continue };
            let most = s.lines.unsigned_abs().min(lines);
            let left = self.free_lines(most, Some(by), &side);
            self.windows[next].height += left;
            self.note(next, -(left as isize), Some(by));
            lines -= most;
        }
        // Then what its own took, the nearest first.
        let at = self.index_of(w);
        let mut near = others.clone();
        near.sort_by_key(|&x| {
            let j = self.index_of(x);
            (j.abs_diff(at), j < at)
        });
        lines = self.free_lines(lines, Some(w), &near);
        let taker = squeezed
            .iter()
            .rev()
            .filter(|s| s.lines > 0)
            .filter_map(|s| s.by)
            .find(|by| others.contains(by));
        let index = |x: WindowId| self.index_of(x);
        let side = |x: WindowId, of: WindowId| index(x) <= index(of);
        let moved: Vec<(WindowId, bool)> = others
            .iter()
            .map(|&x| (x, taker.is_some_and(|t| side(x, t) == side(w, t) && x != t)))
            .collect();
        for (x, move_it) in moved {
            let mut squeezed = std::mem::take(&mut self.windows[x].squeezed);
            for s in squeezed.iter_mut().filter(|s| s.by == Some(w)) {
                if move_it && s.lines > 0 {
                    s.by = taker;
                } else {
                    s.lines = 0;
                }
            }
            self.windows[x].squeezed = squeezed;
            self.merge_squeezes(x);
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
        for x in self.window_order.clone() {
            let squeezed = &mut self.windows[x].squeezed;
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
