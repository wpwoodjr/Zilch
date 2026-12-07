//! Keyboard macro files and start-up keys (the original's `xw`, `xg`,
//! `/MACROS` and `/INITIALIZE`; `KEY1.BND:257-286`, `MACRO.RAT:122-160`,
//! `EDIT.RAT:371-388`). A macro file holds all ten macros, as JSON in the
//! session's notation.

use crate::bindings::parse_notation;
use crate::commands::{CommandError, CommandResult};
use crate::editor::{Editor, Input, Origin, Pending};
use crate::prompt::Purpose;
use crate::requests::{IoError, IoErrorKind, Request};
use crate::session::{MacroPart, macro_body, macro_parts};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct MacroFile {
    version: u32,
    #[serde(default)]
    macros: BTreeMap<u8, Vec<MacroPart>>,
}

impl Editor {
    /// The file `xw` and `xg` use when the answer is empty, and that's read
    /// at start-up (the original's `sys$login:zilch.macros`).
    pub fn set_macro_file(&mut self, path: &str) {
        self.macro_file = Some(path.to_string());
    }

    /// Reads the macro file, if there is one, at start-up.
    pub fn read_macro_file(&mut self) {
        if let Some(path) = self.macro_file.clone() {
            self.request_macro_read(path, true);
        }
    }

    /// Runs keys, in bindings-file notation, as if typed (`--init`; the
    /// original's `/INITIALIZE`). `#` starts a comment.
    pub fn run_keys(&mut self, notation: &str) {
        for line in notation.lines() {
            for k in parse_notation(line) {
                self.input.push_back(Input::Key(k, Origin::Macro));
            }
        }
        self.process_input();
    }

    fn request_macro_read(&mut self, path: String, at_start: bool) {
        let id = self.new_request_id();
        self.requests.push(Request::ReadFile {
            id,
            path: path.clone(),
        });
        self.pending
            .insert(id, Pending::ReadMacros { path, at_start });
    }

    /// The answer to `xw` or `xg`: a file, or the default for an empty
    /// answer. A file named becomes the default.
    pub(crate) fn macro_file_answer(&mut self, answer: &str, write: bool) -> CommandResult {
        let path = if answer.is_empty() {
            self.macro_file
                .clone()
                .ok_or_else(|| CommandError::msg("No macro file."))?
        } else {
            answer.to_string()
        };
        if write {
            let file = MacroFile {
                version: 1,
                macros: self
                    .keyboard_macros
                    .iter()
                    .enumerate()
                    .filter_map(|(i, m)| m.as_ref().map(|b| (i as u8, macro_parts(b))))
                    .collect(),
            };
            let mut json = serde_json::to_string_pretty(&file)
                .map_err(|e| CommandError::msg(e.to_string()))?;
            json.push('\n');
            let id = self.new_request_id();
            self.requests.push(Request::WriteFile {
                id,
                path: path.clone(),
                bytes: json.into_bytes(),
            });
            self.pending.insert(id, Pending::WriteMacros { path });
        } else {
            if self.recording.take().is_some() {
                return Err(CommandError::msg(
                    "You can't read macros while defining a macro!",
                ));
            }
            self.request_macro_read(path, false);
        }
        if !answer.is_empty() {
            self.macro_file = Some(answer.to_string());
        }
        Ok(())
    }

    /// A macro file read: all ten macros are replaced.
    pub(crate) fn macros_read(
        &mut self,
        path: &str,
        result: Result<Vec<u8>, IoError>,
        at_start: bool,
    ) -> CommandResult {
        let bytes = match result {
            Ok(b) => b,
            // No macro file yet is fine at start-up.
            Err(IoError {
                kind: IoErrorKind::NotFound,
                ..
            }) if at_start => return Ok(()),
            Err(_) => return Err(CommandError::msg(format!("Can't read {path}"))),
        };
        let file: MacroFile = serde_json::from_slice(&bytes)
            .map_err(|e| CommandError::msg(format!("Can't read {path}: {e}")))?;
        for (i, slot) in self.keyboard_macros.iter_mut().enumerate() {
            *slot = file.macros.get(&(i as u8)).map(|p| macro_body(p));
        }
        if !at_start {
            self.message = format!("Read macros from {path}");
        }
        Ok(())
    }

    pub(crate) fn macros_written(
        &mut self,
        path: &str,
        result: Result<(), IoError>,
    ) -> CommandResult {
        match result {
            Ok(()) => {
                self.message = format!("Wrote macros to {path}");
                Ok(())
            }
            Err(_) => Err(CommandError::msg(format!("Can't write {path}"))),
        }
    }
}

/// `xw`
pub fn write_macros(e: &mut Editor) -> CommandResult {
    e.ask(
        "Write macros to file (<CR> for default): ",
        Purpose::MacroFile { write: true },
    );
    Ok(())
}

/// `xg`
pub fn read_macros(e: &mut Editor) -> CommandResult {
    e.ask(
        "Get macros from file (<CR> for default): ",
        Purpose::MacroFile { write: false },
    );
    Ok(())
}
