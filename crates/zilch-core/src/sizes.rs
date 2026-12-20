//! Who gets lines that are freed (new).
//!
//! Each window has the height the user last gave it, by its own mode line,
//! splitting it, making them all the same, or fitting it. Lines others have
//! taken from it since (another window growing, or the screen getting
//! smaller) are kept as a list of [`Squeeze`]s, so that when a window closes
//! or shrinks, or the screen grows, the lines go first to those that were
//! squeezed, the last first, and only then where the original gives them.
//! Nothing here takes lines from one window to make another as high as it
//! was: it's only about those that are free.

use crate::editor::Editor;
use crate::window::WindowId;
use std::collections::HashMap;

/// Lines taken from a window by another, or by the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Squeeze {
    pub lines: usize,
    /// The window that took them: itself, if its own mode line was dragged to
    /// squash it, which is only for when it's opened again; or another, which
    /// may be gone, or no window
    /// (`WindowId::default()`) if it was to open another; none if the screen
    /// got smaller.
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

    /// Gives lines back to those of `windows` they were taken from: first by
    /// `by`, which is what's freeing them, then by any other unless
    /// `only_by`, the last taken first. How many are left.
    pub(crate) fn free_lines(
        &mut self,
        mut lines: usize,
        by: Option<WindowId>,
        windows: &[WindowId],
        only_by: bool,
    ) -> usize {
        while lines > 0 {
            let squeezes = windows.iter().flat_map(|&w| {
                let squeezed = self.windows[w].squeezed.iter().enumerate();
                let by_others = squeezed.filter(move |(_, s)| s.by != Some(w));
                by_others.map(move |(i, s)| (s.by == by, s.when, w, i))
            });
            let last = squeezes
                .filter(|s| s.0 || !only_by)
                .max_by_key(|s| (s.0, s.1));
            let Some((_, _, w, i)) = last else {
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
