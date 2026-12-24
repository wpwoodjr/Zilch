//! Panes (new; the original had none): a window split side by side, each
//! showing a buffer or a preview, sharing its height and its mode line, divided by a column of `│`, which belongs to the pane on its left
//! as a mode line belongs to the window above it.
//!
//! In the stack of windows (`Editor::window_order`) a window is its
//! leftmost pane; the others are listed with it (`Window::panes`) and have
//! its height. Dividers move as mode lines do (sizes.rs), but blank columns
//! don't go first.

use crate::commands::{CommandError, CommandResult};
use crate::editor::Editor;
use crate::sizes::{Axis, Move};
use crate::window::WindowId;

/// The fewest columns each half of a split pane gets, and the other panes are
/// left when they make room for it.
pub const PANE_COLUMNS: usize = 20;

impl Editor {
    /// The leftmost pane of the window `w` is a pane of (itself, if it's
    /// that).
    pub(crate) fn row_of(&self, w: WindowId) -> WindowId {
        if self.window_order.contains(&w) {
            return w;
        }
        self.window_order
            .iter()
            .copied()
            .find(|&l| self.windows[l].panes.contains(&w))
            .unwrap_or(w)
    }

    /// The panes of the window `w` is a pane of, left to right.
    pub(crate) fn panes_of(&self, w: WindowId) -> Vec<WindowId> {
        let lead = self.row_of(w);
        std::iter::once(lead)
            .chain(self.windows[lead].panes.iter().copied())
            .collect()
    }

    /// Every window on the screen, each window's panes left to right.
    pub(crate) fn all_windows(&self) -> Vec<WindowId> {
        let rows = self.window_order.iter();
        rows.flat_map(|&w| self.panes_of(w)).collect()
    }

    /// The screen column a pane starts at.
    pub(crate) fn pane_left(&self, w: WindowId) -> usize {
        let mut x = 0;
        for p in self.panes_of(w) {
            if p == w {
                break;
            }
            x += self.windows[p].width + 1;
        }
        x
    }

    /// Panes have their window's height.
    pub(crate) fn sync_panes(&mut self) {
        for lead in self.window_order.clone() {
            let height = self.windows[lead].height;
            for p in self.windows[lead].panes.clone() {
                self.windows[p].height = height;
            }
        }
        let row = self.row_of(self.current);
        if !self.windows[row].panes.is_empty() {
            self.windows[row].last_pane = Some(self.current);
        }
    }

    /// Each window's panes fill the screen's width: on a narrower one, the
    /// rightmost give up columns first, to have them back when it widens.
    pub(crate) fn fit_panes(&mut self) {
        let width = self.width as usize;
        for lead in self.window_order.clone() {
            let panes = self.panes_of(lead);
            if panes.len() == 1 {
                let win = &mut self.windows[lead];
                win.width = width;
                win.narrowed.clear();
                continue;
            }
            let ax = Axis::Columns(lead);
            let used = |e: &Editor| -> usize {
                panes.iter().map(|&p| e.windows[p].width).sum::<usize>() + panes.len() - 1
            };
            // New: in proportion to their widths first, as windows.
            let over = used(self).saturating_sub(width);
            if over > 0 {
                self.take_in_proportion(ax, &panes, over);
            }
            while used(self) > width {
                let last = |e: &Editor, one: bool| {
                    panes.iter().rev().copied().find(|&p| {
                        let w = e.windows[p].width;
                        w > 1 || (one && w == 1 && p != e.current)
                    })
                };
                match last(self, false).or_else(|| last(self, true)) {
                    Some(p) => self.take_in(ax, p, 1, None),
                    None => break,
                }
            }
            let spare = width.saturating_sub(used(self));
            let spare = self.free_in(ax, spare, None, &panes);
            if spare > 0 && !self.give_in_proportion(ax, &panes, spare) {
                let p = panes[panes.len() - 1];
                self.windows[p].width += spare;
            }
        }
    }

    /// Whether there's room to split pane `w`: `min_pane_columns` for each
    /// half, with what the window's other panes can spare above that.
    pub(crate) fn pane_splits(&self, w: WindowId) -> bool {
        let least = self.min_pane_columns.max(1);
        let others = self.panes_of(w).into_iter().filter(|&p| p != w);
        let spare: usize = others
            .map(|p| self.windows[p].width.saturating_sub(least))
            .sum();
        self.windows[w].width + spare > least * 2
    }

    /// Columns for pane `w` to be split, `p` being the new one: from the
    /// other panes, the nearest first, those on the right before those on
    /// the left, as a window's lines come from below first. They're `p`'s
    /// to give back when it closes.
    fn widen_to_split(&mut self, w: WindowId, p: WindowId) {
        let least = self.min_pane_columns.max(1);
        let ax = Axis::Columns(self.row_of(w));
        let panes = self.panes_of(w);
        let i = panes.iter().position(|&x| x == w).expect("a pane");
        // What moves is the divider on that side: `p`'s, or the one before
        // `w`.
        let right = panes[i + 1..].iter().map(|&x| (x, p));
        let left = panes[..i].iter().rev().map(|&x| (x, panes[i - 1]));
        for (x, by) in right.chain(left) {
            let short = (least * 2 + 1).saturating_sub(self.windows[w].width);
            let taken = short.min(self.windows[x].width.saturating_sub(least));
            if taken > 0 {
                self.take_in(ax, x, taken, Some(by));
                self.windows[w].width += taken;
                if by != p {
                    self.note_in(ax, p, -(taken as isize), Some(by));
                }
            }
        }
    }

    /// Splits pane `w` in two, the same buffer at the same top line in
    /// both, the new one on the right, which becomes current. If it's too
    /// narrow, the others make room.
    pub(crate) fn split_pane(&mut self, w: WindowId) -> Result<WindowId, CommandError> {
        if !self.pane_splits(w) {
            return Err(CommandError::msg("Can't split pane!"));
        }
        let lead = self.row_of(w);
        let b = self.windows[w].buffer;
        let p = self.new_window(b, self.windows[lead].height);
        // At the same place: a new window starts where another shows it.
        let (dot, top) = {
            let buffer = &self.buffers[b];
            let win = &self.windows[w];
            (buffer.pos(win.dot), buffer.pos(win.top))
        };
        let buffer = &mut self.buffers[b];
        let (pd, pt) = (self.windows[p].dot, self.windows[p].top);
        buffer.set_pos(pd, dot);
        buffer.set_pos(pt, top);
        self.widen_to_split(w, p);
        let width = self.windows[w].width;
        let left = width / 2;
        self.windows[w].width = left;
        self.windows[p].width = width - left - 1;
        self.windows[w].narrowed.clear();
        let panes = &mut self.windows[lead].panes;
        let at = panes.iter().position(|&x| x == w).map_or(0, |i| i + 1);
        panes.insert(at, p);
        // Its divider is where `w`'s was.
        self.hand_over_in(Axis::Columns(lead), w, p);
        self.windows[p].placed = self.windows[w].placed;
        self.windows[p].placed_columns = self.windows[w].placed_columns;
        self.current = p;
        self.windows[lead].last_pane = Some(p);
        Ok(p)
    }

    /// Closes pane `w`, or its window if it's the only one in it.
    pub(crate) fn close_pane_or_window(&mut self, w: WindowId) -> CommandResult {
        if self.panes_of(w).len() > 1 {
            self.close_pane(w);
            Ok(())
        } else {
            self.delete_window(w)
        }
    }

    /// Closes pane `w`: its columns go back where they came from, and the
    /// rest to the pane on its left, or right if it's the leftmost. The
    /// leftmost closing, the next takes its place in the stack of windows.
    pub(crate) fn close_pane(&mut self, w: WindowId) {
        let lead = self.row_of(w);
        let panes = self.panes_of(lead);
        if panes.len() < 2 {
            return;
        }
        let i = panes.iter().position(|&x| x == w).expect("a pane");
        let heir = if i == 0 { panes[1] } else { panes[i - 1] };
        let ax = Axis::Columns(lead);
        let width = self.windows[w].width + 1;
        let left = self.close_in(ax, w, width);
        self.windows[heir].width += left;
        if w == lead {
            // The next pane is the window now.
            let rest: Vec<WindowId> = panes[2..].to_vec();
            let win = &mut self.windows[lead];
            let (height, squeezed, min_height) = (
                win.height,
                std::mem::take(&mut win.squeezed),
                win.min_height,
            );
            let next = &mut self.windows[heir];
            (next.height, next.squeezed, next.min_height) = (height, squeezed, min_height);
            next.panes = rest;
            let at = self.index_of(lead);
            self.window_order[at] = heir;
            // Its mode line is the next's now.
            for x in self.window_order.clone() {
                for s in &mut self.windows[x].squeezed {
                    if s.by == Some(lead) {
                        s.by = Some(heir);
                    }
                }
            }
            if let Some(f) = &mut self.filled {
                f.rename(&[(lead, heir)].into_iter().collect());
            }
            self.windows[lead].panes.clear();
            self.detach(lead);
            self.windows.remove(lead);
        } else {
            self.windows[lead].panes.retain(|&x| x != w);
            self.detach(w);
            self.windows.remove(w);
        }
        let new_lead = self.row_of(heir);
        if self.panes_of(new_lead).len() == 1 {
            self.windows[new_lead].narrowed.clear();
            self.windows[new_lead].last_pane = None;
        }
        if self.current == w {
            self.current = heir;
        }
        if self.windows[new_lead].last_pane == Some(w) {
            self.windows[new_lead].last_pane = Some(heir);
        }
        self.fit_panes();
    }

    /// Opens pane `w` if it's squashed, taking its columns back from the
    /// dividers that took them, else from its neighbours.
    pub(crate) fn open_pane(&mut self, w: WindowId) {
        if self.windows[w].width > 0 {
            return;
        }
        let lead = self.row_of(w);
        let ax = Axis::Columns(lead);
        let want = self
            .ledger(ax, w)
            .iter()
            .filter(|s| s.lines > 0)
            .map(|s| s.lines as usize)
            .sum::<usize>()
            .max(1);
        let panes = self.panes_of(lead);
        let i = panes.iter().position(|&x| x == w).expect("a pane");
        for s in self
            .ledger(ax, w)
            .clone()
            .iter()
            .rev()
            .filter(|s| s.lines > 0)
        {
            let Some(by) = s.by.filter(|by| panes.contains(by)) else {
                continue;
            };
            let wanted = want.saturating_sub(self.windows[w].width);
            let j = panes.iter().position(|&x| x == by).expect("a pane");
            let m = Move {
                axis: ax,
                down: i <= j,
                lines: wanted.min(s.lines as usize),
                to: Some(w),
                ..Move::default()
            };
            self.move_bar(j, m);
        }
        for least in [1, 0] {
            for (j, right) in [(i.wrapping_sub(1), false), (i, true)] {
                let wanted = want.saturating_sub(self.windows[w].width);
                if wanted > 0 && j < panes.len() {
                    let m = Move {
                        axis: ax,
                        down: right,
                        lines: wanted,
                        to: Some(w),
                        least,
                        ..Move::default()
                    };
                    self.move_bar(j, m);
                }
            }
        }
    }

    /// Moves the divider after pane `w` to screen column `col`, as far as
    /// the panes that way can give columns.
    pub(crate) fn move_divider(&mut self, w: WindowId, col: usize) {
        let lead = self.row_of(w);
        let panes = self.panes_of(lead);
        let Some(i) = panes.iter().position(|&x| x == w) else {
            return;
        };
        if i + 1 >= panes.len() {
            return;
        }
        let at = self.pane_left(w) + self.windows[w].width;
        if col == at {
            return;
        }
        let m = Move {
            axis: Axis::Columns(lead),
            down: col > at,
            lines: col.abs_diff(at),
            ..Move::default()
        };
        self.move_bar(i, m);
        // The current pane squashed, the one across the divider is current,
        // which has its columns.
        if self.windows[self.current].width == 0 && panes.contains(&self.current) {
            self.seal_groups();
            self.current = if col > at { panes[i] } else { panes[i + 1] };
        }
    }

    /// The pane under screen column `col` of a window, and whether it's on
    /// the divider after it.
    pub(crate) fn pane_at(&self, lead: WindowId, col: usize) -> (WindowId, bool) {
        let panes = self.panes_of(lead);
        let mut x = 0;
        for (n, &p) in panes.iter().enumerate() {
            let w = self.windows[p].width;
            if col < x + w || n + 1 == panes.len() {
                return (p, false);
            }
            if col == x + w {
                return (p, true);
            }
            x += w + 1;
        }
        (lead, false)
    }
}

/// `split_pane`: splits the current pane in two, side by side.
pub fn split_pane(e: &mut Editor) -> CommandResult {
    e.seal_groups();
    // From the mouse, the current pane of the window it's on.
    let pane = match e.pointer.and_then(|p| p.window) {
        Some(w) => e.current_pane_of(w),
        None => e.current,
    };
    e.split_pane(pane).map(|_| ())
}

/// `delete_window` (`wd`): the current pane, or the window if it has only
/// one.
pub fn close_pane(e: &mut Editor) -> CommandResult {
    e.seal_groups();
    e.close_pane_or_window(e.current)
}

/// New: `delete_other_panes`, all but the current pane of its window.
pub fn delete_other_panes(e: &mut Editor) -> CommandResult {
    let panes = e.panes_of(e.current);
    if panes.len() < 2 {
        return Err(CommandError::msg("No other pane!"));
    }
    e.seal_groups();
    let current = e.current;
    for p in panes.into_iter().filter(|&p| p != current) {
        e.close_pane(p);
    }
    Ok(())
}

/// `next_pane` and `previous_pane`: the pane to the right, or left, round
/// to the first, or last.
pub fn next_pane(e: &mut Editor) -> CommandResult {
    step_pane(e, true)
}

pub fn previous_pane(e: &mut Editor) -> CommandResult {
    step_pane(e, false)
}

fn step_pane(e: &mut Editor, right: bool) -> CommandResult {
    let panes = e.panes_of(e.current);
    if panes.len() < 2 {
        return Err(CommandError::msg("No other pane!"));
    }
    let i = panes.iter().position(|&x| x == e.current).unwrap_or(0);
    let n = panes.len();
    let j = if right { (i + 1) % n } else { (i + n - 1) % n };
    e.seal_groups();
    e.current = panes[j];
    Ok(())
}

impl Editor {
    /// `n` more columns for pane `w`, as if the divider after it were
    /// dragged right, then the one before it left, if those that way can't
    /// spare enough: first what it gave them, then the nearest, squashing
    /// them if they must, but for their `#` widths. How many it had.
    pub(crate) fn enlarge_pane(&mut self, w: WindowId, n: usize) -> usize {
        let lead = self.row_of(w);
        let panes = self.panes_of(lead);
        let Some(i) = panes.iter().position(|&x| x == w) else {
            return 0;
        };
        let m = Move {
            axis: Axis::Columns(lead),
            lines: n,
            to: Some(w),
            ..Move::default()
        };
        let mut got = 0;
        if i + 1 < panes.len() {
            got += self.move_bar(i, Move { down: true, ..m });
        }
        if got < n && i > 0 {
            got += self.move_bar(
                i - 1,
                Move {
                    lines: n - got,
                    ..m
                },
            );
        }
        got
    }

    /// `n` columns less for pane `w`, given back by the divider that last
    /// gave it columns, as `ws` gives a window's lines: else by its own
    /// divider dragged left, or the rightmost's, the one before it right.
    /// It keeps one. How many it gave.
    pub(crate) fn shrink_pane(&mut self, w: WindowId, n: usize) -> usize {
        let lead = self.row_of(w);
        let panes = self.panes_of(lead);
        let Some(i) = panes.iter().position(|&x| x == w) else {
            return 0;
        };
        let n = n.min(self.windows[w].width.saturating_sub(1));
        if n == 0 || panes.len() < 2 {
            return 0;
        }
        let before = i.checked_sub(1).map(|j| panes[j]);
        let given = self.windows[w].narrowed.iter().rev().find(|s| s.lines < 0);
        let last = i + 1 == panes.len();
        let left = match given.and_then(|s| s.by) {
            Some(by) if by == w && !last => true,
            Some(by) if Some(by) == before => false,
            _ => !last,
        };
        let m = Move {
            axis: Axis::Columns(lead),
            lines: n,
            only: Some(w),
            ..Move::default()
        };
        match left {
            true => self.move_bar(i, m),
            false => self.move_bar(i - 1, Move { down: true, ..m }),
        }
    }

    /// The columns pane `w` needs to show its buffer's widest line whole:
    /// its line numbers, the line, and one more for the cursor after it.
    fn widest_line(&self, w: WindowId) -> usize {
        let text = &self.buffers[self.windows[w].buffer].text;
        let widest = (0..text.line_count())
            .map(|line| {
                let start = text.line_start(line);
                crate::rows::advance(text, start, text.eol(start), 0)
            })
            .max()
            .unwrap_or(0);
        self.window_gutter(w) + widest + 1
    }
}

/// The pane commands need a window split side by side.
fn other_panes(e: &Editor) -> CommandResult {
    match e.panes_of(e.current).len() {
        1 => Err(CommandError::msg("No other pane!")),
        _ => Ok(()),
    }
}

/// New: `enlarge_pane`, a column wider, as `we` makes a window a line
/// taller: a message, not an error, when it can't.
pub fn enlarge_pane(e: &mut Editor) -> CommandResult {
    other_panes(e)?;
    e.seal_groups();
    if e.enlarge_pane(e.current, 1) == 0 {
        e.set_message("Can't enlarge pane!");
    }
    Ok(())
}

/// New: `shrink_pane`, a column narrower, as `ws`.
pub fn shrink_pane(e: &mut Editor) -> CommandResult {
    other_panes(e)?;
    e.seal_groups();
    if e.shrink_pane(e.current, 1) == 0 {
        e.set_message("Can't shrink pane!");
    }
    Ok(())
}

/// New: `fill_pane`, as `wf` fits a window to its file: as wide as its
/// widest line, taking columns from the other panes, or giving them back,
/// as far as they go.
pub fn fill_pane(e: &mut Editor) -> CommandResult {
    other_panes(e)?;
    e.seal_groups();
    let w = e.current;
    let (want, has) = (e.widest_line(w), e.windows[w].width);
    if want > has {
        e.enlarge_pane(w, want - has);
    } else if want < has {
        e.shrink_pane(w, has - want);
    }
    Ok(())
}

/// New: `equalize_panes`, as `wq` does windows: the window's width shared
/// out, spare columns to the leftmost.
pub fn equalize_panes(e: &mut Editor) -> CommandResult {
    other_panes(e)?;
    e.seal_groups();
    let panes = e.panes_of(e.current);
    let n = panes.len();
    let columns = (e.width as usize).saturating_sub(n - 1);
    for (k, &p) in panes.iter().enumerate() {
        let win = &mut e.windows[p];
        win.width = columns / n + usize::from(k < columns % n);
        win.narrowed.clear();
    }
    Ok(())
}

/// New: `set_minimum_pushed_size_of_pane`, as `w#`: the other panes'
/// dividers don't push this one narrower than it is now.
pub fn set_minimum_size_of_pane(e: &mut Editor) -> CommandResult {
    other_panes(e)?;
    let n = e.windows[e.current].width;
    e.windows[e.current].min_width = n;
    let s = if n == 1 { "" } else { "s" };
    e.set_message(&format!(
        "Pane width will not be pushed below {n} column{s}."
    ));
    Ok(())
}
