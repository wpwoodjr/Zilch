//! Searching and query replace (the original's `SEARCH.RAT` and
//! `CHANGE.BND`): case-insensitive and literal, with no wrapping around the
//! end of the buffer.

use crate::bindings::Mode;
use crate::buffer::{BufferId, PosId};
use crate::commands::{CommandError, CommandResult};
use crate::editor::Editor;
use crate::prompt::Purpose;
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

/// A query replace in progress.
#[derive(Clone, Debug)]
pub struct ChangeState {
    with: With,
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
    /// How long the match being asked about is.
    matched: usize,
    /// The replacements agreed to one at a time, and those undone since the
    /// last, for `sr_undo` and `sr_redo`.
    steps: Vec<Step>,
    undone: Vec<Step>,
}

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

/// A replacement the user agreed to.
#[derive(Clone, Copy, Debug)]
struct Step {
    /// How long the match was.
    old_len: usize,
    /// The end of the match, and of the text that replaced it.
    old_end: usize,
    new_end: usize,
    /// `=` was typed here.
    return_here: bool,
    /// It's an undo step of its own: in a macro it may not be.
    alone: bool,
}

impl ChangeState {
    /// The map query replace returns to.
    pub(crate) fn return_mode(&self) -> Mode {
        self.return_mode
    }
}

/// `default` in the case of the text it replaces: a capital first letter, or all
/// capitals when the first two are (`sr_replace`).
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

/// Any other key stops as well; the original named `^G`.
const CHANGE_HELP: &str =
    "' 'change '!'change all '.'change&stop 'n'no change '='return here 'Esc'stop";
/// The same, shorter, to fit in 80 columns with more.
const SHORT_HELP: &str = "' 'change '!'all '.'change&stop 'n'no '='back here";

/// The prompt's commands that type into the answer, replacing what's
/// selected in it.
const TYPES: &[&str] = &[
    "pr_self_insert",
    "pr_paste",
    "pr_paste_copied",
    "pr_add_text_before_cursor",
    "pr_special_character",
    "pr_complete",
];

impl Editor {
    /// The keys, for the message; undo's and redo's (new) while there's
    /// something for them to do.
    fn change_help(&self) -> String {
        let (undo, redo) = self.change.as_ref().map_or((false, false), |c| {
            let undo = c.steps.last().is_some_and(|s| s.alone);
            (undo, !c.undone.is_empty())
        });
        let more: String = [(undo, "sr_undo", "undo"), (redo, "sr_redo", "redo")]
            .into_iter()
            .filter(|(can, ..)| *can)
            .filter_map(|(_, command, does)| {
                let key = self.key_text(Mode::Change, command)?;
                Some(format!(" '{key}'{does}"))
            })
            .collect();
        match more.is_empty() {
            true => CHANGE_HELP.to_string(),
            false => format!("{SHORT_HELP}{more} 'Esc'stop"),
        }
    }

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

    /// Asks for what to search for or replace, starting with the text
    /// selected (new), if it isn't too long. A selection of more than one
    /// line is where to look instead (`Scope`), but not a search's match.
    fn ask_for_search(&mut self, label: &str, purpose: Purpose) {
        let several = self.several_lines_selected();
        self.scope_asked = several;
        // Saying where it looks.
        let label = match several.is_some() || self.scope_range().is_some() {
            true => match label {
                "Old string? " => "Old string in selection? ".to_string(),
                _ => label.replace(" for: ", " selection for: "),
            },
            false => label.to_string(),
        };
        let label = label.as_str();
        let selected = self
            .selection(self.current)
            .filter(|_| several.is_none())
            .filter(|(start, end)| end - start <= MOST_SELECTED)
            .map(|(start, end)| self.text().slice_string(start..end));
        self.ask(label, purpose);
        if let (Some(p), Some(s)) = (&mut self.prompt, selected) {
            p.selected = s;
        }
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
    /// replaces it and deleting anything deletes it all, as in other
    /// editors, and any other leaves it to be edited. Returns whether that's
    /// all the command does.
    pub(crate) fn replace_selected(&mut self, command: &str) -> bool {
        // Some of it selected with the text's keys: the prompt's own keys
        // for typing replace that, and its deletes delete it; its others end
        // the selection.
        if let Some(p) = self
            .prompt
            .as_mut()
            .filter(|p| !p.fresh && p.mark.is_some())
        {
            let other_field = p.purpose.is_find() && command == "pr_complete";
            let keeps = other_field || command == "pr_copy_or_abort";
            if keeps || !command.starts_with("pr_") {
                return false;
            }
            let deletes =
                command.starts_with("pr_delete_") || command == "pr_kill_to_beginning_of_line";
            let types = TYPES.contains(&command);
            if deletes || types {
                p.delete_selection();
            }
            p.mark = None;
            return deletes;
        }
        let Some(p) = self.prompt.as_mut().filter(|p| p.fresh) else {
            return false;
        };
        // In the find box, going to the other field leaves this as it is.
        if p.purpose.is_find() && ["pr_complete", "find_other_field"].contains(&command) {
            return false;
        }
        let deletes =
            command.starts_with("pr_delete_") || command == "pr_kill_to_beginning_of_line";
        let types = TYPES.contains(&command);
        // Return needs to know.
        p.fresh = command == "exit_prompt_mode";
        if !deletes && !types {
            return false;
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
        deletes
    }

    /// The search string is the text selected: searching begins at its end,
    /// whichever end the cursor's at.
    pub(crate) fn search_from_selection(&mut self) {
        if let Some((_, end)) = self.selection(self.current) {
            self.set_dot(end);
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

    /// Window `w`'s scope, if it has it, for drawing too; while the
    /// question's being asked, the one it will be.
    pub(crate) fn scope_in(&self, w: crate::window::WindowId) -> Option<(usize, usize)> {
        if let Some(asked) = self.scope_asking(w) {
            return Some(asked);
        }
        let s = self.search_scope.as_ref()?;
        if s.window != w || self.windows.get(w)?.buffer != s.buffer {
            return None;
        }
        let b = &self.buffers[s.buffer];
        Some((b.pos(s.start), b.pos(s.end)))
    }

    /// The selection of several lines a search or replace is asking about,
    /// in window `w`: drawn as the scope it will be, not as selected.
    pub(crate) fn scope_asking(&self, w: crate::window::WindowId) -> Option<(usize, usize)> {
        let asking = matches!(
            self.prompt.as_ref().map(|p| &p.purpose),
            Some(Purpose::Search { .. } | Purpose::ReplaceOld { .. })
        );
        self.scope_asked.filter(|_| asking && w == self.current)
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

    /// Begins a query replace, at the cursor, or if the old string is the
    /// text `selected` (new), there, so it's the first.
    pub(crate) fn start_change(&mut self, new: String, count: usize, selected: bool) {
        let from = self.selection(self.current).filter(|_| selected);
        let with = With {
            new,
            groups: false,
            keep_case: true,
        };
        self.begin_change(with, count);
        // In a scope, all of it.
        if let Some((start, _)) = self.scope_range().or(from) {
            self.set_dot(start);
        }
        self.change_next();
    }

    fn begin_change(&mut self, with: With, count: usize) {
        let (dot, top) = (self.dot(), self.top());
        self.end_selection(self.current);
        let b = self.buffer_id();
        let buffer = self.current_buffer();
        let home = (buffer.new_position(dot), buffer.new_position(top));
        let return_mode = self.mode();
        self.change = Some(ChangeState {
            with,
            count,
            done: 0,
            all: false,
            buffer: b,
            home,
            return_mode,
            matched: 0,
            steps: Vec::new(),
            undone: Vec::new(),
        });
        self.set_mode(Mode::Change);
    }

    /// Finds the next occurrence, or replaces the rest when not asking.
    fn change_next(&mut self) {
        let Some(c) = &self.change else {
            return;
        };
        let found = match self.finding() {
            Ok(_) if c.count != 1 || c.all => {
                self.change_rest();
                None
            }
            Ok((re, _, high)) => self.text().haystack().find(re, self.dot(), high),
            Err(_) => None,
        };
        if let Some((start, end)) = found {
            if let Some(c) = &mut self.change {
                c.matched = end - start;
            }
            self.select_match(start, end);
            self.set_message(&self.change_help());
            return;
        }
        self.finish_change();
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

    /// Replaces the occurrences after the cursor without asking: all of
    /// them, or as many as the count says. New: in one go, as a large file
    /// can have tens of millions.
    fn change_rest(&mut self) {
        let Some(c) = &self.change else {
            return;
        };
        let most = match c.count {
            0 | 1 => usize::MAX,
            n => n.saturating_sub(c.done),
        };
        let with = c.with.clone();
        let Ok((re, _, high)) = self.finding() else {
            return;
        };
        let found: Vec<_> = self
            .text()
            .haystack()
            .find_all(re, self.dot(), high)
            .take(most)
            .collect();
        if let Some((count, _)) = self.replace_found(&found, &with, 0)
            && let Some(c) = &mut self.change
        {
            c.done += count;
        }
    }

    /// Replaces the match just before the cursor, keeping its case
    /// (`sr_replace`).
    fn replace_match(&mut self) {
        let Some(c) = &mut self.change else {
            return;
        };
        c.done += 1;
        let (with, home, old_len) = (c.with.clone(), c.home.0, c.matched);
        let end = self.dot();
        let start = end - old_len;
        let old = self.text().slice_string(start..end);
        let replacement = match &self.finder {
            Some(re) => with.of(&self.text().haystack(), re, (start, end), &old),
            None => in_case_of(&old, &with.new),
        };
        // `=` was typed here: it stays after the match, as in the original,
        // where it was a character's number (`CHANGE.BND:66-67`).
        let return_here = self.current_buffer().pos(home) == end;
        let group = self.current_buffer().undo.top();
        self.delete(start, end);
        self.set_dot(start);
        self.insert_text(&replacement);
        let new_end = self.dot();
        if return_here {
            self.current_buffer().set_pos(home, new_end);
        }
        let undo = &mut self.current_buffer().undo;
        let alone = undo.top() != group;
        if alone {
            undo.replaced((start, end));
        }
        if let Some(c) = &mut self.change {
            c.undone.clear();
            c.steps.push(Step {
                old_len,
                old_end: end,
                new_end,
                return_here,
                alone,
            });
        }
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
        self.end_selection(self.current);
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

    /// Where the cursor returns to at the end of the query replace.
    fn change_home(&self) -> PosId {
        self.change.as_ref().map(|c| c.home.0).unwrap_or_default()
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
    e.ask_for_search(
        "Search for: ",
        Purpose::Search {
            forward: true,
            count,
            selected: false,
        },
    );
    Ok(())
}

/// `\`: prompts, then searches backward.
pub fn search_reverse(e: &mut Editor) -> CommandResult {
    let count = e.count_arg();
    e.ask_for_search(
        "Reverse search for: ",
        Purpose::Search {
            forward: false,
            count,
            selected: false,
        },
    );
    Ok(())
}

/// New: the last string again, the way the last search went (`F3`), the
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

/// `c`: query replace. With a count above 1, replaces that many without
/// asking.
pub fn query_replace_string(e: &mut Editor) -> CommandResult {
    let count = e.count_arg();
    let selected = false;
    e.ask_for_search("Old string? ", Purpose::ReplaceOld { count, selected });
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

/// An error that leaves the query replace asking: it says so by giving the
/// keys too, the short ones, to fit in 80 columns.
fn still_asking(error: &str) -> CommandError {
    CommandError::msg(format!("{error} {SHORT_HELP} 'Esc'stop"))
}

/// `^Z` (new): undo the last one replaced, and ask about it again.
pub fn sr_undo(e: &mut Editor) -> CommandResult {
    e.in_change()?;
    let Some(step) = e.change.as_mut().and_then(|c| c.steps.pop_if(|s| s.alone)) else {
        return Err(still_asking("Nothing to undo."));
    };
    let home = e.change_home();
    // Not if `=` has been typed somewhere else since.
    let return_here = step.return_here && e.current_buffer().pos(home) == step.new_end;
    e.undo()?;
    e.select_match(step.old_end - step.old_len, step.old_end);
    if return_here {
        e.current_buffer().set_pos(home, step.old_end);
    }
    if let Some(c) = &mut e.change {
        c.done -= 1;
        c.undone.push(step);
    }
    e.set_message(&e.change_help());
    Ok(())
}

/// `^Y` (new): replace again the last one undone, and go on.
pub fn sr_redo(e: &mut Editor) -> CommandResult {
    e.in_change()?;
    let Some(mut step) = e.change.as_mut().and_then(|c| c.undone.pop()) else {
        return Err(still_asking("Nothing to redo."));
    };
    let home = e.change_home();
    step.return_here = e.current_buffer().pos(home) == step.old_end;
    e.redo()?;
    e.set_dot(step.new_end);
    if step.return_here {
        e.current_buffer().set_pos(home, step.new_end);
    }
    if let Some(c) = &mut e.change {
        c.done += 1;
        c.steps.push(step);
    }
    e.change_next();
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
    e.set_message(&e.change_help());
    Ok(())
}
