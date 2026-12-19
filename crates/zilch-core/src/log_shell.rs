//! New: a shell in the Session log (`session_shell`), as Emacs's `M-x shell`:
//! the cursor goes to the end of the log, after the shell's prompt, and Return
//! sends what's typed there to a shell that stays running. The front end runs
//! it, through a pseudo-terminal where it can
//! ([`Editor::set_shell_in_log`]); elsewhere the command asks for a line to
//! run, as the original's `xdcl` does.
//!
//! The log's text is in two parts: what the shell wrote, which can't be
//! changed, and after it what's typed for it. What's sent is taken out
//! again when the shell next writes something, as it's the shell that repeats
//! it in the log (or doesn't, for a password).

use crate::bindings::Mode;
use crate::buffer::{BufferId, PosId};
use crate::commands::{CommandError, CommandResult};
use crate::editor::Editor;
use crate::prompt::Purpose;
use crate::requests::{Request, RequestId};
use crate::shell::SESSION_LOG;
use crate::undo::UndoLog;
use crate::window::WindowId;

/// `^C`, as a terminal sends it.
const INTERRUPT: &str = "\x03";

/// Going back through the commands sent, with Up and Down.
#[derive(Debug)]
struct Recall {
    /// What was typed before: only commands that start with it are shown, and
    /// it comes back after the last.
    typed: String,
    /// Which command is shown, and its text: another, or a change to it,
    /// begins again.
    index: usize,
    shown: String,
}

/// The shell in the log.
#[derive(Debug)]
pub(crate) struct LogShell {
    pub id: RequestId,
    pub buffer: BufferId,
    /// The end of what the shell wrote.
    end: PosId,
    /// The end of what's been sent to it since, and the start of what's
    /// being typed.
    sent: PosId,
    /// Where on its last line it writes next, in characters.
    column: usize,
    /// What's been sent: where the shell will have repeated it, and the text.
    commands: Vec<(PosId, String)>,
    /// It's reading a line without showing it: a password.
    hidden: bool,
    /// It has written something since it was last sent a password.
    heard: bool,
    /// The window and buffer it was last gone to from, to go back to.
    from: (Option<WindowId>, Option<BufferId>),
    recall: Option<Recall>,
}

/// What the last line becomes when `text` is written at `column` of it: the
/// lines finished, the last line and the column in it. A carriage return goes
/// back to its start and a backspace back one, for what follows to replace
/// what's there.
fn write_over(line: &str, column: usize, text: &str) -> (String, String, usize) {
    let mut line: Vec<char> = line.chars().collect();
    let mut column = column.min(line.len());
    let mut done = String::new();
    for c in text.chars() {
        match c {
            '\n' => {
                done.extend(line.drain(..));
                done.push('\n');
                column = 0;
            }
            '\r' => column = 0,
            '\x08' => column = column.saturating_sub(1),
            c if column < line.len() => {
                line[column] = c;
                column += 1;
            }
            c => {
                line.push(c);
                column += 1;
            }
        }
    }
    // Blanks left by wiping out what was there.
    if line[column..].iter().all(|&c| c == ' ') {
        line.truncate(column);
    }
    (done, line.into_iter().collect(), column)
}

impl Editor {
    /// Whether the front end can run a shell in the Session log
    /// ([`Request::StartShell`]).
    pub fn set_shell_in_log(&mut self, can: bool) {
        self.shell_in_log = can;
    }

    /// The shell, if the current buffer is its log.
    fn shell_here(&self) -> Option<&LogShell> {
        let b = self.buffer_id();
        self.log_shell.as_ref().filter(|s| s.buffer == b)
    }

    /// Where what's typed for the shell starts, if the current buffer is its
    /// log.
    pub(crate) fn shell_input(&self) -> Option<usize> {
        let s = self.shell_here()?;
        Some(self.buffers[s.buffer].pos(s.sent))
    }

    /// Where it starts, if it's on the cursor's line and before the cursor:
    /// there, the start of the line is after the prompt.
    pub(crate) fn shell_line_start(&self) -> Option<usize> {
        let (start, dot) = (self.shell_input()?, self.dot());
        (start < dot && self.text().bol(dot) <= start).then_some(start)
    }

    /// An error if text at `at` is the shell's, not what's typed for it.
    pub(crate) fn check_shell_text(&self, at: usize) -> CommandResult {
        match self.shell_input() {
            Some(start) if at < start => Err(CommandError::msg(
                "What's in the log already can't be changed while its shell runs.",
            )),
            _ => Ok(()),
        }
    }

    /// Before typing or pasting in the log: from what the shell wrote to
    /// what's typed for it.
    pub(crate) fn go_to_shell_input(&mut self) {
        let Some(start) = self.shell_input() else {
            return;
        };
        let dot = self.dot();
        if self
            .selection(self.current)
            .is_some_and(|(a, b)| a < b && a < start)
        {
            self.end_selection(self.current);
        }
        if dot < start {
            let same_line = self.text().bol(start) <= dot;
            self.set_dot(if same_line { start } else { self.text().len() });
        }
    }

    /// Whether being in the Session log means having a shell there: there can
    /// be one, and the bindings have a key for it, so not in `og-zilch`.
    fn log_has_shell(&self) -> bool {
        self.shell_in_log
            && self.log_shell.is_none()
            && self.command.is_none()
            && self.current_buffer_ref().name == SESSION_LOG
            && self
                .key_text(self.bindings.start, "session_shell")
                .is_some()
    }

    /// The log has been visited by its name, or from the buffer list: starts
    /// a shell if it has none. (Not on just moving into its window, which
    /// may have been left open to show how one failed.)
    pub(crate) fn log_visited(&mut self) -> CommandResult {
        match self.log_has_shell() {
            true => self.enter_session_shell(),
            false => Ok(()),
        }
    }

    /// The cursor is in another window or buffer: if it's the log of a
    /// restored session, which is empty as its text isn't saved, starts a
    /// shell.
    pub(crate) fn log_restored(&mut self) {
        let b = self.current_buffer_ref();
        if b.is_empty() && !b.like_terminal && self.log_has_shell() {
            // Only refused while a command runs.
            let _ = self.enter_session_shell();
        }
    }

    /// The window and buffer the cursor was in before the log.
    fn before_log(&self) -> (Option<WindowId>, Option<BufferId>) {
        let is_log = |b: BufferId| self.buffers.get(b).is_none_or(|b| b.name == SESSION_LOG);
        let here = (self.current, self.buffer_id());
        // Already there, if it was visited or is a restored session's.
        match [Some(here), self.focus]
            .into_iter()
            .flatten()
            .find(|&(w, b)| !is_log(b) && self.window_order.contains(&w))
        {
            Some((w, b)) => (Some(w), Some(b)),
            None => {
                let recent = [self.recent.0, self.recent.1].into_iter().flatten();
                (None, recent.into_iter().find(|&b| !is_log(b)))
            }
        }
    }

    /// Goes to the Session log, at the end, ready to type, starting a shell
    /// there if there isn't one.
    fn enter_session_shell(&mut self) -> CommandResult {
        if self.command.is_some() {
            return Err(CommandError::msg(
                "A command is still running; ^C stops it.",
            ));
        }
        if let Some(s) = &self.log_shell
            && !self.buffers.contains_key(s.buffer)
        {
            let id = s.id;
            self.requests.push(Request::StopCommand { id });
            self.log_shell = None;
        }
        let from = self.before_log();
        let w = match self.current_buffer_ref().name == SESSION_LOG {
            true => self.current,
            false => self.log_window()?,
        };
        self.current = w;
        self.end_selection(w);
        let b = self.windows[w].buffer;
        if self.log_shell.is_none() {
            let id = self.new_request_id();
            let columns = self.text_width(b);
            let buffer = &mut self.buffers[b];
            let len = buffer.len();
            if len > 0 && buffer.text.char_at(len - 1) != Some('\n') {
                buffer.append_unrecorded("\n");
            }
            buffer.undo = UndoLog::default();
            buffer.shell = true;
            buffer.like_terminal = true;
            let end = buffer.len();
            self.log_shell = Some(LogShell {
                id,
                buffer: b,
                end: buffer.new_position(end),
                sent: buffer.new_position(end),
                column: 0,
                commands: Vec::new(),
                hidden: false,
                heard: false,
                from,
                recall: None,
            });
            self.requests.push(Request::StartShell { id, columns });
        } else if let Some(s) = &mut self.log_shell
            && from.0.is_some()
        {
            s.from = from;
        }
        self.set_dot(self.text().len());
        // Ready to type: insert mode, where there is one.
        let mode = match self.bindings.has_mode(Mode::Insert) {
            true => Mode::Insert,
            false => self.bindings.start,
        };
        self.put_in_map(b, mode, None);
        Ok(())
    }

    fn send_to_shell(&mut self, text: String) {
        if let Some(s) = &self.log_shell {
            let (id, columns) = (s.id, self.text_width(s.buffer));
            self.requests
                .push(Request::ShellInput { id, text, columns });
        }
    }

    /// Return in the log: sends what's typed. On an earlier command, puts it
    /// there to run again; elsewhere in the log, just goes there. Whether
    /// there's a shell to send it to.
    pub(crate) fn shell_return(&mut self) -> bool {
        let Some(start) = self.shell_input() else {
            return false;
        };
        self.end_selection(self.current);
        let t = self.text();
        let (dot, len) = (self.dot(), t.len());
        if dot < t.bol(start) {
            let earlier = self.shell_command_at(dot);
            if let Some(command) = earlier {
                self.set_shell_input(&command);
            }
            self.set_dot(self.text().len());
            return true;
        }
        let typed = t.slice_string(start..len);
        self.set_dot(len);
        let b = self.buffer_id();
        let Some(s) = &mut self.log_shell else {
            return false;
        };
        let buffer = &mut self.buffers[b];
        if !typed.trim().is_empty() {
            let at = buffer.pos(s.end);
            s.commands.push((buffer.new_position(at), typed.clone()));
            if self.shell_commands.last() != Some(&typed) {
                self.shell_commands.push(typed.clone());
            }
        }
        s.recall = None;
        buffer.set_pos(s.sent, len);
        buffer.undo = UndoLog::default();
        self.send_to_shell(typed + "\n");
        true
    }

    /// Replaces what's typed for the shell, with the cursor after it.
    fn set_shell_input(&mut self, text: &str) {
        if let Some(start) = self.shell_input() {
            self.delete(start, self.text().len());
            self.set_dot(start);
            self.insert_text(text);
        }
    }

    /// Up or Down at the shell's prompt, as in a terminal: the command sent
    /// before, or after, that starts with what's typed. Not between the lines
    /// of something typed of several. Whether it was at the prompt, with
    /// somewhere to go.
    pub(crate) fn shell_recall(&mut self, next: bool) -> bool {
        let Some(start) = self.shell_input().filter(|_| !self.selecting) else {
            return false;
        };
        let recall = self.log_shell.as_mut().and_then(|s| s.recall.take());
        let t = self.text();
        let (dot, len) = (self.dot(), t.len());
        let input = t.slice_string(start..len);
        let recall = recall.filter(|r| r.shown == input);
        let on_its_edge = match next {
            true => recall.is_some() && t.eol(dot) == len,
            false => t.bol(dot) <= start && dot >= t.bol(start),
        };
        if !on_its_edge && (recall.is_none() || dot != len) {
            return false;
        }
        let commands = &self.shell_commands;
        let Recall { typed, index, .. } = recall.unwrap_or(Recall {
            typed: input.clone(),
            index: commands.len(),
            shown: String::new(),
        });
        let fits = |&i: &usize| commands[i].starts_with(&typed) && commands[i] != input;
        let found = match next {
            true => (index + 1..commands.len()).find(fits),
            false => (0..index).rev().find(fits),
        };
        let (index, shown) = match found {
            Some(i) => (i, commands[i].clone()),
            // Past the last, what was typed; before the first, it stays.
            None if next => (commands.len(), typed.clone()),
            None => (index, input.clone()),
        };
        if shown != input {
            self.end_selection(self.current);
            self.set_shell_input(&shown);
        } else {
            self.set_dot(len);
        }
        if let Some(s) = &mut self.log_shell
            && index < self.shell_commands.len()
        {
            s.recall = Some(Recall {
                typed,
                index,
                shown,
            });
        }
        true
    }

    /// The command sent on the line of `pos`, if the shell repeated it there.
    fn shell_command_at(&self, pos: usize) -> Option<String> {
        let s = self.shell_here()?;
        let buffer = &self.buffers[s.buffer];
        let t = &buffer.text;
        let line = t.bol(pos);
        let (_, command) = s.commands.iter().rev().find(|(p, command)| {
            let p = buffer.pos(*p);
            let end = (p + command.chars().count()).min(t.len());
            t.bol(p) == line && t.slice_string(p..end) == *command
        })?;
        Some(command.clone())
    }

    /// Whether the interrupt key is the shell's: in its log, with nothing
    /// selected for it to copy.
    pub(crate) fn interrupts_shell(&self) -> bool {
        self.shell_here().is_some()
            && !self.mode.is_fixed()
            && self.selection(self.current).is_none_or(|(a, b)| a == b)
    }

    /// `^C` in the log, as in a terminal: stops what the shell is running.
    /// What's typed stays, but isn't run.
    pub(crate) fn interrupt_shell(&mut self) {
        self.set_dot(self.text().len());
        let b = self.buffer_id();
        if let Some(s) = &mut self.log_shell {
            let buffer = &mut self.buffers[b];
            let len = buffer.len();
            if buffer.pos(s.end) == buffer.pos(s.sent) {
                s.column += len - buffer.pos(s.end);
                buffer.set_pos(s.end, len);
            }
            buffer.set_pos(s.sent, len);
            buffer.undo = UndoLog::default();
        }
        self.send_to_shell(INTERRUPT.to_string());
    }

    /// The shell wrote `text`; `hidden`: it's reading a line without showing
    /// it.
    pub(crate) fn shell_output(&mut self, id: RequestId, text: &str, hidden: bool) {
        let Some(s) = self.log_shell.as_mut().filter(|s| s.id == id) else {
            return;
        };
        s.hidden = hidden;
        if !text.is_empty() && self.buffers.contains_key(s.buffer) {
            s.heard = true;
            let buffer = &mut self.buffers[s.buffer];
            let (end, sent) = (buffer.pos(s.end), buffer.pos(s.sent));
            let bol = buffer.text.bol(end);
            let line = buffer.text.slice_string(bol..end);
            let (done, last, column) = write_over(&line, s.column, text);
            s.column = column;
            let new = done + &last;
            // What's the same stays, with the cursors in it.
            let same = line.chars().zip(new.chars()).take_while(|(a, b)| a == b);
            let same = same.count();
            let new: String = new.chars().skip(same).collect();
            // The tops of windows stay too, and where commands start: the
            // rest after what was sent goes along with what's typed.
            let mut stay: Vec<PosId> = s.commands.iter().map(|c| c.0).collect();
            let showing = self.windows.values().filter(|w| w.buffer == s.buffer);
            stay.extend(showing.map(|w| w.top));
            stay.extend(buffer.view.map(|v| v.1));
            buffer.replace_before(bol + same, sent, &new, &stay);
            buffer.set_pos(s.end, buffer.pos(s.sent));
            buffer.undo = UndoLog::default();
        }
        self.ask_shell_password();
    }

    /// The shell has ended: the log is for reading again, and its window
    /// closes, unless the shell ended by itself before it was sent anything,
    /// when why may be there to read. Whether it was the shell.
    pub(crate) fn shell_finished(&mut self, id: RequestId, error: Option<&str>) -> bool {
        let Some(s) = self.log_shell.take_if(|s| s.id == id) else {
            return false;
        };
        self.close_shell_password();
        if let Some(buffer) = self.buffers.get_mut(s.buffer) {
            let (end, sent) = (buffer.pos(s.end), buffer.pos(s.sent));
            let newline = match end > 0 && buffer.text.char_at(end - 1) != Some('\n') {
                true => "\n",
                false => "",
            };
            buffer.replace_before(end, sent, newline, &[]);
            buffer.undo = UndoLog::default();
            buffer.shell = false;
            let commands = s.commands.iter().map(|c| c.0);
            for p in commands.chain([s.end, s.sent]) {
                buffer.remove_position(p);
            }
            self.start_readonly(s.buffer);
        }
        let used = !s.commands.is_empty();
        if error.is_none() && used && self.close_log_window(&s) {
            self.message = "The shell has ended; its output is in the Session log.".into();
            return true;
        }
        self.message = match error {
            Some(e) => format!("Can't start a shell: {e}"),
            None => match self.key_text(self.bindings.start, "session_shell") {
                Some(key) => format!("The shell has ended; {key} starts another."),
                None => "The shell has ended.".into(),
            },
        };
        true
    }

    /// Closes the log's window on this page, going back to where the shell
    /// was gone to from if the cursor was in it. Not while a question or a
    /// menu is up there. Whether it did.
    fn close_log_window(&mut self, s: &LogShell) -> bool {
        let here = self.buffer_id() == s.buffer;
        if here && (self.mode.is_fixed() || self.menu.is_some()) {
            return false;
        }
        let shows = |w: &&WindowId| self.windows[**w].buffer == s.buffer;
        let Some(&w) = self.window_order.iter().find(shows) else {
            return false;
        };
        let (from, buffer) = s.from;
        let last = self.window_order.len() == 1;
        if from == Some(w) || last && (self.special.is_some() || self.pages.is_empty()) {
            // The log took the place of another buffer, or it's the last
            // window of all.
            let buffer = buffer.filter(|&b| self.buffers.contains_key(b));
            let buffer = buffer.unwrap_or_else(|| self.other_buffer(s.buffer));
            self.show_buffer(w, buffer);
        } else if self.delete_window(w).is_err() {
            return false;
        }
        if here && let Some(from) = from.filter(|w| self.window_order.contains(w)) {
            self.current = from;
        }
        self.check_focus();
        true
    }

    /// Asks for the password the shell is waiting for, once it has written
    /// what it's for, if the cursor's in its log.
    pub(crate) fn ask_shell_password(&mut self) {
        let Some(s) = &self.log_shell else {
            return;
        };
        if !s.hidden {
            self.close_shell_password();
            return;
        }
        if !s.heard
            || self.shell_here().is_none()
            || self.mode.is_fixed()
            || self.prompt.is_some()
            || self.menu.is_some()
        {
            return;
        }
        let buffer = &self.buffers[s.buffer];
        let end = buffer.pos(s.end);
        let label = buffer.text.slice_string(buffer.text.bol(end)..end);
        if !label.trim().is_empty() {
            self.ask(&label, Purpose::ShellPassword);
        }
    }

    /// The shell is no longer waiting for a password.
    fn close_shell_password(&mut self) {
        if let Some(p) = self
            .prompt
            .take_if(|p| matches!(p.purpose, Purpose::ShellPassword))
        {
            self.mode = p.return_mode;
        }
    }

    /// The password, or with none (Esc), `^C`, so the command asking stops.
    pub(crate) fn shell_password_answer(&mut self, password: Option<&str>) {
        if let Some(s) = &mut self.log_shell {
            s.heard = false;
        }
        self.send_to_shell(match password {
            Some(p) => format!("{p}\n"),
            None => INTERRUPT.to_string(),
        });
    }
}

/// `session_shell`
pub fn session_shell(e: &mut Editor) -> CommandResult {
    match e.shell_in_log {
        true => e.enter_session_shell(),
        false => crate::shell::execute_dcl_command(e),
    }
}

#[cfg(test)]
mod tests {
    use super::write_over;

    fn over(line: &str, column: usize, text: &str) -> (String, String, usize) {
        write_over(line, column, text)
    }

    #[test]
    fn writing_over_the_last_line() {
        let s = |a: &str, b: &str, c| (a.to_string(), b.to_string(), c);
        assert_eq!(over("$ ", 2, "ls\r\na\r\n$ "), s("$ ls\na\n", "$ ", 2));
        // Progress, on one line.
        assert_eq!(over("10%", 3, "\r20%\r30%"), s("", "30%", 3));
        assert_eq!(over("100 left", 8, "\r9"), s("", "900 left", 1));
        // Wiped out with spaces, in pieces.
        assert_eq!(over("busy", 4, "\r    \r"), s("", "", 0));
        assert_eq!(over("ab", 2, "\x08 \x08"), s("", "a", 1));
        // A line break goes after the whole line, wherever the column is.
        assert_eq!(over("abc", 0, "\nd"), s("abc\n", "d", 1));
    }
}
