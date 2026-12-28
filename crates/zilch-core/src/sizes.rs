//! Who gets lines when windows change size (new).
//!
//! Lines move between windows when a mode line moves: dragged, or by `we`
//! and `ws`, or to open a squashed window. The windows on the side it moves
//! into give them: first rows after the end of their files, which hide
//! nothing, then lines of text, the nearest window first (dragged up, its
//! own). The window on the other side, the one it moves away from, has them
//! all, opening if it's squashed. A squashed window is one with no lines.
//!
//! Each window remembers its height when it was last open
//! (`Window::last_height`, noted after every key, but not until a drag is let
//! go), and opens to that again. Until a drag is let go, each step of it
//! starts from the sizes at the press, so dragging back undoes it.
//!
//! The screen getting smaller takes lines from every window in proportion,
//! and notes them as [`Squeeze`]s, to give them back as it grows.
//!
//! Until 2026-12-28 each window kept what every mode line had taken from it
//! or given it, and lines went back where they came from; the user found it
//! too hard to follow, as a mode line dragged back could open windows far
//! from it rather than the one next to it.

use crate::editor::Editor;
use crate::window::WindowId;

/// Lines the screen getting smaller has taken from a window, to have back as
/// it grows; saved in sessions as they are.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Squeeze {
    pub lines: usize,
    /// For the order they were taken in.
    pub when: u64,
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

    /// What the screen has taken from a window's height, or a pane's width.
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

    /// Takes lines from `w` for the screen getting smaller, to give back as
    /// it grows: one entry with the last if nothing's happened in between.
    pub(crate) fn take_in(&mut self, ax: Axis, w: WindowId, lines: usize) {
        if lines == 0 {
            return;
        }
        *self.size_mut(ax, w) -= lines;
        let latest = self.squeezes;
        let squeezed = self.ledger_mut(ax, w);
        match squeezed.last_mut() {
            Some(s) if s.when == latest => s.lines += lines,
            _ => {
                squeezed.push(Squeeze {
                    lines,
                    when: latest + 1,
                });
                self.squeezes = latest + 1;
            }
        }
    }

    pub(crate) fn take_lines(&mut self, w: WindowId, lines: usize) {
        self.take_in(Axis::Rows, w, lines);
    }

    /// New (notes2, the user's): takes `lines` from `windows` in proportion
    /// to their sizes on `ax`, each keeping one, as the screen shrinks; what
    /// each gives is noted, to have back as it grows. Ties go to the later.
    /// What couldn't be taken.
    pub(crate) fn take_in_proportion(
        &mut self,
        ax: Axis,
        windows: &[WindowId],
        lines: usize,
    ) -> usize {
        let sizes: Vec<usize> = windows.iter().map(|&w| self.size_of(ax, w)).collect();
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
            self.take_in(ax, w, taken[i]);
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
            .filter(|&w| self.size_of(ax, w) > 0)
            .collect();
        if open.is_empty() {
            return false;
        }
        let sizes: Vec<usize> = open.iter().map(|&w| self.size_of(ax, w)).collect();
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

    /// The screen growing: those of `windows` it took lines from have them
    /// back, the last taken first. How many are left.
    pub(crate) fn free_lines(&mut self, lines: usize, windows: &[WindowId]) -> usize {
        self.free_in(Axis::Rows, lines, windows)
    }

    pub(crate) fn free_in(&mut self, ax: Axis, mut lines: usize, windows: &[WindowId]) -> usize {
        while lines > 0 {
            let owed = windows.iter().flat_map(|&w| {
                let squeezed = self.ledger(ax, w).iter().enumerate();
                squeezed.map(move |(i, s)| (s.when, w, i))
            });
            let Some((_, w, i)) = owed.max_by_key(|o| o.0) else {
                break;
            };
            let back = self.ledger(ax, w)[i].lines.min(lines);
            *self.size_mut(ax, w) += back;
            let squeezed = self.ledger_mut(ax, w);
            squeezed[i].lines -= back;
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
        let Some(&next) = gets.first() else { return 0 };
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
        // own window, dragged up, being the nearest): they hide nothing.
        for &w in &gives {
            if ax != Axis::Rows {
                break;
            }
            let spare = self.windows[w].height.saturating_sub(floor(self, w, false));
            let taken = spare.min(self.blank_rows(w)).min(wanted);
            self.windows[w].height -= taken;
            wanted -= taken;
        }
        // Then lines of text, the nearest first.
        for &w in &gives {
            let spare = self.size_of(ax, w).saturating_sub(floor(self, w, true));
            let taken = spare.min(wanted);
            *self.size_mut(ax, w) -= taken;
            wanted -= taken;
        }
        let lines = m.lines - wanted;
        *self.size_mut(ax, m.to.unwrap_or(next)) += lines;
        lines
    }

    /// The user has sized `w` (`wf`, splitting): it's as high as it should
    /// be, so the screen growing doesn't give it lines back.
    pub(crate) fn sized(&mut self, w: WindowId) {
        self.windows[w].squeezed.clear();
    }

    /// Notes each open window's height, and each open pane's width, as the
    /// one to open to if it's squashed later; after every key, but not while
    /// a mode line or divider is being dragged, nor at one line or column,
    /// as that's often a window on its way to being squashed, kept a line as
    /// it's current (the user's, 2026-12-28).
    pub(crate) fn note_open_sizes(&mut self) {
        if self.dragging_a_bar() || self.sizing_run.is_some() {
            return;
        }
        for lead in self.window_order.clone() {
            let height = self.windows[lead].height;
            if height > 1 {
                self.windows[lead].last_height = height;
            }
            for p in self.panes_of(lead) {
                let win = &mut self.windows[p];
                if win.width > 1 {
                    win.last_width = win.width;
                }
            }
        }
    }

    /// A command about to run: `we`, `ws`, `pe` and `ps` one after another
    /// (a count's repeats among them) are one run, as a drag is, so heights
    /// on the way, such as a pushed window's last lines, aren't noted; any
    /// other command, or a press of a mouse button, ends it (the user's,
    /// 2026-12-28).
    pub(crate) fn note_sizing_run(&mut self, command: &str) {
        let current = self.current;
        match command {
            "enlarge_window" | "enlarge_pane" => {
                self.sizing_run.get_or_insert(None);
            }
            "shrink_window" => self.sizing_run = Some(Some((Axis::Rows, self.row_of(current)))),
            "shrink_pane" => {
                let lead = self.row_of(current);
                self.sizing_run = Some(Some((Axis::Columns(lead), current)));
            }
            _ => self.end_sizing_run(),
        }
    }

    /// The end of a run of `we`, `ws`, `pe` and `ps`: the sizes are noted,
    /// and that of the window or pane `ws` or `ps` shrank even at one line or
    /// column, as the user chose it.
    pub(crate) fn end_sizing_run(&mut self) {
        let Some(shrunk) = self.sizing_run.take() else {
            return;
        };
        self.note_open_sizes();
        if let Some((ax, w)) = shrunk
            && self.windows.contains_key(w)
        {
            let size = self.size_of(ax, w);
            let win = &mut self.windows[w];
            match ax {
                Axis::Rows if size > 0 => win.last_height = size,
                Axis::Columns(_) if size > 0 => win.last_width = size,
                _ => {}
            }
        }
    }

    /// The height a squashed window opens to.
    pub(crate) fn open_height(&self, w: WindowId) -> usize {
        self.windows[w].last_height.max(1)
    }

    /// Whether a squashed window has lines to come back as the screen grows.
    pub(crate) fn squashed_by_screen(&self, w: WindowId) -> bool {
        let win = &self.windows[w];
        win.height == 0 && !win.squeezed.is_empty()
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
                    Some(w) => self.take_lines(w, 1),
                    None => break,
                }
            }
        } else {
            let order = self.window_order.iter();
            let squeezes = order.flat_map(|&w| &self.windows[w].squeezed);
            if squeezes.map(|s| s.lines).sum::<usize>() < now - rows {
                self.equalize_open_windows();
            }
        }
        self.fit_windows();
    }
}
