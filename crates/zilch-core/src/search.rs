//! Searching (the original's `SEARCH.RAT`): what the find box (find.rs)
//! and `F3` share, the search string, its finder, the scope and replacing.
//! The original's own searching and query replace (`/`, `\`, `c`,
//! `CHANGE.BND`) went with `og-zilch` (2026-12-27).

use crate::buffer::{BufferId, PosId};
use crate::commands::{CommandError, CommandResult};
use crate::editor::Editor;
use crate::text::Haystack;
use crate::undo::{Place, Replacements};
use regex_automata::meta::Regex;

/// Lower case, for comparing. Characters whose lower case is more than one
/// character are compared as they are.
pub fn fold(c: char) -> char {
    let mut l = c.to_lowercase();
    match (l.next(), l.next()) {
        (Some(x), None) => x,
        _ => c,
    }
}

/// The most characters selected that a question starts with.
pub(crate) const MOST_SELECTED: usize = 1000;

/// What replaces each match: the text, with a regular expression's groups
/// put in (`$1`, the find box's, find.rs) or not, and in the case of the
/// match (`in_case_of`) or as typed.
#[derive(Clone, Debug)]
pub(crate) struct With {
    pub new: String,
    pub groups: bool,
    pub keep_case: bool,
}

impl With {
    /// For the match `old`, from `start` to `end`.
    fn of(&self, hay: &Haystack, re: &Regex, (start, end): (usize, usize), old: &str) -> String {
        let new = match self.groups {
            true => hay.interpolate(re, start, end, &self.new),
            false => self.new.clone(),
        };
        match self.keep_case {
            true => in_case_of(old, &new),
            false => new,
        }
    }
}

/// New (the user's, 2026-12-24, after VS Code's "find in selection" when
/// it's of several lines): where searches and query replace look, the
/// selection of more than one line there was when the question was asked.
/// It lasts while the cursor stays in it, in that window.
#[derive(Debug)]
pub struct Scope {
    pub window: crate::window::WindowId,
    pub buffer: BufferId,
    pub start: PosId,
    pub end: PosId,
}

/// What finds `s`: as typed, without regard to case, as the original's
/// searches were; new, through the regex crate, for its speed, and later
/// regular expressions (plan section 8).
pub(crate) fn finder(s: &str) -> Result<Regex, CommandError> {
    let syntax = regex_automata::util::syntax::Config::new()
        .case_insensitive(true)
        .multi_line(true);
    Regex::builder()
        .syntax(syntax)
        .build(&regex::escape(s))
        .map_err(|e| CommandError::msg(format!("Can't search for that: {e}")))
}

/// `default` in the case of the text it replaces: a capital first letter, or all
/// capitals when the first two are (the find box's keep case).
fn in_case_of(old: &str, new: &str) -> String {
    let mut upper = old.chars().map(char::is_uppercase);
    let first = upper.next() == Some(true);
    if !first {
        return new.to_string();
    }
    let all = upper.next() == Some(true);
    let mut out = String::new();
    for (i, ch) in new.chars().enumerate() {
        if all || i == 0 {
            out.extend(ch.to_uppercase());
        } else {
            out.push(ch);
        }
    }
    out
}

/// The prompt's commands that type into the answer, replacing what's
/// selected in it.
const TYPES: &[&str] = &[
    "pr_self_insert",
    "pr_paste",
    "pr_paste_copied",
    "pr_special_character",
    "pr_complete",
];

impl Editor {
    /// A selection of more than one line, not a search's match: where a
    /// search looks.
    pub(crate) fn several_lines_selected(&self) -> Option<(usize, usize)> {
        let w = self.current;
        self.selection(w).filter(|&(start, end)| {
            let t = self.text();
            !self.windows[w].selection_is_match
                && start < end
                && t.line_of(start) != t.line_of(end - 1)
        })
    }

    /// Puts the text selected in a question just asked, if the user asked
    /// it: a macro gives its own answer.
    pub(crate) fn start_with_selected(&mut self, typed: bool) {
        let Some(p) = &mut self.prompt else {
            return;
        };
        if !typed || p.seen.is_some() || p.selected.is_empty() || p.started_selected {
            return;
        }
        p.set_answer(&p.selected.clone());
        p.started_selected = true;
        p.fresh = true;
        self.record_prompt();
    }

    /// Before a command at a prompt showing the text selected: typing
    /// replaces it, as in other editors, and any other leaves it to be
    /// edited (the text's keys, which edit the answer, delete it).
    pub(crate) fn replace_selected(&mut self, command: &str) {
        // Some of it selected with the text's keys: the prompt's own keys
        // for typing replace that; its others end the selection.
        if let Some(p) = self
            .prompt
            .as_mut()
            .filter(|p| !p.fresh && p.mark.is_some())
        {
            let other_field = p.purpose.is_find() && command == "pr_complete";
            let keeps = other_field || command == "pr_copy_or_abort";
            if keeps || !command.starts_with("pr_") {
                return;
            }
            if TYPES.contains(&command) {
                p.delete_selection();
            }
            p.mark = None;
            return;
        }
        let Some(p) = self.prompt.as_mut().filter(|p| p.fresh) else {
            return;
        };
        // In the find box, going to the other field leaves this as it is.
        if p.purpose.is_find() && ["pr_complete", "find_other_field"].contains(&command) {
            return;
        }
        // Return needs to know.
        p.fresh = command == "exit_prompt_mode";
        if !TYPES.contains(&command) {
            return;
        }
        // What's typed next is one step for `pr_undo`, back to this.
        if command == "pr_self_insert"
            && let Some(seen) = p.seen.take()
        {
            p.undo.push(seen);
            p.seen = Some(crate::prompt::Step {
                text: Vec::new(),
                cursor: 0,
                pick: None,
            });
            p.typing = true;
        }
        p.text.clear();
        p.cursor = 0;
        p.started_selected = false;
        // Nor is it in a macro being remembered.
        if let (Some(rec), Some((_, end))) = (&mut self.recording, p.recorded)
            && matches!(rec.get(end), Some(crate::editor::Input::Paste(_)))
        {
            rec.remove(end);
        }
    }

    /// Takes a new search string, or keeps the last one if `s` is empty
    /// (`q_sr_get_search_string`).
    pub(crate) fn set_search(&mut self, s: &str) -> CommandResult {
        if s.is_empty() {
            if self.search.is_empty() {
                return Err(CommandError::msg("No previous search string!"));
            }
        } else {
            self.finder = Some(finder(s)?);
            self.search = s.to_string();
        }
        Ok(())
    }

    /// The answer's given: a selection of several lines asked about is now
    /// the scope; and in a scope, a new search or replace covers all of it
    /// wherever the cursor is, from its top, or its bottom for a reverse
    /// search, so the first match is its first, or its last. Returns where
    /// the cursor was, for a search that finds nothing to go back to.
    pub(crate) fn begin_scope(&mut self, forward: bool) -> usize {
        let dot = self.dot();
        self.take_scope_asked();
        if let Some((start, end)) = self.scope_range() {
            self.set_dot(if forward { start } else { end });
        }
        dot
    }

    /// A selection of several lines asked about is now the scope.
    pub(crate) fn take_scope_asked(&mut self) {
        let Some((start, end)) = self.scope_asked.take() else {
            return;
        };
        self.end_scope();
        let (window, buffer) = (self.current, self.buffer_id());
        let b = self.current_buffer();
        let (s, e) = (b.new_position(start), b.new_position(end));
        self.search_scope = Some(Scope {
            window,
            buffer,
            start: s,
            end: e,
        });
        self.end_selection(window);
    }

    /// Where searches look in the current window: its scope, or all of it.
    pub(crate) fn scope_range(&self) -> Option<(usize, usize)> {
        self.scope_in(self.current)
    }

    /// Window `w`'s scope, if it has it, for drawing too.
    pub(crate) fn scope_in(&self, w: crate::window::WindowId) -> Option<(usize, usize)> {
        let s = self.search_scope.as_ref()?;
        if s.window != w || self.windows.get(w)?.buffer != s.buffer {
            return None;
        }
        let b = &self.buffers[s.buffer];
        Some((b.pos(s.start), b.pos(s.end)))
    }

    /// The scope ends when the cursor leaves it, or its window.
    pub(crate) fn check_scope(&mut self) {
        let Some(s) = &self.search_scope else {
            return;
        };
        let dot = self
            .windows
            .get(s.window)
            .map(|w| self.buffers[s.buffer].pos(w.dot));
        let shows = self
            .windows
            .get(s.window)
            .is_some_and(|w| w.buffer == s.buffer);
        // In its window, whichever is current (the user's, 2026-12-25).
        let inside = self
            .scope_in(s.window)
            .zip(dot)
            .is_some_and(|((a, b), d)| a <= d && d <= b);
        if !shows || !inside {
            self.end_scope();
        }
    }

    pub(crate) fn end_scope(&mut self) {
        if let Some(s) = self.search_scope.take()
            && let Some(b) = self.buffers.get_mut(s.buffer)
        {
            b.remove_position(s.start);
            b.remove_position(s.end);
        }
    }

    pub(crate) fn not_found(&self) -> CommandError {
        match self.scope_range() {
            Some(_) => CommandError::msg("Can't find it in the selection."),
            None => CommandError::msg("Can't find it!"),
        }
    }

    /// What finds the search string, and where to look: the scope, or
    /// the whole text.
    fn finding(&self) -> Result<(&Regex, usize, usize), CommandError> {
        let re = self
            .finder
            .as_ref()
            .ok_or_else(|| CommandError::msg("No previous search string!"))?;
        let (low, high) = self.scope_range().unwrap_or((0, self.text().len()));
        Ok((re, low, high))
    }

    /// Searches `count` times, leaving the cursor after the match
    /// (`q_search_forward`, `q_search_reverse`); within the scope if
    /// there's one. Returns the last match found.
    pub(crate) fn search_repeatedly(
        &mut self,
        forward: bool,
        count: usize,
    ) -> Result<(usize, usize), CommandError> {
        let (re, low, high) = self.finding()?;
        let hay = self.text().haystack();
        let mut dot = self.dot();
        let mut found = (dot, dot);
        for _ in 0..count {
            let next = if forward {
                // Not an empty match where the cursor is, again.
                hay.find(re, dot.max(low), high)
                    .filter(|&(s, e)| s < e || s > dot)
                    .or_else(|| hay.find(re, (dot + 1).max(low), high))
            } else {
                // The match must end before the character before the cursor,
                // so searching again finds the previous one; in a scope, by
                // its end.
                dot.checked_sub(1)
                    .and_then(|last| hay.find_last(re, low, last.min(high)))
            };
            found = next.ok_or_else(|| self.not_found())?;
            dot = found.1;
        }
        drop(hay);
        self.set_dot(found.1);
        Ok(found)
    }

    /// Replaces each of `found`, in order, as one change, as `with` says.
    /// Returns how many, and where the first `most` replacements are now.
    pub(crate) fn replace_found(
        &mut self,
        found: &[(usize, usize)],
        with: &With,
        most: usize,
    ) -> Option<(usize, Vec<(usize, usize)>)> {
        let re = self.finder.as_ref()?;
        let hay = self.text().haystack();
        let mut places = Replacements::default();
        let (mut end, mut shift, mut now) = (0, 0isize, Vec::new());
        for &(at, next) in found {
            let old = self.text().slice_string(at..next);
            let new = with.of(&hay, re, (at, next), &old);
            places.push(Place {
                gap: at - end,
                old: &old,
                new: &new,
            });
            let n = new.chars().count();
            if now.len() < most {
                let start = (at as isize + shift) as usize;
                now.push((start, start + n));
            }
            shift += n as isize - (next - at) as isize;
            end = next;
        }
        drop(hay);
        let count = places.count();
        let group = self.current_buffer().undo.top();
        if !self.replace_all(places) {
            return None;
        }
        let undo = &mut self.current_buffer().undo;
        if undo.top() != group
            && let Some(&first) = found.first()
        {
            undo.replaced(first);
        }
        Some((count, now))
    }
}

// ---- Commands --------------------------------------------------------------

/// New: `F3`, the last string again forward, and `F2` back (the user's,
/// 2026-12-30), the way searching goes from then on; in the find box, its
/// next match or the one before, as `^F` and `^R` do there.
pub fn search_again_forward(e: &mut Editor) -> CommandResult {
    search_again_way(e, true)
}

pub fn search_again_backward(e: &mut Editor) -> CommandResult {
    search_again_way(e, false)
}

fn search_again_way(e: &mut Editor, forward: bool) -> CommandResult {
    if e.find_window().is_some() {
        return match forward {
            true => crate::find::find(e),
            false => crate::find::find_previous(e),
        };
    }
    e.search_forward = forward;
    search_again(e)
}

/// New: the last string again, the way the last search went, the
/// match selected. In lines selected, there, from their top (or bottom),
/// as a new search would (the user's, 2026-12-27: it looked in the whole
/// file, from the cursor).
pub fn search_again(e: &mut Editor) -> CommandResult {
    // In the find box, its next match, the way it last went.
    if let Some(r) = e.find_again() {
        return r;
    }
    let count = e.count_arg();
    e.set_search("")?;
    let forward = e.search_forward;
    let was = e.dot();
    if let Some(lines) = e.several_lines_selected() {
        e.scope_asked = Some(lines);
        e.begin_scope(forward);
    }
    match e.search_repeatedly(forward, count) {
        Ok((start, end)) => {
            e.select_match(start, end);
            Ok(())
        }
        Err(err) => {
            e.set_dot(was);
            Err(err)
        }
    }
}
