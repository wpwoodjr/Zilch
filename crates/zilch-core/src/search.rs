//! Searching and query replace (the original's `SEARCH.RAT` and
//! `CHANGE.BND`): case-insensitive and literal, with no wrapping around the
//! end of the buffer.

use crate::bindings::Mode;
use crate::buffer::{BufferId, PosId};
use crate::commands::{CommandError, CommandResult};
use crate::editor::Editor;
use crate::prompt::Purpose;

/// Lower case, for comparing. Characters whose lower case is more than one
/// character are compared as they are.
pub fn fold(c: char) -> char {
    let mut l = c.to_lowercase();
    match (l.next(), l.next()) {
        (Some(x), None) => x,
        _ => c,
    }
}

/// A query replace in progress.
#[derive(Clone, Debug)]
pub struct ChangeState {
    new: String,
    /// With a count above 1, that many are replaced without asking.
    count: usize,
    done: usize,
    /// `!`: replace the rest without asking.
    all: bool,
    buffer: BufferId,
    /// Where to return to at the end: the cursor and top of window when it
    /// started, or where `=` was typed.
    home: (PosId, PosId),
    return_mode: Mode,
}

impl ChangeState {
    /// The map query replace returns to.
    pub(crate) fn return_mode(&self) -> Mode {
        self.return_mode
    }
}

const CHANGE_HELP: &str =
    "' 'change '!'change all '.'change&stop 'n'no change '='return here '^G'stop";

impl Editor {
    /// Takes a new search string, or keeps the last one if `s` is empty
    /// (`q_sr_get_search_string`).
    pub(crate) fn set_search(&mut self, s: &str) -> CommandResult {
        if s.is_empty() {
            if self.search.is_empty() {
                return Err(CommandError::msg("No previous search string!"));
            }
        } else {
            self.search = s.chars().map(fold).collect();
        }
        Ok(())
    }

    /// Searches `count` times, leaving the cursor after the match
    /// (`q_search_forward`, `q_search_reverse`).
    pub(crate) fn search_repeatedly(&mut self, forward: bool, count: usize) -> CommandResult {
        let n = self.search.len();
        for _ in 0..count {
            let dot = self.dot();
            let found = if forward {
                self.text().find_forward(&self.search, dot, fold)
            } else {
                // The match must end before the character before the cursor,
                // so searching again finds the previous one.
                dot.checked_sub(n + 1)
                    .and_then(|last| self.text().find_backward(&self.search, last, fold))
            };
            let at = found.ok_or_else(|| CommandError::msg("Can't find it!"))?;
            self.set_dot(at + n);
        }
        Ok(())
    }

    pub(crate) fn start_change(&mut self, new: String, count: usize) {
        let (dot, top) = (self.dot(), self.top());
        let b = self.buffer_id();
        let buffer = self.current_buffer();
        let home = (buffer.new_position(dot), buffer.new_position(top));
        let return_mode = self.mode();
        self.change = Some(ChangeState {
            new,
            count,
            done: 0,
            all: false,
            buffer: b,
            home,
            return_mode,
        });
        self.set_mode(Mode::Change);
        self.change_next();
    }

    /// Finds the next occurrence, replacing it at once when not asking.
    fn change_next(&mut self) {
        loop {
            let Some(c) = &self.change else {
                return;
            };
            if c.count > 1 && c.done >= c.count {
                break;
            }
            let asking = c.count == 1 && !c.all;
            let dot = self.dot();
            let Some(at) = self.text().find_forward(&self.search, dot, fold) else {
                break;
            };
            self.set_dot(at + self.search.len());
            if asking {
                self.set_message(CHANGE_HELP);
                return;
            }
            self.replace_match();
        }
        self.finish_change();
    }

    /// Replaces the match just before the cursor, keeping its case: a
    /// capital first letter, or all capitals when the first two are
    /// (`sr_replace`).
    fn replace_match(&mut self) {
        let Some(c) = &mut self.change else {
            return;
        };
        c.done += 1;
        let new = c.new.clone();
        let end = self.dot();
        let start = end - self.search.len();
        let t = self.text();
        let upper = |p: usize| t.char_at(p).is_some_and(char::is_uppercase);
        let first = upper(start);
        let all = first && self.search.len() > 1 && upper(start + 1);
        let replacement: String = new
            .chars()
            .enumerate()
            .flat_map(|(i, ch)| {
                if all || (i == 0 && first) {
                    ch.to_uppercase().collect::<Vec<_>>()
                } else {
                    vec![ch]
                }
            })
            .collect();
        self.delete(start, end);
        self.set_dot(start);
        self.insert_text(&replacement);
    }

    /// Ends the query replace: reports, and returns to where it started.
    pub(crate) fn finish_change(&mut self) {
        let Some(c) = self.change.take() else {
            return;
        };
        let s = if c.done == 1 { "" } else { "s" };
        let msg = if c.done > 0 {
            format!("Replaced {} occurrence{s}.", c.done)
        } else {
            "No replacements done.".to_string()
        };
        self.set_message(&msg);
        self.set_mode(c.return_mode);
        if self.buffer_id() == c.buffer {
            let b = self.current_buffer();
            let (dot, top) = (b.pos(c.home.0), b.pos(c.home.1));
            b.remove_position(c.home.0);
            b.remove_position(c.home.1);
            self.set_dot(dot);
            let top = self.text().bol(top);
            self.set_top(top);
        }
    }

    fn in_change(&self) -> Result<(), CommandError> {
        if self.change.is_some() {
            Ok(())
        } else {
            Err(CommandError::bell())
        }
    }
}

// ---- Commands --------------------------------------------------------------

/// `/`: prompts, then searches forward (`n/` finds the nth).
pub fn search_forward(e: &mut Editor) -> CommandResult {
    let count = e.count_arg();
    e.ask(
        "Search for: ",
        Purpose::Search {
            forward: true,
            count,
        },
    );
    Ok(())
}

/// `\`: prompts, then searches backward.
pub fn search_reverse(e: &mut Editor) -> CommandResult {
    let count = e.count_arg();
    e.ask(
        "Reverse search for: ",
        Purpose::Search {
            forward: false,
            count,
        },
    );
    Ok(())
}

/// `c`: query replace. With a count above 1, replaces that many without
/// asking.
pub fn query_replace_string(e: &mut Editor) -> CommandResult {
    let count = e.count_arg();
    e.ask("Old string? ", Purpose::ReplaceOld { count });
    Ok(())
}

/// Space, `y`: replace this one and go on.
pub fn sr_replace(e: &mut Editor) -> CommandResult {
    e.in_change()?;
    e.replace_match();
    e.change_next();
    Ok(())
}

/// `!`: replace this and all the rest.
pub fn sr_replace_all(e: &mut Editor) -> CommandResult {
    e.in_change()?;
    if let Some(c) = &mut e.change {
        c.all = true;
    }
    e.replace_match();
    e.change_next();
    Ok(())
}

/// `n`: leave this one and go on.
pub fn sr_no_replace(e: &mut Editor) -> CommandResult {
    e.in_change()?;
    e.change_next();
    Ok(())
}

/// `.`: replace this one and stop.
pub fn sr_replace_and_stop(e: &mut Editor) -> CommandResult {
    e.in_change()?;
    e.replace_match();
    e.finish_change();
    Ok(())
}

/// `=`: return here, not to where the replace started, at the end.
pub fn sr_return_here(e: &mut Editor) -> CommandResult {
    e.in_change()?;
    let (dot, top) = (e.dot(), e.top());
    let home = e.change.as_ref().map(|c| c.home);
    if let Some((d, t)) = home {
        let b = e.current_buffer();
        b.set_pos(d, dot);
        b.set_pos(t, top);
    }
    e.set_message(CHANGE_HELP);
    Ok(())
}
