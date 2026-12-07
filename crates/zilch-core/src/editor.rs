//! The editor: owns everything and reacts to events (plan sections 3.1, 3.3).

use crate::bindings::{Action, Bindings, Lookup, Mode};
use crate::buffer::{Buffer, BufferId, Change, LoadState};
use crate::column;
use crate::commands::{self, CommandError, CommandResult, CountRule};
use crate::encoding;
use crate::keys::{Key, Named};
use crate::prompt::{Prompt, Purpose, Recall, is_yes};
use crate::requests::{IoError, IoErrorKind, Request, RequestId, Response};
use crate::screen::{Frame, LineLayout, Row, Style, columns, plain_row};
use crate::text::Text;
use crate::window::{Window, WindowId};
use slotmap::SlotMap;
use std::collections::{HashMap, VecDeque};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// The standard bindings, built in (plan section 3.6).
pub const DEFAULT_BINDINGS: &str = include_str!("../../../bindings/default.bnd");

/// Input waiting to be processed. Typed keys, macro keys and pastes share one
/// queue, which waits while a request is outstanding.
#[derive(Clone, Debug)]
enum Input {
    Key(Key, Origin),
    Paste(String),
}

/// Where a key came from. A typed key in control mode starts a new undo
/// group; keys from a macro don't, so a macro run undoes in one step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Origin {
    Typed,
    Macro,
}

/// What to do when a request's response arrives. Holds only IDs, which are
/// checked again when it resumes.
#[derive(Clone, Debug)]
enum Pending {
    Load(BufferId),
    Save {
        buffer: BufferId,
        /// The undo state being written, for marking the save point.
        token: u64,
        then: Then,
    },
}

/// What to do after a successful write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Then {
    Nothing,
    /// Carry on exiting: check the other modified files.
    ExitCheckOthers,
    /// Write the next modified file, then exit if `exit`.
    WriteAll {
        exit: bool,
    },
}

/// A command that reads the next key itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReadNext {
    /// Insert-mode `\`: insert the next character as it is (the original's
    /// `mp_get_mapping` with no template for it). Rubout cancels.
    InsertLiteral,
    /// Prompt `\`: the next character as it is, `@` for NUL, or an octal
    /// code.
    PromptQuote,
    PromptOctal(u32),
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
    /// Whether the first key of `prefix` was typed.
    prefix_typed: bool,
    /// The last key of the command being run (the original's
    /// `pu_last_key_struck`), for self-inserting commands.
    last_key: Key,
    read_next: Option<ReadNext>,
    prompt: Option<Prompt>,
    recall: Recall,
    /// The column `u` and `i` keep to while they're repeated (the original's
    /// `hugcol`); `usize::MAX` for the end of the line.
    hug: Option<usize>,
    /// Where the cursor was when the current undo group began.
    group_start: Option<(BufferId, usize)>,
    message: String,
    requests: Vec<Request>,
    pending: HashMap<RequestId, Pending>,
    next_request: u64,
    width: u16,
    height: u16,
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
            prefix_typed: false,
            last_key: Key::Char('\0'),
            read_next: None,
            prompt: None,
            recall: Recall::default(),
            hug: None,
            group_start: None,
            message: String::new(),
            requests: Vec::new(),
            pending: HashMap::new(),
            next_request: 1,
            width,
            height,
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
        // Prompt recall starts with the file names (the original's
        // `pr_add_to_recall`).
        self.recall.add(&paths.join(" "));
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
        if self.buffers[old].is_empty() && !self.buffers[old].is_modified() && old != id {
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
        self.input.push_back(Input::Key(key, Origin::Typed));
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
                Input::Key(k, origin) => self.dispatch(k, origin),
                Input::Paste(text) => self.paste(&text),
            }
        }
        self.adjust_windows();
    }

    fn dispatch(&mut self, key: Key, origin: Origin) {
        if let Some(r) = self.read_next.take() {
            self.read_next_key(r, key, origin);
            return;
        }
        if self.prefix.is_empty() {
            self.prefix_typed = origin == Origin::Typed;
        }
        self.prefix.push(key);
        let action = match self.bindings.lookup(self.mode, &self.prefix) {
            Lookup::Prefix => return,
            Lookup::Found(a) => Some(a.clone()),
            Lookup::Unbound => match self.prefix.last() {
                // A character beyond ASCII with no binding of its own uses the
                // binding for <NonASCII>, such as self-insert.
                Some(&Key::Char(c)) if !c.is_ascii() && !c.is_control() => {
                    let mut keys = self.prefix.clone();
                    keys.pop();
                    keys.push(Key::Named(Named::NonAscii));
                    match self.bindings.lookup(self.mode, &keys) {
                        Lookup::Found(a) => Some(a.clone()),
                        _ => None,
                    }
                }
                _ => None,
            },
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
            let n = self
                .count
                .unwrap_or(0)
                .saturating_mul(10)
                .saturating_add(d as usize);
            self.count = Some(n);
            self.message = format!("Repeat count: {n}");
            return;
        }
        // Each command typed in control mode is one undo group. In insert
        // and overstrike modes a group is a line (see `in_newline`).
        if self.prefix_typed && matches!(self.mode, Mode::Control | Mode::User(_)) {
            self.seal_groups();
        }
        self.last_key = key;
        let count = self.count.take();
        self.message.clear();
        let result = self.run_action(&action, count);
        if let Action::Command(name) = &action
            && !KEEPS_HUG_COLUMN.contains(&name.as_str())
        {
            self.hug = None;
        }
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
                        self.input.push_front(Input::Key(k, Origin::Macro));
                    }
                }
                Ok(())
            }
            Action::UserMode(_) | Action::Udk(_) | Action::UdkReplace(_) => {
                Err(CommandError::msg("Not implemented yet."))
            }
        }
    }

    fn read_next_key(&mut self, r: ReadNext, key: Key, origin: Origin) {
        let result = match (r, key) {
            (ReadNext::InsertLiteral, Key::Char('\x7f')) => Ok(()),
            (ReadNext::InsertLiteral, Key::Char(c)) => {
                self.insert_text(&c.to_string());
                Ok(())
            }
            (ReadNext::PromptQuote, Key::Char('@')) => self.prompt_insert('\0'),
            (ReadNext::PromptQuote, Key::Char(c)) if c.is_digit(8) => {
                self.read_next = Some(ReadNext::PromptOctal(c.to_digit(8).unwrap_or(0)));
                Ok(())
            }
            (ReadNext::PromptQuote, Key::Char(c)) => self.prompt_insert(c),
            (ReadNext::PromptOctal(n), Key::Char(c)) if c.is_digit(8) => {
                let n = (n * 8 + c.to_digit(8).unwrap_or(0)).min(0x10FFFF);
                self.read_next = Some(ReadNext::PromptOctal(n));
                Ok(())
            }
            (ReadNext::PromptOctal(n), _) => {
                let r = self.prompt_insert(char::from_u32(n).unwrap_or('\u{FFFD}'));
                // The key that ended the number is a command of its own.
                self.dispatch(key, origin);
                r
            }
            _ => Err(CommandError::bell()),
        };
        if let Err(e) = result {
            self.fail(e);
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
        self.read_next = None;
        self.input.clear();
    }

    /// Pasted text goes into the prompt when one is showing, and otherwise
    /// into the buffer at the cursor.
    fn paste(&mut self, text: &str) {
        if let Some(p) = &mut self.prompt {
            for c in text.chars().filter(|&c| c != '\n') {
                p.insert(c);
            }
            return;
        }
        if self.mode == Mode::Control {
            self.seal_groups();
        }
        self.insert_text(text);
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
                    token,
                    then,
                },
                Outcome::Written(result),
            ) => {
                let Some(buffer) = self.buffers.get_mut(b) else {
                    return;
                };
                let path = buffer.path.clone().unwrap_or_default();
                match result {
                    Ok(()) => {
                        buffer.undo.saved_at(token);
                        self.message = format!("Wrote {path}");
                        let next = match then {
                            Then::Nothing => Ok(()),
                            Then::ExitCheckOthers => self.exit_check_others(),
                            Then::WriteAll { exit } => self.write_next_modified(exit),
                        };
                        if let Err(e) = next {
                            self.fail(e);
                        }
                    }
                    Err(e) => {
                        self.fail(CommandError::msg(format!(
                            "Can't write {path}: {}",
                            e.message
                        )));
                    }
                }
            }
            _ => {}
        }
    }

    // ---- File commands -----------------------------------------------------

    pub(crate) fn write_current_buffer(&mut self) -> CommandResult {
        self.write_buffer(self.buffer_id(), Then::Nothing)
    }

    fn write_buffer(&mut self, b: BufferId, then: Then) -> CommandResult {
        let buffer = &mut self.buffers[b];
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
        let token = buffer.undo.mark_save_point();
        let id = self.new_request_id();
        self.requests.push(Request::WriteFile { id, path, bytes });
        self.pending.insert(
            id,
            Pending::Save {
                buffer: b,
                token,
                then,
            },
        );
        Ok(())
    }

    /// Writes every modified file, one after another (`wa`, and `^Q` with
    /// `exit`). A failed write stops it.
    pub(crate) fn write_all_modified(&mut self, exit: bool) -> CommandResult {
        self.write_next_modified(exit)
    }

    fn write_next_modified(&mut self, exit: bool) -> CommandResult {
        let next = self
            .buffers
            .iter()
            .find(|(_, b)| b.path.is_some() && b.is_modified())
            .map(|(id, _)| id);
        match next {
            Some(b) => self.write_buffer(b, Then::WriteAll { exit }),
            None if exit => {
                self.finish_exit();
                Ok(())
            }
            None => Ok(()),
        }
    }

    /// Exit (`^M`): offers to save the current file, then asks before
    /// abandoning other modified files (`EDIT.RAT:187-205`). Buffers without
    /// a file name only count when they're the current one.
    pub(crate) fn exit_command(&mut self) -> CommandResult {
        let b = self.buffer_id();
        if self.buffers[b].is_modified() {
            self.ask("Save file [y]? ", Purpose::ExitSave(b));
            Ok(())
        } else {
            self.exit_check_others()
        }
    }

    fn exit_check_others(&mut self) -> CommandResult {
        let current = self.buffer_id();
        let others = self
            .buffers
            .iter()
            .any(|(id, b)| id != current && b.path.is_some() && b.is_modified());
        if others {
            self.ask("Modified files exist; exit [n]? ", Purpose::ExitConfirm);
        } else {
            self.finish_exit();
        }
        Ok(())
    }

    fn finish_exit(&mut self) {
        self.exiting = true;
        self.input.clear();
        self.request(Request::Exit);
    }

    // ---- Prompts -----------------------------------------------------------

    /// Shows a prompt; the answer goes to [`Self::answered`].
    fn ask(&mut self, label: &str, purpose: Purpose) {
        let mode = self.mode;
        self.prompt = Some(Prompt::new(label, purpose, mode, &self.recall));
        self.mode = Mode::Prompt;
    }

    pub(crate) fn prompt_mut(&mut self) -> Result<&mut Prompt, CommandError> {
        self.prompt.as_mut().ok_or_else(CommandError::bell)
    }

    pub(crate) fn prompt_insert(&mut self, c: char) -> CommandResult {
        self.prompt_mut()?.insert(c);
        Ok(())
    }

    pub(crate) fn prompt_recall(&mut self, previous: bool) -> CommandResult {
        let recall = &self.recall;
        let p = self.prompt.as_mut().ok_or_else(CommandError::bell)?;
        if previous {
            p.recall_previous(recall);
        } else {
            p.recall_next(recall);
        }
        Ok(())
    }

    pub(crate) fn prompt_quote(&mut self) -> CommandResult {
        self.prompt_mut()?;
        self.read_next = Some(ReadNext::PromptQuote);
        Ok(())
    }

    /// Ends the prompt: with the answer (Return), or `None` if aborted (`^G`).
    pub(crate) fn finish_prompt(&mut self, accept: bool) -> CommandResult {
        let p = self.prompt.take().ok_or_else(CommandError::bell)?;
        self.mode = p.return_mode;
        let answer = p.answer();
        if accept {
            self.recall.add(&answer);
            self.answered(p.purpose, Some(answer))
        } else {
            self.answered(p.purpose, None)?;
            Err(CommandError::msg("Aborted."))
        }
    }

    fn answered(&mut self, purpose: Purpose, answer: Option<String>) -> CommandResult {
        let Some(answer) = answer else {
            return Ok(());
        };
        match purpose {
            Purpose::ExitSave(b) => {
                if !is_yes(&answer, true) {
                    self.exit_check_others()
                } else if self.buffers.contains_key(b) {
                    self.write_buffer(b, Then::ExitCheckOthers)
                } else {
                    Err(CommandError::bell())
                }
            }
            Purpose::ExitConfirm => {
                if is_yes(&answer, false) {
                    self.finish_exit();
                }
                Ok(())
            }
        }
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
        let cursor = match self.group_start {
            Some((gb, c)) if gb == b => c,
            _ => self.dot(),
        };
        self.buffers[b].apply(&change, cursor);
    }

    /// Deletes `start..end` in the current buffer.
    pub(crate) fn delete(&mut self, start: usize, end: usize) {
        self.apply(Change::Delete { start, end });
    }

    /// Inserts text at the cursor and moves the cursor past it (the
    /// original's `insert_string`).
    pub(crate) fn insert_text(&mut self, text: &str) {
        let at = self.dot();
        self.apply(Change::Insert {
            at,
            text: text.to_string(),
        });
        self.set_dot(at + text.chars().count());
    }

    /// Deletes `start..end` into the `kill` buffer, replacing what was there
    /// (the original's `delete_region_to_buffer("kill", ...)`).
    pub(crate) fn kill(&mut self, start: usize, end: usize) {
        let killed = self.text().slice_string(start..end);
        self.delete(start, end);
        let kill = match self.buffers.iter().find(|(_, b)| b.name == "kill") {
            Some((id, _)) => id,
            None => self.buffers.insert(Buffer::new("kill", None)),
        };
        self.buffers[kill].set_text(&killed, Default::default());
    }

    /// The text of a named buffer such as `kill`.
    pub fn buffer_text(&self, name: &str) -> Option<String> {
        self.buffers
            .values()
            .find(|b| b.name == name)
            .map(|b| b.text.to_string())
    }

    /// Closes the open undo group in every buffer; the next edit starts a
    /// new one, returning the cursor to where it is now when undone.
    pub(crate) fn seal_groups(&mut self) {
        let current = self.buffer_id();
        let dot = self.dot();
        for (id, b) in self.buffers.iter_mut() {
            b.undo.seal((id == current).then_some(dot));
        }
        self.group_start = Some((current, dot));
    }

    pub(crate) fn undo(&mut self) -> CommandResult {
        self.seal_groups();
        let b = self.buffer_id();
        let dot = self.buffers[b]
            .undo()
            .ok_or_else(|| CommandError::msg("Nothing to undo."))?;
        self.set_dot(dot);
        self.group_start = Some((b, dot));
        Ok(())
    }

    pub(crate) fn redo(&mut self) -> CommandResult {
        self.seal_groups();
        let b = self.buffer_id();
        let dot = self.buffers[b]
            .redo()
            .ok_or_else(|| CommandError::msg("Nothing to redo."))?;
        self.set_dot(dot);
        self.group_start = Some((b, dot));
        Ok(())
    }

    pub(crate) fn mode(&self) -> Mode {
        self.mode
    }

    pub(crate) fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
    }

    pub(crate) fn last_key(&self) -> Key {
        self.last_key
    }

    pub(crate) fn read_literal(&mut self) {
        self.read_next = Some(ReadNext::InsertLiteral);
    }

    pub(crate) fn hug(&self) -> Option<usize> {
        self.hug
    }

    pub(crate) fn set_hug(&mut self, col: usize) {
        self.hug = Some(col);
    }

    pub(crate) fn indent(&self) -> usize {
        self.buffers[self.buffer_id()].indent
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
            // In insert mode the rest of the cursor's line is shown on the
            // row below, starting at the cursor's column, as the original
            // did by inserting a line break and indentation while you typed
            // (`INSERT.RAT:31-48`). Here only the screen changes, never the
            // text.
            let split = w == self.current && self.edit_mode() == Mode::Insert;
            let mut segments = Vec::with_capacity(win.height);
            let mut line = top_line;
            while segments.len() < win.height {
                if line >= text.line_count() || buffer.load_state == LoadState::Reading {
                    segments.push(None);
                } else if split && line == dot_line {
                    let start = text.line_start(line);
                    segments.push(Some((start, dot, 0, true)));
                    let indent = column::column_of(text, dot);
                    segments.push(Some((dot, text.eol(dot), indent, false)));
                } else {
                    let start = text.line_start(line);
                    segments.push(Some((start, text.eol(start), 0, line == dot_line)));
                }
                line += 1;
            }
            segments.truncate(win.height);
            for seg in segments {
                let mut layout = LineLayout::new(width);
                let mut has_cursor = false;
                if let Some((start, end, indent, with_cursor)) = seg {
                    has_cursor = with_cursor;
                    for _ in 0..indent.min(width) {
                        layout.push_grapheme(" ");
                    }
                    // Enough characters to fill the row, with room for
                    // combining marks.
                    let line = text.line_of(start);
                    let s: String = text
                        .line_chars(line, start - text.line_start(line))
                        .take((end - start).min(width * 8 + 64))
                        .collect();
                    let mut pos = start;
                    for g in s.graphemes(true) {
                        if layout.is_full() {
                            break;
                        }
                        let n = g.chars().count();
                        if with_cursor && dot >= pos && dot < pos + n {
                            layout.mark_cursor();
                        }
                        layout.push_grapheme(g);
                        pos += n;
                    }
                }
                if has_cursor {
                    layout.mark_cursor();
                }
                if w == self.current
                    && has_cursor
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
        match &self.prompt {
            Some(p) => {
                let before: String = p.text[..p.cursor].iter().collect();
                let line = format!("{}{}", p.label, p.answer());
                let mut col = 0;
                for g in format!("{}{before}", p.label).graphemes(true) {
                    col += columns(g, col).max(1);
                }
                cursor = (
                    col.min(width.saturating_sub(1)) as u16,
                    self.height.saturating_sub(1),
                );
                rows.push(plain_row(&line, width, Style::Message, false));
            }
            None => rows.push(plain_row(&self.message, width, Style::Message, false)),
        }
        rows.truncate(self.height as usize);
        Frame {
            width: self.width,
            height: self.height,
            rows,
            cursor,
        }
    }

    /// The mode for editing text: under a prompt, the mode it returns to.
    fn edit_mode(&self) -> Mode {
        self.prompt.as_ref().map_or(self.mode, |p| p.return_mode)
    }

    fn mode_line(&self, buffer: &Buffer, width: usize, current: bool) -> Row {
        let prefix = match self.edit_mode() {
            Mode::Insert if current => "<I> ",
            Mode::Overstrike if current => "<O> ",
            _ => "",
        };
        let modified = if buffer.is_modified() { " *" } else { "" };
        let left = format!("{prefix}{}{modified}", buffer.name);
        let mut right = buffer.format.encoding.name().to_string();
        if buffer.format.line_ending == encoding::LineEnding::Crlf {
            right.push_str(" CRLF");
        }
        if buffer.format.bom {
            right.push_str(" BOM");
        }
        // Screen columns, not characters: names can hold wide characters.
        let (lw, rw) = (left.width(), right.width());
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

/// Commands that keep the column for `u` and `i` (the original resets
/// `hugcol` after any other command, `KEY1.BND:72-76`).
const KEEPS_HUG_COLUMN: &[&str] = &[
    "next_line_and_hug_column",
    "previous_line_and_hug_column",
    "repeat_count",
    "start_remembering",
    "stop_remembering",
];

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
