//! Pages (the original's `PAGE.RAT`): each page is a set of windows, and one
//! page is on the screen at a time. Pages are numbered; `+` and `-` step
//! through those numbered 0 and up, and `#` goes to any number, copying the
//! current page's windows to make a page that doesn't exist yet.

use crate::commands::{CommandError, CommandResult};
use crate::editor::Editor;
use crate::prompt::Purpose;
use crate::window::{Window, WindowId};
use crate::windows::Filled;
use std::collections::HashMap;

/// A page that isn't on the screen.
#[derive(Clone, Debug)]
pub struct Page {
    /// Its windows, top to bottom.
    pub windows: Vec<WindowId>,
    pub current: WindowId,
    /// Its last fit, for its button to put back.
    pub filled: Option<Filled>,
}

impl Editor {
    /// The page on the screen goes back among the others.
    pub(crate) fn store_page(&mut self) {
        let page = Page {
            windows: std::mem::take(&mut self.window_order),
            current: self.current,
            filled: self.filled.take(),
        };
        self.pages.insert(self.page, page);
    }

    /// Puts page `n` on the screen, making it from a copy of the current
    /// page if it doesn't exist (`PAGE.RAT:8-30`).
    pub(crate) fn show_page(&mut self, n: i64) {
        if n == self.page {
            return;
        }
        self.store_page();
        let page = match self.pages.remove(&n) {
            Some(p) => p,
            None => {
                let mut from = self.pages[&self.page].clone();
                let mut copy = Page {
                    windows: Vec::new(),
                    current: from.current,
                    filled: from.filled.take(),
                };
                let mut copies = HashMap::new();
                for &w in &from.windows {
                    let c = self.copy_window(w);
                    copies.insert(w, c);
                    for p in self.windows[w].panes.clone() {
                        let pc = self.copy_window(p);
                        copies.insert(p, pc);
                        self.windows[c].panes.push(pc);
                    }
                    copy.windows.push(c);
                }
                copy.current = copies[&from.current];
                for &c in copies.values() {
                    let win = &mut self.windows[c];
                    win.last_pane = win.last_pane.map(|p| copies.get(&p).copied().unwrap_or(p));
                }
                if let Some(f) = &mut copy.filled {
                    f.rename(&copies);
                }
                copy
            }
        };
        self.window_order = page.windows;
        self.current = page.current;
        self.back_in_current_window();
        self.filled = page.filled;
        self.page = n;
        // The screen may have changed size since the page was shown.
        self.fit_windows();
    }

    /// A window like `w`, with its own cursor and tops.
    fn copy_window(&mut self, w: WindowId) -> WindowId {
        let win = &self.windows[w];
        let (b, height, min_height) = (win.buffer, win.height, win.min_height);
        let min_width = win.min_width;
        let (squeezed, last_height, last_width) =
            (win.squeezed.clone(), win.last_height, win.last_width);
        let (restore, placed) = (win.restore.clone(), win.placed);
        let (width, narrowed, last_pane) = (win.width, win.narrowed.clone(), win.last_pane);
        let buffer = &mut self.buffers[b];
        let (dot, top) = (buffer.pos(win.dot), buffer.pos(win.top));
        let (dot, top) = (buffer.new_position(dot), buffer.new_position(top));
        let mut shrunk_from = Vec::new();
        for &t in &win.shrunk_from {
            let at = buffer.pos(t);
            shrunk_from.push(buffer.new_position(at));
        }
        self.windows.insert(Window {
            squeezed,
            last_height,
            last_width,
            min_height,
            min_width,
            restore,
            placed,
            shrunk_from,
            width,
            narrowed,
            last_pane,
            ..Window::new(b, dot, top, height)
        })
    }

    /// Starts a new page `n` with one window, filling the screen, onto `b`.
    pub(crate) fn start_page(&mut self, n: i64, b: crate::buffer::BufferId) {
        self.store_page();
        let w = self.full_window(b);
        self.window_order = vec![w];
        self.current = w;
        self.page = n;
    }

    /// Goes to page `n`, saying so (`switch_to_page`).
    pub(crate) fn switch_to_page(&mut self, n: i64) {
        self.leave_special();
        self.show_page(n);
        self.message = format!("Page {n}");
    }

    /// Page numbers for `+` and `-`: those from 0 up, including this one.
    fn page_numbers(&self) -> Vec<i64> {
        let mut v: Vec<i64> = self.pages.keys().copied().filter(|&n| n >= 0).collect();
        if self.page >= 0 {
            v.push(self.page);
        }
        v.sort_unstable();
        v
    }

    /// The page shown if this one is deleted: the one before, as with
    /// windows, or after the first. One with a negative number, which `+`
    /// and `-` skip, only if there's no other. None in the buffer list or
    /// help, which isn't a page.
    pub(crate) fn page_after_deleting(&self) -> Option<i64> {
        if self.special.is_some() {
            return None;
        }
        let nearest = |hidden: bool| {
            let all = || self.pages.keys().copied().filter(|&n| (n < 0) == hidden);
            let before = all().filter(|&n| n < self.page).max();
            before.or_else(|| all().min())
        };
        nearest(false).or_else(|| nearest(true))
    }

    /// New: deletes the page on the screen, with its windows, showing
    /// another. The other pages keep their numbers.
    pub(crate) fn delete_page(&mut self) -> CommandResult {
        let to = self
            .page_after_deleting()
            .ok_or_else(|| CommandError::msg("Can't delete window!"))?;
        let gone = self.page;
        self.show_page(to);
        if let Some(page) = self.pages.remove(&gone) {
            for w in page.windows {
                self.remove_window(w);
            }
        }
        self.message = format!("Page {gone} is gone; this is page {to}.");
        Ok(())
    }

    /// The pages showing buffer `b`, this page first.
    pub(crate) fn pages_showing(&self, b: crate::buffer::BufferId) -> Vec<i64> {
        // A window shows it if any of its panes does.
        let shows = |ws: &[WindowId]| {
            let panes = |&w: &WindowId| std::iter::once(w).chain(self.windows[w].panes.clone());
            ws.iter()
                .flat_map(panes)
                .any(|w| self.windows[w].buffer == b)
        };
        let here = match &self.special {
            Some(s) => s.order(),
            None => &self.window_order,
        };
        let mut v = Vec::new();
        if shows(here) {
            v.push(self.page);
        }
        v.extend(
            self.pages
                .iter()
                .filter(|(_, p)| shows(&p.windows))
                .map(|(&n, _)| n),
        );
        v
    }
}

/// `+`
pub fn next_page(e: &mut Editor) -> CommandResult {
    let next = e.page_numbers().into_iter().find(|&n| n > e.page);
    let n = next.ok_or_else(|| CommandError::msg("This is the last page!"))?;
    e.switch_to_page(n);
    Ok(())
}

/// `-`
pub fn previous_page(e: &mut Editor) -> CommandResult {
    let prev = e.page_numbers().into_iter().rev().find(|&n| n < e.page);
    let n = prev.ok_or_else(|| CommandError::msg("This is the first page!"))?;
    e.switch_to_page(n);
    Ok(())
}

/// `#`
pub fn switch_to_page(e: &mut Editor) -> CommandResult {
    e.ask("Page number? ", Purpose::Page);
    Ok(())
}

/// The number at the start of an answer, as the original's `ho_ctoi`: 0 if
/// there's none.
pub fn page_number(answer: &str) -> i64 {
    let s = answer.trim_start();
    let (sign, digits) = match s.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, s.strip_prefix('+').unwrap_or(s)),
    };
    let n: String = digits.chars().take_while(char::is_ascii_digit).collect();
    sign * n.parse::<i64>().unwrap_or(0)
}

/// `%`: where the cursor is and the buffer's state (`WINDOW.RAT:321-357`).
pub fn display_window_status(e: &mut Editor) -> CommandResult {
    let t = e.text();
    let (dot, size) = (e.dot(), t.len());
    let modified = if e.current_buffer_ref().is_modified() {
        "Y"
    } else {
        "N"
    };
    let percent = (100 * dot).checked_div(size).unwrap_or(0);
    let line = t.line_of(dot) + 1;
    let lines = t.line_count();
    let col = crate::column::column_of(t, dot) + 1;
    let page = e.page;
    e.set_message(&format!(
        "Mod: {modified}  Size: {size}  Line: {line}/{lines}  Pos: {} ({percent}%)  Col: {col}  Page: {page}  {}",
        dot + 1,
        e.current_buffer_ref().format.describe()
    ));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::page_number;

    #[test]
    fn page_numbers_as_the_original_read_them() {
        assert_eq!(page_number("3"), 3);
        assert_eq!(page_number(" 12x"), 12);
        assert_eq!(page_number("-2"), -2);
        assert_eq!(page_number(""), 0);
        assert_eq!(page_number("x"), 0);
    }
}
