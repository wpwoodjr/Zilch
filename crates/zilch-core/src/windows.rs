//! Windows and buffers (the original's `WINDOW.RAT` and `BUFFER.RAT`).
//!
//! The screen above the message line is divided between windows, top to
//! bottom; each has its text rows and a mode line. Buffers live until Zilch
//! exits, whether or not a window shows them.

use crate::buffer::{Buffer, BufferId, LoadState, PosId};
use crate::commands::{CommandError, CommandResult};
use crate::editor::{Editor, Pending};
use crate::prompt::Purpose;
use crate::requests::Request;
use crate::stdin::STANDARD_INPUT;
use crate::window::{Window, WindowId};

impl Editor {
    /// The help, with the keys of the bindings loaded, laid out for reading
    /// in `width` columns (`zilch --help`).
    pub fn help_text(&self, width: usize) -> String {
        crate::markdown::layout(&self.help_markdown(), width).text
    }
}

pub(crate) const BUFFER_LIST: &str = "Buffer list";

/// The fewest lines a window gets when the command line names several files.
pub const MIN_START_LINES: usize = 4;
const HELP_NAME: &str = "Help";

/// The buffer list or help, shown alone on the screen until Return (the
/// original showed them on page -1).
#[derive(Debug)]
pub struct Special {
    /// The windows to go back to, and which was current.
    order: Vec<WindowId>,
    current: WindowId,
}

/// What `toggle_fill_window` did: each window's height before and after, and
/// the top of the window it fitted, kept in its buffer.
#[derive(Debug)]
pub struct Filled {
    window: WindowId,
    top: (BufferId, PosId),
    before: Vec<(WindowId, usize)>,
    after: Vec<(WindowId, usize)>,
}

impl Editor {
    /// Whether `toggle_fill_window` in a window would put the sizes back:
    /// it was the last fitted, and nothing has changed since, its sizes or
    /// where it starts.
    pub(crate) fn would_restore(&self, w: WindowId) -> bool {
        let Some(f) = &self.filled else {
            return false;
        };
        let win = &self.windows[w];
        let (b, id) = f.top;
        let heights = self
            .window_order
            .iter()
            .map(|&v| (v, self.windows[v].height));
        f.window == w
            && heights.eq(f.after.iter().copied())
            && b == win.buffer
            && self.buffers[b].pos(id) == self.buffers[b].pos(win.top)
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

    /// The buffer with this name, ignoring case.
    pub(crate) fn buffer_named(&self, name: &str) -> Option<BufferId> {
        let name = name.to_lowercase();
        self.buffers
            .iter()
            .find(|(_, b)| b.name.to_lowercase() == name)
            .map(|(id, _)| id)
    }

    /// The buffer holding this file, or a new one for it, read when a
    /// window first shows it (from its checkpoint if `recover`).
    pub(crate) fn file_buffer(&mut self, path: &str, recover: bool) -> BufferId {
        if let Some((id, _)) = self
            .buffers
            .iter()
            .find(|(_, b)| b.path.as_deref() == Some(path))
        {
            return id;
        }
        let name = self.unique_name(name_for_path(path));
        let mut buffer = Buffer::new(name, Some(path.to_string()));
        buffer.load_state = LoadState::Unread { recover };
        self.add_buffer(buffer)
    }

    /// Starts reading the files shown on the screen that haven't been read
    /// (`pa_ready`): a file isn't read until its page is first shown. One
    /// only previewed there is read too, for the preview to show.
    pub(crate) fn read_shown_files(&mut self) {
        let shown: Vec<BufferId> = self
            .window_order
            .iter()
            .map(|&w| self.windows[w].buffer)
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
            if self.window_order.contains(&w) && self.window_order.len() > 1 {
                let _ = self.delete_window(w);
            } else {
                let other = self.other_buffer(b);
                self.show_buffer(w, other);
            }
        }
        self.buffers.remove(b);
    }

    /// The most recently made buffer other than `b`, or a new empty one.
    fn other_buffer(&mut self, b: BufferId) -> BufferId {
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
    fn window_rows(&self) -> usize {
        (self.height as usize).saturating_sub(1).max(2)
    }

    fn used_rows(&self) -> usize {
        self.window_order
            .iter()
            .map(|&w| self.windows[w].height + 1)
            .sum()
    }

    fn index_of(&self, w: WindowId) -> usize {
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
            .window_order
            .iter()
            .map(|&w| &self.windows[w])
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
            buffer: b,
            dot,
            top,
            height,
            min_height: 1,
            restore: None,
            slide: 0,
            placed: 0,
            shrunk_from: None,
            selection: None,
        })
    }

    /// The window stops showing its buffer. If no other window on the
    /// screen shows it, the buffer remembers the window's cursor and top.
    fn detach(&mut self, w: WindowId) {
        self.end_selection(w);
        self.set_shrunk_from(w, None);
        let win = &self.windows[w];
        let b = win.buffer;
        let shown_elsewhere = self
            .window_order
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

    /// Shows buffer `b` in window `w`.
    pub(crate) fn show_buffer(&mut self, w: WindowId, b: BufferId) {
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
    }

    pub(crate) fn remove_window(&mut self, w: WindowId) {
        self.detach(w);
        self.window_order.retain(|&x| x != w);
        self.windows.remove(w);
    }

    /// Splits the current window: it keeps the top half and a copy below it
    /// becomes current (`WINDOW.RAT:8-31`).
    pub(crate) fn split_window(&mut self) -> Result<WindowId, CommandError> {
        let cur = self.current;
        let s = self.windows[cur].height;
        if s < 3 {
            return Err(CommandError::msg("Can't split window!"));
        }
        self.windows[cur].height = s / 2;
        let b = self.windows[cur].buffer;
        let w = self.new_window(b, (s - 1) / 2);
        // What it shows is what a window this high did.
        self.windows[w].placed = s;
        let i = self.index_of(cur);
        self.window_order.insert(i + 1, w);
        self.current = w;
        Ok(w)
    }

    /// Makes room for a new window below the current one, enlarging the
    /// current window first if it must (`WINDOW.RAT:87-94`).
    fn pop_up_window(&mut self) -> Result<WindowId, CommandError> {
        while self.windows[self.current].height < 3 {
            if !self.enlarge_window(self.current) {
                break;
            }
        }
        self.split_window()
            .map_err(|_| CommandError::msg("Can't make a new window!"))
    }

    /// One more line for `w`, from the first window below that can spare
    /// one, else above (`WINDOW.RAT:117-153`).
    pub(crate) fn enlarge_window(&mut self, w: WindowId) -> bool {
        let i = self.index_of(w);
        let can_give = |x: &WindowId| {
            let win = &self.windows[*x];
            win.height > win.min_height.max(1)
        };
        let below = self.window_order[i + 1..].iter().find(|x| can_give(x));
        let donor = below
            .or_else(|| self.window_order[..i].iter().rev().find(|x| can_give(x)))
            .copied();
        match donor {
            Some(d) => {
                self.windows[d].height -= 1;
                self.windows[w].height += 1;
                true
            }
            None => false,
        }
    }

    /// One line less for `w`, given to the window below, else above
    /// (`WINDOW.RAT:155-181`).
    pub(crate) fn shrink_window(&mut self, w: WindowId) -> bool {
        let i = self.index_of(w);
        if self.windows[w].height <= 1 || self.window_order.len() == 1 {
            return false;
        }
        let to = self
            .window_order
            .get(i + 1)
            .or_else(|| i.checked_sub(1).and_then(|j| self.window_order.get(j)))
            .copied()
            .expect("another window");
        self.windows[w].height -= 1;
        self.windows[to].height += 1;
        true
    }

    /// Deletes a window; its lines go to the neighbour that becomes current
    /// (`WINDOW.RAT:203-228`).
    pub(crate) fn delete_window(&mut self, w: WindowId) -> CommandResult {
        let n = self.window_order.len();
        if n == 1 {
            return Err(CommandError::msg("Can't delete window!"));
        }
        let i = self.index_of(w);
        let buffer = self.windows[w].buffer;
        let heir = if i == 0 {
            self.window_order[1]
        } else if i == n - 1 {
            self.window_order[i - 1]
        } else {
            let (prev, next) = (self.window_order[i - 1], self.window_order[i + 1]);
            if self.windows[prev].buffer != buffer && self.windows[next].buffer == buffer {
                next
            } else {
                prev
            }
        };
        let lines = self.windows[w].height + 1;
        self.windows[heir].height += lines;
        self.remove_window(w);
        if self.current == w {
            self.current = heir;
        }
        Ok(())
    }

    /// Shares the lines out evenly, spare ones to the top windows
    /// (`WINDOW.RAT:283-297`).
    pub(crate) fn equalize_windows(&mut self) {
        let mut ss = self.window_rows();
        let mut nw = self.window_order.len();
        for &w in &self.window_order {
            let size = (ss / nw + (ss % nw).min(1)).saturating_sub(1).max(1);
            self.windows[w].height = size;
            ss = ss.saturating_sub(size + 1);
            nw -= 1;
        }
    }

    /// After a resize: the bottom window takes up the difference; on a
    /// smaller screen, windows shrink from the bottom, and those that can't
    /// fit go (their buffers stay).
    pub(crate) fn fit_windows(&mut self) {
        let rows = self.window_rows();
        while self.used_rows() > rows {
            let shrinkable = self
                .window_order
                .iter()
                .rev()
                .find(|&&w| self.windows[w].height > 1)
                .copied();
            if let Some(w) = shrinkable {
                self.windows[w].height -= 1;
            } else if self.window_order.len() > 1 {
                let victim = *self
                    .window_order
                    .iter()
                    .rev()
                    .find(|&&w| w != self.current)
                    .expect("another window");
                self.remove_window(victim);
            } else {
                break;
            }
        }
        let used = self.used_rows();
        if used < rows {
            let last = *self.window_order.last().expect("a window");
            self.windows[last].height += rows - used;
        }
    }

    // ---- The buffer list and help ---------------------------------------------

    /// Shows `b` alone on the screen until Return.
    fn enter_special(&mut self, b: BufferId, what: &str) -> CommandResult {
        if self.special.is_some() {
            return Err(CommandError::msg(format!("Can't enter {what}!")));
        }
        let message = self.view_message(b);
        let order = std::mem::take(&mut self.window_order);
        let w = self.full_window(b);
        self.special = Some(Special {
            order,
            current: self.current,
        });
        self.window_order = vec![w];
        self.current = w;
        self.message = message.unwrap_or_default();
        Ok(())
    }

    /// Return in the buffer list or help: back to the windows as they were.
    /// Returns false if neither is showing.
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
        true
    }

    /// The buffer list, in Markdown (`BUFFER.RAT:355-444`, as a table):
    /// files first, then other buffers, each with its language, size and
    /// every page showing it. As in the original, `M` marks a changed buffer
    /// (new: `R` one in readonly mode), and `*`
    /// after this page's number the current window's buffer, whose name is
    /// also in bold. And the buffers, in the order of its rows.
    fn buffer_list_markdown(&self) -> (String, Vec<BufferId>) {
        let mut ids: Vec<_> = self
            .buffers
            .iter()
            .filter(|(_, b)| b.name != BUFFER_LIST)
            .map(|(id, b)| (b.path.is_none(), b.serial, id))
            .collect();
        ids.sort();
        let current = match &self.special {
            Some(s) => self.windows[s.current].buffer,
            None => self.buffer_id(),
        };
        let mut s = String::from(
            "| MR | Name | Language | Size | Pages | File |\n|---|---|---|--:|---|---|\n",
        );
        for &(_, _, id) in &ids {
            let b = &self.buffers[id];
            // M first and R second, always: a lone R after a no-break
            // space, which the table doesn't trim.
            let flag = match (b.is_modified(), self.in_nowrite_map(id)) {
                (true, true) => "MR",
                (true, false) => "M",
                (false, true) => "\u{a0}R",
                (false, false) => "",
            };
            let mut name = escape_markdown(&b.name);
            if id == current {
                name = format!("**{name}**");
            }
            let size = match b.load_state {
                LoadState::Ready => b.len().to_string(),
                _ => String::new(),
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
                "| {flag} | {name} | {language} | {size} | {} | {file} |\n",
                pages.join(", ")
            ));
        }
        s.push_str(&format!(
            "\nM: changed since it was read or written. R: in readonly mode. \\* after a page, and in bold: the buffer in the current window. This is page {}.\n",
            self.page
        ));
        (s, ids.into_iter().map(|(_, _, id)| id).collect())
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
        // The current window if it shows it, then the top one that does.
        let showing = |e: &Editor| {
            let order = e.window_order.iter().copied();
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
                return Ok(());
            }
        }
        let w = self.pop_up_window()?;
        self.show_buffer(w, b);
        Ok(())
    }

    // ---- Start-up --------------------------------------------------------------

    /// Opens the files given on the command line. Each group (a word of
    /// the command line) starts a page; its files share the page, each
    /// window with at least [`MIN_START_LINES`] lines, and those that don't
    /// fit go on the pages after. Files are read when their page is first
    /// shown. (The original had spaces for windows and commas for pages,
    /// `EDIT.RAT:146-165`; but a shell expands `*` into words.)
    pub(crate) fn open_layout(&mut self, groups: &[Vec<String>], recover: bool) {
        let all: Vec<&str> = groups.iter().flatten().map(String::as_str).collect();
        if all.is_empty() {
            return;
        }
        // Prompt recall starts with the file names (`pr_add_to_recall`).
        let names: Vec<&str> = all
            .iter()
            .copied()
            .filter(|f| *f != STANDARD_INPUT)
            .collect();
        if !names.is_empty() {
            self.recall.add(&names.join(" "));
        }
        let start = self.windows[self.current].buffer;
        let first_page = self.page;
        let max_windows = (self.window_rows() / (MIN_START_LINES + 1)).max(1);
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
    e.split_window().map(|_| ())
}

/// `wd`
pub fn delete_window(e: &mut Editor) -> CommandResult {
    e.delete_window(e.current)
}

/// `wo`
pub fn delete_other_windows(e: &mut Editor) -> CommandResult {
    let others: Vec<_> = e
        .window_order
        .iter()
        .copied()
        .filter(|&w| w != e.current)
        .collect();
    for w in others {
        e.delete_window(w)?;
    }
    Ok(())
}

/// `wn`
pub fn next_window(e: &mut Editor) -> CommandResult {
    let i = e.index_of(e.current);
    e.current = e.window_order[(i + 1) % e.window_order.len()];
    Ok(())
}

/// `wp`
pub fn previous_window(e: &mut Editor) -> CommandResult {
    let n = e.window_order.len();
    let i = e.index_of(e.current);
    e.current = e.window_order[(i + n - 1) % n];
    Ok(())
}

/// `we`: a message, not an error, when it can't.
pub fn enlarge_window(e: &mut Editor) -> CommandResult {
    if !e.enlarge_window(e.current) {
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
/// and still the cursor (`WINDOW.RAT:250-266`).
pub fn fill_window(e: &mut Editor) -> CommandResult {
    let w = e.current;
    let height = e.windows[w].height;
    let end = e.text().len();
    while e.window_shows_pos(w, end) && e.windows[w].height > 1 {
        if !e.shrink_window(w) {
            break;
        }
    }
    while !e.window_shows_pos(w, end) {
        if !e.enlarge_window(w) {
            break;
        }
    }
    if !e.window_shows_pos(w, e.dot()) {
        e.enlarge_window(w);
    }
    // The size is for this top, so growing doesn't bring back an older one.
    if e.windows[w].height > height {
        e.set_shrunk_from(w, None);
    }
    Ok(())
}

/// New: `fill_window`, then the sizes from before it, if they haven't
/// changed since. If the window has been scrolled since, it's fitted again
/// from there first, and the sizes go back the next time (or now, if it
/// fitted already).
pub fn toggle_fill_window(e: &mut Editor) -> CommandResult {
    // From the mouse, for the window it's on.
    if e.pointer.is_some_and(|p| p.window.is_some()) {
        e.switch_to_window_at_pointer()?;
    }
    let heights = |e: &Editor| -> Vec<(WindowId, usize)> {
        let order = e.window_order.iter();
        order.map(|&w| (w, e.windows[w].height)).collect()
    };
    let now = heights(e);
    let here = (e.buffer_id(), e.top());
    let mut before = None;
    let mut scrolled = true;
    if let Some(f) = e.filled.take() {
        let (b, id) = f.top;
        if let Some(buffer) = e.buffers.get_mut(b) {
            scrolled = (b, buffer.pos(id)) != here;
            buffer.remove_position(id);
        }
        if f.window == e.current && f.after == now {
            before = Some(f.before);
        }
    }
    if before.is_none() || scrolled {
        fill_window(e)?;
    }
    let after = heights(e);
    if after == now {
        for (w, height) in before.unwrap_or_default() {
            e.windows[w].height = height;
        }
        return Ok(());
    }
    let (b, top) = here;
    e.filled = Some(Filled {
        window: e.current,
        top: (b, e.buffers[b].new_position(top)),
        before: before.unwrap_or(now),
        after,
    });
    Ok(())
}

/// `wq`
pub fn equalize_windows(e: &mut Editor) -> CommandResult {
    e.equalize_windows();
    Ok(())
}

/// `w#`
pub fn set_minimum_size_of_window(e: &mut Editor) -> CommandResult {
    let w = e.current;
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
    e.ask("Visit file: ", Purpose::VisitFile { new_window: true });
    Ok(())
}

/// `wc`
pub fn change_file(e: &mut Editor) -> CommandResult {
    e.ask("Change to file: ", Purpose::VisitFile { new_window: false });
    Ok(())
}

/// `wb`
pub fn visit_buffer(e: &mut Editor) -> CommandResult {
    e.ask("Visit buffer: ", Purpose::VisitBuffer { new_window: true });
    Ok(())
}

/// `wx`
pub fn change_buffer(e: &mut Editor) -> CommandResult {
    e.ask(
        "Change to buffer: ",
        Purpose::VisitBuffer { new_window: false },
    );
    Ok(())
}

impl Editor {
    /// The answer to `wv` or `wc`.
    pub(crate) fn visit_file_answer(&mut self, path: &str, new_window: bool) -> CommandResult {
        if path.is_empty() {
            return Ok(());
        }
        let w = if new_window {
            self.pop_up_window()?
        } else {
            self.current
        };
        let b = self.file_buffer(path, false);
        self.show_buffer(w, b);
        Ok(())
    }

    /// The answer to `wb` or `wx`: an existing buffer, or a new empty one.
    pub(crate) fn visit_buffer_answer(&mut self, name: &str, new_window: bool) -> CommandResult {
        if name.is_empty() {
            return Ok(());
        }
        let w = if new_window {
            self.pop_up_window()?
        } else {
            self.current
        };
        let b = match self.buffer_named(name) {
            Some(b) => b,
            None => self.add_buffer(Buffer::new(name, None)),
        };
        self.show_buffer(w, b);
        Ok(())
    }
}

/// `wl`: the buffer list, alone on the screen until it's left. The cursor
/// starts on the buffer edited before this one, if there is one.
pub fn list_buffers(e: &mut Editor) -> CommandResult {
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
