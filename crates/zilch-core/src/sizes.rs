//! Who gets lines that are freed (new).
//!
//! Each window has the height the user last gave it, by its own mode line,
//! splitting it, making them all the same, or fitting it. Lines others have
//! taken from it since (another window growing, or the screen getting
//! smaller) are kept as a list of [`Squeeze`]s, so that when the window that
//! took them closes or shrinks, they go back, the nearest window's first, or
//! when the screen grows, the last taken first. The rest go where the original gives them, whatever else has
//! been squeezed, so that what happens doesn't depend on other windows' past.
//! Closing one of two neighbours onto the same buffer joins them: the other
//! has all the lines, and what it owes.
//! Nothing here takes lines from one window to make another as high as it
//! was: it's only about those that are free.

use crate::editor::Editor;
use crate::window::WindowId;
use std::cmp::Reverse;
use std::collections::HashMap;

/// Lines taken from a window by another, or by the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Squeeze {
    pub lines: usize,
    /// The window that took them: itself, if its own mode line was dragged to
    /// squash it or to push those above it, which is only for when it's opened
    /// again or the mode line's dragged back; or another, which
    /// may be gone, or no window
    /// (`WindowId::default()`); none if the screen got smaller.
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

impl Editor {
    /// Takes lines from `w`, to give back when there are some free.
    pub(crate) fn take_lines(&mut self, w: WindowId, lines: usize, by: Option<WindowId>) {
        if lines == 0 {
            return;
        }
        let win = &mut self.windows[w];
        win.height -= lines;
        match win.squeezed.last_mut() {
            Some(s) if s.by == by && s.when == self.squeezes => s.lines += lines,
            _ => {
                self.squeezes += 1;
                let when = self.squeezes;
                win.squeezed.push(Squeeze { lines, by, when });
            }
        }
    }

    /// Gives `w` lines, which make up for the last taken from it.
    pub(crate) fn give_lines(&mut self, w: WindowId, lines: usize) {
        let win = &mut self.windows[w];
        win.height += lines;
        let mut left = lines;
        while let Some(s) = win.squeezed.last_mut() {
            if s.lines > left {
                s.lines -= left;
                break;
            }
            left -= s.lines;
            win.squeezed.pop();
        }
    }

    /// Gives lines back to those of `windows` that `by` took them from, in
    /// that order (the nearest first), so that what opens is next to the mode
    /// line that's moved; or if it was the screen, the last taken first. How
    /// many are left.
    pub(crate) fn free_lines(
        &mut self,
        mut lines: usize,
        by: Option<WindowId>,
        windows: &[WindowId],
    ) -> usize {
        while lines > 0 {
            let squeezes = windows.iter().enumerate().flat_map(|(n, &w)| {
                let squeezed = self.windows[w].squeezed.iter().enumerate();
                let by_it = squeezed.filter(move |(_, s)| s.by == by && s.by != Some(w));
                let place = by.map(|_| Reverse(n));
                by_it.map(move |(i, s)| ((place, s.when), w, i))
            });
            let Some((_, w, i)) = squeezes.max_by_key(|s| s.0) else {
                break;
            };
            let win = &mut self.windows[w];
            let back = win.squeezed[i].lines.min(lines);
            win.height += back;
            lines -= back;
            win.squeezed[i].lines -= back;
            if win.squeezed[i].lines == 0 {
                win.squeezed.remove(i);
            }
        }
        lines
    }

    /// How many lines `w` lost to its own mode line, dragged up as far as it
    /// goes; none left, if it has them back, but those above that were pushed
    /// next haven't.
    pub(crate) fn squeezed_itself(&self, w: WindowId) -> Option<usize> {
        let squeezed = self.windows[w].squeezed.iter();
        let by_it = squeezed.filter(|s| s.by == Some(w)).map(|s| s.lines);
        by_it.reduce(|a, b| a + b)
    }

    /// Gives `w` back as many of `lines` as it lost that way. How many.
    pub(crate) fn give_back_to_itself(&mut self, w: WindowId, lines: usize) -> usize {
        let win = &mut self.windows[w];
        let mut left = lines;
        for s in win.squeezed.iter_mut().filter(|s| s.by == Some(w)) {
            let back = s.lines.min(left);
            s.lines -= back;
            left -= back;
        }
        win.height += lines - left;
        lines - left
    }

    /// What `w` has taken from the page's other windows since `when` is
    /// `to`'s now.
    pub(crate) fn hand_over(&mut self, w: WindowId, to: WindowId, when: u64) {
        for x in self.window_order.clone() {
            let squeezed = &mut self.windows[x].squeezed;
            let taken = |s: &Squeeze| s.by == Some(w) && s.when > when;
            if x == to {
                squeezed.retain(|s| !taken(s));
            } else if x != w {
                for s in squeezed.iter_mut().filter(|s| taken(s)) {
                    s.by = Some(to);
                }
            }
        }
    }

    /// The user has sized `w`: it's as high as it should be.
    pub(crate) fn sized(&mut self, w: WindowId) {
        self.windows[w].squeezed.clear();
    }

    /// The height `w` would have if nothing had been taken from it since the
    /// user last sized it.
    pub(crate) fn own_height(&self, w: WindowId) -> usize {
        let win = &self.windows[w];
        win.height + win.squeezed.iter().map(|s| s.lines).sum::<usize>()
    }

    /// Whether it was the screen getting smaller that took a window's last
    /// line.
    pub(crate) fn squashed_by_screen(&self, w: WindowId) -> bool {
        let win = &self.windows[w];
        win.height == 0 && win.squeezed.last().is_some_and(|s| s.by.is_none())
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
            if by_screen.map(|s| s.lines).sum::<usize>() < now - rows {
                self.equalize_open_windows();
            }
        }
        self.fit_windows();
    }
}
