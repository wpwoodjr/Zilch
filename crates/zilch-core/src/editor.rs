//! The editor: owns everything and reacts to events (plan sections 3.1, 3.3).

use crate::bindings::{Action, Bindings, Lookup, Mode};
use crate::buffer::{Buffer, BufferId, Change, LoadState};
use crate::commands::{self, CommandError, CommandResult, CountRule};
use crate::encoding;
use crate::keys::Key;
use crate::requests::{IoError, IoErrorKind, Request, RequestId, Response};
use crate::screen::{Frame, LineLayout, Row, Style, plain_row};
use crate::text::Text;
use crate::window::{Window, WindowId};
use slotmap::SlotMap;
use std::collections::{HashMap, VecDeque};
use unicode_segmentation::UnicodeSegmentation;

/// The standard bindings, built in (plan section 3.6).
pub const DEFAULT_BINDINGS: &str = include_str!("../../../bindings/default.bnd");

/// Input waiting to be processed. Typed keys, macro keys and pastes share one
/// queue, which waits while a request is outstanding.
#[derive(Clone, Debug)]
enum Input {
    Key(Key),
    Paste(String),
}

/// What to do when a request's response arrives. Holds only IDs, which are
/// checked again when it resumes.
#[derive(Clone, Debug)]
enum Pending {
    Load(BufferId),
    Save { buffer: BufferId, revision: u64 },
}

pub struct Editor {
    buffers: SlotMap<BufferId, Buffer>,
    windows: SlotMap<WindowId, Window>,
    /// Windows on the screen, top to bottom.
    window_order: Vec<WindowId>,
    current: WindowId,
    bindings: Bindings,
    mode: Mode,
    input: VecDeque<Input>,
    /// Keys typed so far of a multi-key command.
    prefix: Vec<Key>,
    /// Repeat count being typed.
    count: Option<usize>,
    message: String,
    requests: Vec<Request>,
    pending: HashMap<RequestId, Pending>,
    next_request: u64,
    /// Buffer revisions, for telling whether a buffer changed during a save.
    revisions: HashMap<BufferId, u64>,
    width: u16,
    height: u16,
    /// Set by `exit` when modified buffers exist: a second `exit` confirms.
    exit_armed: bool,
    /// Deleting and word movement cross line boundaries (`/CRoss_lines`).
    cross_lines: bool,
    exiting: bool,
}

impl Editor {
    /// A new editor with the built-in bindings and one empty buffer.
    pub fn new(width: u16, height: u16) -> Self {
        let mut buffers = SlotMap::with_key();
        let mut windows = SlotMap::with_key();
        let mut main = Buffer::new("main", None);
        let (dot, top) = (main.new_position(0), main.new_position(0));
        let buffer = buffers.insert(main);
        let current = windows.insert(Window {
            buffer,
            dot,
            top,
            height: 1,
        });
        let mut e = Editor {
            buffers,
            windows,
            window_order: vec![current],
            current,
            bindings: Bindings::default(),
            mode: Mode::Control,
            input: VecDeque::new(),
            prefix: Vec::new(),
            count: None,
            message: String::new(),
            requests: Vec::new(),
            pending: HashMap::new(),
            next_request: 1,
            revisions: HashMap::new(),
            width,
            height,
            exit_armed: false,
            cross_lines: true,
            exiting: false,
        };
        e.load_bindings("default.bnd", DEFAULT_BINDINGS, &|_| None);
        e.layout();
        e
    }

    /// Loads a bindings file on top of those already loaded.
    pub fn load_bindings(
        &mut self,
        name: &str,
        source: &str,
        include: &dyn Fn(&str) -> Option<String>,
    ) {
        self.bindings
            .load(name, source, include, &|n| commands::find(n).is_some());
    }

    /// Problems found in bindings files.
    pub fn binding_warnings(&self) -> &[String] {
        &self.bindings.warnings
    }

    /// Opens files given on the command line.
    pub fn open_files(&mut self, paths: &[String]) {
        let Some(path) = paths.first() else {
            return;
        };
        if paths.len() > 1 {
            self.message = "Only one file at a time for now; opened the first.".into();
        }
        let name = path
            .rsplit(['/', '\\'])
            .next()
            .filter(|n| !n.is_empty())
            .unwrap_or(path)
            .to_string();
        let mut buffer = Buffer::new(name, Some(path.clone()));
        buffer.load_state = LoadState::Reading;
        let (dot, top) = (buffer.new_position(0), buffer.new_position(0));
        let id = self.buffers.insert(buffer);
        let old = self.windows[self.current].buffer;
        let w = &mut self.windows[self.current];
        (w.buffer, w.dot, w.top) = (id, dot, top);
        // Drop the empty start-up buffer.
        if self.buffers[old].is_empty() && !self.buffers[old].modified && old != id {
            self.buffers.remove(old);
        }
        let rid = self.new_request_id();
        self.requests.push(Request::ReadFile {
            id: rid,
            path: path.clone(),
        });
        self.pending.insert(rid, Pending::Load(id));
    }

    // ---- Events ------------------------------------------------------------

    pub fn handle_key(&mut self, key: Key) {
        self.input.push_back(Input::Key(key));
        self.process_input();
    }

    /// Bracketed paste: inserted as text, never run as commands.
    pub fn handle_paste(&mut self, text: &str) {
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        self.input.push_back(Input::Paste(text));
        self.process_input();
    }

    pub fn handle_resize(&mut self, width: u16, height: u16) {
        self.width = width;
        self.height = height;
        self.layout();
        self.adjust_windows();
    }

    pub fn handle_response(&mut self, response: Response) {
        let (id, outcome) = match response {
            Response::FileRead { id, result } => (id, Outcome::Read(result)),
            Response::FileWritten { id, result } => (id, Outcome::Written(result)),
        };
        if let Some(pending) = self.pending.remove(&id) {
            self.resume(pending, outcome);
        }
        self.process_input();
    }

    /// A timer requested through [`Editor::next_wakeup`] has come due.
    pub fn handle_tick(&mut self, _now_ms: u64) {}

    /// When to call [`Editor::handle_tick`] next, in milliseconds on the
    /// front end's clock.
    pub fn next_wakeup(&self) -> Option<u64> {
        None
    }

    pub fn take_requests(&mut self) -> Vec<Request> {
        std::mem::take(&mut self.requests)
    }

    pub fn is_exiting(&self) -> bool {
        self.exiting
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    /// Whether deleting and word movement cross line boundaries. On by
    /// default; the original's default was off (`/CRoss_lines`).
    pub fn set_cross_lines(&mut self, on: bool) {
        self.cross_lines = on;
    }

    pub(crate) fn cross_lines(&self) -> bool {
        self.cross_lines
    }

    pub fn set_message(&mut self, message: &str) {
        self.message = message.to_string();
    }

    // ---- Dispatch ----------------------------------------------------------

    fn process_input(&mut self) {
        while self.pending.is_empty() && !self.exiting {
            let Some(input) = self.input.pop_front() else {
                break;
            };
            match input {
                Input::Key(k) => self.dispatch(k),
                Input::Paste(text) => self.paste(&text),
            }
        }
        self.adjust_windows();
    }

    fn dispatch(&mut self, key: Key) {
        self.prefix.push(key);
        let action = match self.bindings.lookup(self.mode, &self.prefix) {
            Lookup::Prefix => return,
            Lookup::Unbound => None,
            Lookup::Found(a) => Some(a.clone()),
        };
        let keys = std::mem::take(&mut self.prefix);
        let Some(action) = action else {
            self.fail(CommandError::bell());
            return;
        };
        if let Action::Command(name) = &action
            && name == "repeat_count"
            && let Some(Key::Char(c)) = keys.last()
            && let Some(d) = c.to_digit(10)
        {
            self.count = Some(
                self.count
                    .unwrap_or(0)
                    .saturating_mul(10)
                    .saturating_add(d as usize),
            );
            return;
        }
        let count = self.count.take();
        self.message.clear();
        let result = self.run_action(&action, count);
        if let Err(e) = result {
            self.fail(e);
        }
    }

    fn run_action(&mut self, action: &Action, count: Option<usize>) -> CommandResult {
        match action {
            Action::Command(name) => {
                let Some(cmd) = commands::find(name) else {
                    return Err(CommandError::bell());
                };
                if name != "exit" {
                    self.exit_armed = false;
                }
                match cmd.count {
                    CountRule::Repeat => {
                        for _ in 0..count.unwrap_or(1) {
                            (cmd.run)(self)?;
                        }
                        Ok(())
                    }
                    CountRule::Argument | CountRule::Ignore => (cmd.run)(self),
                }
            }
            Action::Macro(n) => {
                let keys = self.bindings.macros.get(n).cloned().unwrap_or_default();
                for _ in 0..count.unwrap_or(1) {
                    for &k in keys.iter().rev() {
                        self.input.push_front(Input::Key(k));
                    }
                }
                Ok(())
            }
            Action::UserMode(_) | Action::Udk(_) | Action::UdkReplace(_) => {
                Err(CommandError::msg("Not implemented yet."))
            }
        }
    }

    /// An error stops everything pending, as in the original: the repeat
    /// count, the rest of a macro, and type-ahead.
    fn fail(&mut self, e: CommandError) {
        if !e.0.is_empty() {
            self.message = e.0;
        }
        self.request(Request::Bell);
        self.count = None;
        self.prefix.clear();
        self.input.clear();
    }

    /// Deletes `start..end` in the current buffer.
    pub(crate) fn delete(&mut self, start: usize, end: usize) {
        self.apply(Change::Delete { start, end });
    }

    fn paste(&mut self, text: &str) {
        let at = self.dot();
        let n = text.chars().count();
        self.apply(Change::Insert {
            at,
            text: text.to_string(),
        });
        self.set_dot(at + n);
    }

    // ---- Requests and responses -------------------------------------------

    pub(crate) fn request(&mut self, r: Request) {
        self.requests.push(r);
    }

    fn new_request_id(&mut self) -> RequestId {
        let id = RequestId(self.next_request);
        self.next_request += 1;
        id
    }

    fn resume(&mut self, pending: Pending, outcome: Outcome) {
        match (pending, outcome) {
            (Pending::Load(b), Outcome::Read(result)) => {
                let Some(buffer) = self.buffers.get_mut(b) else {
                    return;
                };
                let path = buffer.path.clone().unwrap_or_default();
                match result {
                    Ok(bytes) => {
                        let (text, format) = encoding::decode(&bytes);
                        buffer.set_text(&text, format);
                        buffer.load_state = LoadState::Ready;
                    }
                    Err(IoError {
                        kind: IoErrorKind::NotFound,
                        ..
                    }) => {
                        buffer.load_state = LoadState::Ready;
                        self.message = format!("New file: {path}");
                    }
                    Err(e) => {
                        buffer.load_state = LoadState::ReadFailed;
                        self.message = format!("Can't read {path}: {}", e.message);
                        self.request(Request::Bell);
                    }
                }
            }
            (
                Pending::Save {
                    buffer: b,
                    revision,
                },
                Outcome::Written(result),
            ) => {
                let current_revision = self.revisions.get(&b).copied().unwrap_or(0);
                let Some(buffer) = self.buffers.get_mut(b) else {
                    return;
                };
                let path = buffer.path.clone().unwrap_or_default();
                match result {
                    Ok(()) => {
                        if revision == current_revision {
                            buffer.modified = false;
                        }
                        self.message = format!("Wrote {path}");
                    }
                    Err(e) => {
                        self.message = format!("Can't write {path}: {}", e.message);
                        self.request(Request::Bell);
                    }
                }
            }
            _ => {}
        }
    }

    // ---- File commands -----------------------------------------------------

    pub(crate) fn write_current_buffer(&mut self) -> CommandResult {
        let b = self.windows[self.current].buffer;
        let buffer = &self.buffers[b];
        let Some(path) = buffer.path.clone() else {
            return Err(CommandError::msg("This buffer has no file name."));
        };
        match buffer.load_state {
            LoadState::Ready => {}
            LoadState::Reading => return Err(CommandError::msg("The file hasn't been read yet.")),
            LoadState::ReadFailed => {
                return Err(CommandError::msg(format!(
                    "Can't write {path}: it couldn't be read, so writing would lose it."
                )));
            }
        }
        let bytes = encoding::encode(buffer.text.chunks(), buffer.format)
            .map_err(|u| CommandError::msg(format!("Can't write {path}: {u}")))?;
        let id = self.new_request_id();
        self.requests.push(Request::WriteFile { id, path, bytes });
        let revision = self.revisions.get(&b).copied().unwrap_or(0);
        self.pending.insert(
            id,
            Pending::Save {
                buffer: b,
                revision,
            },
        );
        Ok(())
    }

    /// Exits. Until the save prompts arrive (milestone M1), a modified buffer
    /// makes the first `exit` only warn.
    pub(crate) fn exit_command(&mut self) -> CommandResult {
        let modified = self.buffers.values().any(|b| b.modified);
        if modified && !self.exit_armed {
            self.exit_armed = true;
            return Err(CommandError::msg(
                "Modified files exist. ^T writes the current file; ^M again exits without writing.",
            ));
        }
        self.exiting = true;
        self.input.clear();
        self.request(Request::Exit);
        Ok(())
    }

    // ---- Helpers for commands ---------------------------------------------

    fn buffer_id(&self) -> BufferId {
        self.windows[self.current].buffer
    }

    pub(crate) fn text(&self) -> &Text {
        &self.buffers[self.buffer_id()].text
    }

    pub(crate) fn dot(&self) -> usize {
        let w = &self.windows[self.current];
        self.buffers[w.buffer].pos(w.dot)
    }

    pub(crate) fn set_dot(&mut self, pos: usize) {
        let w = &self.windows[self.current];
        let (b, d) = (w.buffer, w.dot);
        self.buffers[b].set_pos(d, pos);
    }

    pub(crate) fn top(&self) -> usize {
        let w = &self.windows[self.current];
        self.buffers[w.buffer].pos(w.top)
    }

    pub(crate) fn set_top(&mut self, pos: usize) {
        let w = &self.windows[self.current];
        let (b, t) = (w.buffer, w.top);
        self.buffers[b].set_pos(t, pos);
    }

    pub(crate) fn window_height(&self) -> usize {
        self.windows[self.current].height
    }

    pub(crate) fn dot_is_visible(&self) -> bool {
        window_shows(&self.buffers[self.buffer_id()], &self.windows[self.current])
    }

    fn apply(&mut self, change: Change) {
        let b = self.buffer_id();
        self.buffers[b].apply(&change);
        *self.revisions.entry(b).or_default() += 1;
    }

    // ---- Layout and drawing ------------------------------------------------

    /// Divides the screen between the windows: each gets its text rows and a
    /// mode line; the last row is the message line.
    fn layout(&mut self) {
        let rows = (self.height as usize).saturating_sub(1);
        let n = self.window_order.len().max(1);
        let each = (rows / n).saturating_sub(1).max(1);
        for (i, &w) in self.window_order.iter().enumerate() {
            let height = if i + 1 == n {
                rows.saturating_sub((each + 1) * (n - 1) + 1).max(1)
            } else {
                each
            };
            self.windows[w].height = height;
        }
    }

    /// After each event: keep every window's top at a line start, and recentre
    /// any window whose cursor has left it, placing the cursor line
    /// `(height-1)/2` rows from the top (`SCREEN.RAT:128-137`).
    fn adjust_windows(&mut self) {
        for &w in &self.window_order {
            let win = &self.windows[w];
            let buffer = &mut self.buffers[win.buffer];
            let top = buffer.text.bol(buffer.pos(win.top));
            buffer.set_pos(win.top, top);
            if !window_shows(buffer, win) {
                let line = buffer.text.line_of(buffer.pos(win.dot));
                let top_line = line.saturating_sub((win.height.saturating_sub(1)) / 2);
                let top = buffer.text.line_start(top_line);
                buffer.set_pos(win.top, top);
            }
        }
    }

    /// The screen as it should look now.
    pub fn render(&self) -> Frame {
        let width = self.width as usize;
        let mut rows: Vec<Row> = Vec::with_capacity(self.height as usize);
        let mut cursor = (0, 0);
        for &w in &self.window_order {
            let win = &self.windows[w];
            let buffer = &self.buffers[win.buffer];
            let text = &buffer.text;
            let dot = buffer.pos(win.dot);
            let dot_line = text.line_of(dot);
            let top_line = text.line_of(buffer.pos(win.top));
            for i in 0..win.height {
                let line = top_line + i;
                let mut layout = LineLayout::new(width);
                if line < text.line_count() && buffer.load_state != LoadState::Reading {
                    let start = text.line_start(line);
                    // Enough characters to fill the row, with room for
                    // combining marks.
                    let s: String = text.line_chars(line, 0).take(width * 8 + 64).collect();
                    let mut pos = start;
                    for g in s.graphemes(true) {
                        if layout.is_full() {
                            break;
                        }
                        let n = g.chars().count();
                        if line == dot_line && dot >= pos && dot < pos + n {
                            layout.mark_cursor();
                        }
                        layout.push_grapheme(g);
                        pos += n;
                    }
                }
                if line == dot_line {
                    layout.mark_cursor();
                }
                if w == self.current
                    && let Some(col) = layout.cursor
                {
                    cursor = (col as u16, rows.len() as u16);
                }
                rows.push(layout.into_row());
            }
            rows.push(self.mode_line(buffer, width, w == self.current));
        }
        while rows.len() + 1 < self.height as usize {
            rows.push(Row::default());
        }
        rows.push(plain_row(&self.message, width, Style::Message, false));
        rows.truncate(self.height as usize);
        Frame {
            width: self.width,
            height: self.height,
            rows,
            cursor,
        }
    }

    fn mode_line(&self, buffer: &Buffer, width: usize, current: bool) -> Row {
        let prefix = match self.mode {
            Mode::Insert if current => "<I> ",
            Mode::Overstrike if current => "<O> ",
            _ => "",
        };
        let modified = if buffer.modified { " *" } else { "" };
        let left = format!("{prefix}{}{modified}", buffer.name);
        let mut right = buffer.format.encoding.name().to_string();
        if buffer.format.line_ending == encoding::LineEnding::Crlf {
            right.push_str(" CRLF");
        }
        if buffer.format.bom {
            right.push_str(" BOM");
        }
        let (lw, rw) = (left.chars().count(), right.chars().count());
        let text = if lw + rw + 2 <= width {
            format!("{left}{}{right} ", " ".repeat(width - lw - rw - 1))
        } else {
            left
        };
        plain_row(&text, width, Style::ModeLine, true)
    }

    // ---- For tests and front ends -----------------------------------------

    /// The current buffer's text.
    pub fn current_text(&self) -> String {
        self.text().to_string()
    }

    /// The cursor position in the current buffer, in characters.
    pub fn cursor_position(&self) -> usize {
        self.dot()
    }
}

enum Outcome {
    Read(Result<Vec<u8>, IoError>),
    Written(Result<(), IoError>),
}

/// Whether the window shows its cursor (the original's `q_sc_dot_is_visible`).
fn window_shows(buffer: &Buffer, win: &Window) -> bool {
    let (dot, top) = (buffer.pos(win.dot), buffer.pos(win.top));
    if top > dot {
        return false;
    }
    let text = &buffer.text;
    text.line_of(dot) - text.line_of(top) < win.height
}
