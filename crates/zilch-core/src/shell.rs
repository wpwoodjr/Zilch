//! Shell commands (the original's DCL commands, `DCL.RAT`; `KEY1.BND:314-317`).
//!
//! `xdcl` runs a command and appends its output to the "Session log" buffer
//! as it arrives, while editing goes on (the original's mailbox mode,
//! `DCL.RAT:54-114`, `IOBUFFER.RAT:318-345`); with no command, it starts an
//! interactive shell whose output is shown and also goes to the log
//! (`DCL.RAT:84-104`). `dcl` hands the terminal to an interactive shell
//! (`DCL.RAT:8-52`). The shell in the log itself is in `log_shell.rs`.

use crate::buffer::{Buffer, BufferId};
use crate::commands::{CommandError, CommandResult};
use crate::editor::Editor;
use crate::prompt::Purpose;
use crate::requests::{IoError, Request, RequestId};
use crate::window::WindowId;

pub const SESSION_LOG: &str = "Session log";

/// The command running, and the buffer its output goes to.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Running {
    pub id: RequestId,
    pub buffer: BufferId,
}

impl Editor {
    /// The answer to `xdcl`'s "$ ". An empty answer starts a shell whose
    /// output goes to the log too.
    pub(crate) fn shell_command_answer(&mut self, command: &str) -> CommandResult {
        let interactive = command.trim().is_empty();
        let command = if interactive { "" } else { command };
        if self.command.is_some() {
            return Err(CommandError::msg(
                "A command is still running; ^C stops it.",
            ));
        }
        if self.log_shell.is_some() {
            return Err(CommandError::msg(
                "A shell is running in the Session log: type commands there.",
            ));
        }
        let start = self.current;
        let w = self.log_window()?;
        // To show what it writes.
        self.open_window(w, usize::MAX);
        let b = self.windows[w].buffer;
        let len = self.buffers[b].len();
        let mut text = String::new();
        if len > 0 && self.buffers[b].text.char_at(len - 1) != Some('\n') {
            text.push('\n');
        }
        let line = len + text.chars().count();
        text.push_str("$ ");
        text.push_str(command);
        text.push('\n');
        self.append_to_log(b, &text);
        // The command's line at the top of the window, the output below it
        // (DCL.RAT:106-107); then back to where the user was (:108-110).
        let window = &self.windows[w];
        let (dot, top) = (window.dot, window.top);
        let buffer = &mut self.buffers[b];
        buffer.set_pos(dot, line);
        buffer.set_pos(top, line);
        let id = self.new_request_id();
        if interactive {
            // Afterwards the cursor is in the log (DCL.RAT:84-107).
            self.requests.push(Request::Shell { log: Some(id) });
            self.requests.push(Request::Redraw);
        } else {
            self.current = start;
            self.requests.push(Request::RunCommand {
                id,
                command: command.to_string(),
            });
        }
        self.command = Some(Running { id, buffer: b });
        Ok(())
    }

    /// A window on this page showing the Session log, else a new one
    /// (`BUFFER.RAT:116-130`). New: the log starts in readonly mode, and stays
    /// in the mode it's put in after that.
    pub(crate) fn log_window(&mut self) -> Result<WindowId, CommandError> {
        if let Some(w) = self
            .all_windows()
            .into_iter()
            .find(|&w| self.buffers[self.windows[w].buffer].name == SESSION_LOG)
        {
            return Ok(w);
        }
        if self.buffer_named(SESSION_LOG).is_none() {
            let b = self.add_buffer(Buffer::new(SESSION_LOG, None));
            self.start_readonly(b);
        }
        self.visit_buffer_answer(SESSION_LOG, crate::prompt::Where::Below)?;
        Ok(self.current)
    }

    /// Adds text to the end of the log. Windows whose cursor was at the end
    /// follow it. The log stays unmodified (`DCL.RAT:105`).
    fn append_to_log(&mut self, b: BufferId, text: &str) {
        let buffer = &mut self.buffers[b];
        let end = buffer.len();
        buffer.undo.seal(None);
        buffer.apply(
            &crate::buffer::Change::Insert {
                at: end,
                text: text.to_string(),
            },
            end,
        );
        let token = buffer.undo.mark_save_point();
        buffer.undo.saved_at(token);
        let new_end = buffer.len();
        let followers: Vec<_> = self
            .windows
            .values()
            .filter(|w| w.buffer == b && self.buffers[b].pos(w.dot) == end)
            .map(|w| w.dot)
            .collect();
        for dot in followers {
            self.buffers[b].set_pos(dot, new_end);
        }
    }

    pub(crate) fn command_output(&mut self, id: RequestId, text: &str) {
        if let Some(r) = self.command
            && r.id == id
            && self.buffers.contains_key(r.buffer)
        {
            let text = text.replace("\r\n", "\n").replace('\r', "");
            self.append_to_log(r.buffer, &text);
        }
    }

    pub(crate) fn command_finished(&mut self, id: RequestId, result: Result<Option<i32>, IoError>) {
        let error = result.as_ref().err().map(|e| e.message.as_str());
        if self.shell_finished(id, error) {
            return;
        }
        let Some(r) = self.command.filter(|r| r.id == id) else {
            return;
        };
        self.command = None;
        if !self.buffers.contains_key(r.buffer) {
            return;
        }
        let len = self.buffers[r.buffer].len();
        if len > 0 && self.buffers[r.buffer].text.char_at(len - 1) != Some('\n') {
            self.append_to_log(r.buffer, "\n");
        }
        match result {
            Ok(Some(0)) => {}
            Ok(Some(status)) => self.message = format!("The command ended with status {status}."),
            Ok(None) => self.message = "The command was stopped.".to_string(),
            Err(e) => self.message = format!("Can't run the command: {}", e.message),
        }
    }

    /// `^C` while a command runs.
    pub(crate) fn stop_command(&mut self) -> bool {
        match self.command {
            Some(r) => {
                self.requests.push(Request::StopCommand { id: r.id });
                true
            }
            None => false,
        }
    }

    /// Whether a shell command is running.
    pub fn command_running(&self) -> bool {
        self.command.is_some()
    }
}

/// `xdcl`
pub fn execute_dcl_command(e: &mut Editor) -> CommandResult {
    e.ask("$ ", Purpose::ShellCommand);
    Ok(())
}

/// `dcl`: an interactive shell; the screen is redrawn after.
pub fn enter_dcl(e: &mut Editor) -> CommandResult {
    e.requests.push(Request::Shell { log: None });
    e.requests.push(Request::Redraw);
    Ok(())
}
