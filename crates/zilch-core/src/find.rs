//! New (the user's, 2026-12-25): VS Code's find box, in `default`. It floats at
//! the top right of the window, or takes a row above the text where it
//! would hide some. It searches as you type, highlights every match the
//! window shows and counts them ("3 of 12"), and has toggles for capitals,
//! whole words, regular expressions and looking in the selection (the
//! search scope, `search::Scope`). Return goes to the next match, Esc closes
//! it and leaves the match selected, and searches wrap around the end. `^F`
//! opens it going forward, `^R` back. Its second row has what replaces
//! each match: Return there replaces the one selected and goes on, Alt+Return
//! replaces them all. The original asked on the message line (search.rs), which
//! a bindings file of one's own can still have.

use crate::buffer::PosId;
use crate::commands::{CommandError, CommandResult};
use crate::editor::Editor;
use crate::prompt::{Prompt, Purpose};
use crate::screen::{Row, Style, row_of};
use crate::search::With;
use crate::text::Haystack;
use crate::window::WindowId;
use regex_automata::meta::Regex;
use unicode_width::UnicodeWidthStr;

/// How the find box searches and replaces, kept from one time to the
/// next, as VS Code does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FindOptions {
    /// Capitals count, as Zilch's searches never did.
    pub case: bool,
    /// Only whole words: no letter, digit or `_` just before or after.
    pub word: bool,
    /// A regular expression, as the regex crate has them.
    pub regex: bool,
    /// What replaces a match takes its case (`search::in_case_of`), as
    /// Zilch's replaces always have: on at first.
    pub keep_case: bool,
}

impl Default for FindOptions {
    fn default() -> Self {
        FindOptions {
            case: false,
            word: false,
            regex: false,
            keep_case: true,
        }
    }
}

/// The most matches counted; past it, "of 9999+".
const MOST_COUNTED: usize = 9_999;
/// How wide the box is, at most.
const BOX_WIDTH: usize = 58;
/// What's typed has at least this much room, if the box can fit it.
const LEAST_TYPED_ROOM: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toggle {
    Case,
    Word,
    Regex,
    Selection,
    KeepCase,
}

/// A part of the box a click does something on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    /// What's typed, what to find (false) or what replaces it (true): the
    /// cursor goes there.
    Field(bool),
    Toggle(Toggle),
    /// The buttons, as VS Code's: the match before and the next. No `×`:
    /// Esc closes it, and so does a click in the text.
    Previous,
    Next,
    /// On the replace row: replace the match selected and go to the next;
    /// the next without replacing this one (the user's: Alt+N, as
    /// the original's `n`); replace them all.
    Once,
    Skip,
    All,
}

/// What each toggle shows, as VS Code's do.
const TOGGLES: [(Toggle, &str); 4] = [
    (Toggle::Case, "Aa"),
    (Toggle::Word, "|ab|"),
    (Toggle::Regex, ".*"),
    (Toggle::Selection, "Sel"),
];

#[derive(Debug)]
pub struct FindBox {
    pub window: WindowId,
    /// Where searching as you type starts: where the cursor was, then each
    /// match gone to.
    from: usize,
    /// Which way Return and F3 last went, for F3 once it's closed.
    forward: bool,
    /// The first search goes back from `from`: `find_previous` opened it.
    back_first: bool,
    /// What was last searched for, how, and where: it searches again only
    /// when one of them changes.
    searched: Option<Searched>,
    /// Which match is selected, if it's among those counted, and how many
    /// there are, up to one more than `MOST_COUNTED`.
    count: Option<(Option<usize>, usize)>,
    /// What's typed isn't a regular expression.
    error: bool,
    /// The selection of several lines it opened with, or the scope there
    /// was, for `Sel` to look in again.
    scope_was: Option<(usize, usize)>,
    /// The cursor's in the replace field: the find field is `other`.
    in_replace: bool,
    /// The field the cursor isn't in.
    other: Option<Prompt>,
    /// Return or a click has gone to a match or replaced, and nothing's been
    /// typed in the fields since: `^Z` and `^Y` undo and redo the text.
    left: bool,
    /// What replaces, when last looked at, to see it change.
    replace_seen: String,
    /// How many have been replaced since it opened, less those undone.
    done: usize,
    /// Its replacements not undone, a step for each change, and those
    /// undone that `^Y` can redo: `^Z` in it undoes only what it's
    /// replaced, not what was done before it opened (the user's). Kept
    /// here rather than marked in the undo list, as a macro's changes are
    /// one step there.
    steps: Vec<Step>,
    undone: Vec<Undone>,
    /// Where `^\\` was pressed, the place and the window's top: Esc comes
    /// back there, as the original's `=` in query replace did (the user's).
    back: Option<(PosId, PosId)>,
}

/// A change the box made: how many it replaced, and where the first
/// `MOST_COUNTED` of all its replacements are, shown in green until the box
/// closes or they're undone.
#[derive(Debug)]
struct Step {
    n: usize,
    places: Vec<(PosId, PosId)>,
}

/// A step undone, for `^Y`: where its replacements were, which they are
/// again once it's redone, as nothing else changes the text while the box
/// is open.
#[derive(Debug)]
struct Undone {
    n: usize,
    places: Vec<(usize, usize)>,
}

/// What was searched for, how, and where.
type Searched = (String, FindOptions, Option<(usize, usize)>);

/// The box as drawn in its window: from column `left`, its rows, where the
/// cursor is in it (column and row; not while asking about each match),
/// where each part a click does something on is (row, column and width),
/// and the first character that shows of what's typed in each field.
pub(crate) struct Layout {
    pub left: usize,
    pub width: usize,
    pub rows: Vec<Row>,
    pub cursor: Option<(usize, usize)>,
    pub parts: Vec<(usize, usize, usize, Part)>,
    pub field_starts: [usize; 2],
}

/// What finds `s`, as the options say. The error is the regex crate's, in
/// a line.
pub(crate) fn finder_with(s: &str, o: FindOptions) -> Result<Regex, String> {
    let pat = match o.regex {
        true => s.to_string(),
        false => regex::escape(s),
    };
    // Not inside a word at either end, whatever the ends are.
    let pat = match o.word {
        true => format!(r"\b{{start-half}}(?:{pat})\b{{end-half}}"),
        false => pat,
    };
    let syntax = regex_automata::util::syntax::Config::new()
        .case_insensitive(!o.case)
        .multi_line(true);
    Regex::builder()
        .syntax(syntax)
        .build(&pat)
        .map_err(|e| one_line(&e.to_string()))
}

/// The line of the regex crate's error that says what's wrong.
fn one_line(error: &str) -> String {
    let lines: Vec<&str> = error.lines().map(str::trim).collect();
    let said = lines.iter().find_map(|l| l.strip_prefix("error: "));
    said.or(lines.first().copied()).unwrap_or("").to_string()
}

/// Which of the matches `m` is, if it's among the first `MOST_COUNTED`,
/// and how many there are, up to one more than that.
fn count_of(
    hay: &Haystack,
    re: &Regex,
    low: usize,
    high: usize,
    m: usize,
) -> (Option<usize>, usize) {
    let (mut n, mut index, mut past) = (0, None, false);
    for (start, _) in hay.find_all(re, low, high) {
        if n == MOST_COUNTED {
            return (index.filter(|_| past), n + 1);
        }
        n += 1;
        match start <= m {
            true => index = Some(n),
            false => past = true,
        }
    }
    (index, n)
}

/// How wide each character typed shows (a line break as `<newline>`).
fn field_widths(p: &Prompt) -> Vec<usize> {
    p.text
        .iter()
        .map(|c| p.shown(&c.to_string()).width())
        .collect()
}

/// What's typed in a field `field` columns wide, from where the cursor
/// still shows: the parts drawn, the cursor's column in it, and the first
/// character shown. Shown selected while typing replaces it, if the
/// cursor's there.
/// With nothing typed, `name` shows there dimly, as VS Code has it.
fn field_parts(
    p: &Prompt,
    field: usize,
    focus: bool,
    name: &str,
) -> (Vec<(String, Style)>, usize, usize) {
    if p.text.is_empty() {
        let name: String = name.chars().take(field).collect();
        let rest = " ".repeat(field - name.width());
        return (
            vec![(name, Style::FindPlaceholder), (rest, Style::FindField)],
            0,
            0,
        );
    }
    let widths = field_widths(p);
    let shown_from = |from: usize| widths[from..p.cursor].iter().sum::<usize>();
    let mut start = 0;
    while shown_from(start) > field.saturating_sub(1) {
        start += 1;
    }
    // What's selected, in the field being typed in.
    let selected = p.selection().filter(|_| focus);
    let mut parts: Vec<(String, Style)> = Vec::new();
    let mut used = 0;
    for (i, (c, w)) in p.text[start..].iter().zip(&widths[start..]).enumerate() {
        if used + w > field {
            break;
        }
        let style = match selected.is_some_and(|(a, b)| (a..b).contains(&(start + i))) {
            true => Style::Selected,
            false => Style::FindField,
        };
        let shown = p.shown(&c.to_string());
        match parts.last_mut() {
            Some((s, st)) if *st == style => s.push_str(&shown),
            _ => parts.push((shown, style)),
        }
        used += w;
    }
    parts.push((" ".repeat(field - used), Style::FindField));
    (parts, shown_from(start).min(field), start)
}

/// New (the user's, 2026-12-26, as VS Code's): in what replaces with `.*`
/// on, where `\` types itself, `\n` is a line break, `\t` a tab and `\\` a
/// `\`; any other `\` stays as it is.
pub(crate) fn replace_escapes(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('\\') => out.push('\\'),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}

/// The place in a field's text a click `col` columns into the field is
/// at, the field showing from character `start`.
fn field_place(p: &Prompt, start: usize, col: usize) -> usize {
    let widths = field_widths(p);
    let (mut i, mut across) = (start, 0);
    while i < widths.len() && across + widths[i] <= col {
        across += widths[i];
        i += 1;
    }
    i
}

/// How wide the parts are.
fn width_of(parts: &[(String, Style, Option<Part>)]) -> usize {
    parts.iter().map(|(s, ..)| s.width()).sum()
}

impl Editor {
    /// The window the find box is open in.
    pub(crate) fn find_window(&self) -> Option<WindowId> {
        let open = self.prompt.as_ref().is_some_and(|p| p.purpose.is_find());
        self.find.as_ref().filter(|_| open).map(|f| f.window)
    }

    /// How many rows the box takes in window `w`: none if it isn't open
    /// there.
    pub(crate) fn find_rows(&self, w: WindowId) -> usize {
        match self.find_window() == Some(w) {
            true => 2,
            false => 0,
        }
    }

    /// The find field and the replace field.
    fn find_fields(&self) -> Option<(&Prompt, &Prompt)> {
        let f = self.find.as_ref()?;
        let active = self.prompt.as_ref().filter(|p| p.purpose.is_find())?;
        let other = f.other.as_ref()?;
        Some(match f.in_replace {
            true => (other, active),
            false => (active, other),
        })
    }

    /// Opens the box, with the text selected in it if it's on one line, or
    /// else what was searched for last, selected, so typing replaces it. A
    /// selection of several lines is where it looks.
    fn open_find(&mut self, back: bool) -> CommandResult {
        if self.prompt.is_some() {
            return Err(CommandError::bell());
        }
        let w = self.current;
        let selection = self.selection(w);
        let t = self.text();
        let several = selection.filter(|&(s, e)| {
            !self.windows[w].selection_is_match && s < e && t.line_of(s) != t.line_of(e - 1)
        });
        let seed = match selection.filter(|_| several.is_none()) {
            Some((s, e)) if s < e && e - s <= crate::search::MOST_SELECTED => t.slice_string(s..e),
            _ => self.search.clone(),
        };
        if several.is_some() {
            self.scope_asked = several;
            self.take_scope_asked();
        }
        let scope = self.scope_range();
        // From the lines just selected; else a selection (the last match
        // found, say, so that a macro run again in them goes on to the next
        // match each time); else the cursor, in the scope too (the user's,
        // 2026-12-27: in one, it was always its start).
        let from = match several.and(scope).or(selection) {
            Some((s, e)) => match back {
                true => e,
                false => s,
            },
            None => self.dot(),
        };
        let return_mode = self.mode;
        self.ask("Find: ", Purpose::Find);
        if let Some(p) = &mut self.prompt {
            p.selected = seed;
        }
        // What replaced last, there from the start, selected so typing
        // replaces it.
        let mut replace = Prompt::new("Replace: ", Purpose::Find, return_mode, &self.search_recall);
        if !self.replacement.is_empty() {
            replace.set_answer(&self.replacement.clone());
            replace.started_selected = true;
            replace.fresh = true;
        }
        self.find = Some(FindBox {
            window: w,
            from,
            forward: !back,
            back_first: back,
            searched: None,
            count: None,
            error: false,
            scope_was: scope,
            in_replace: false,
            replace_seen: self.replacement.clone(),
            other: Some(replace),
            left: false,
            done: 0,
            steps: Vec::new(),
            undone: Vec::new(),
            back: None,
        });
        Ok(())
    }

    /// Tab: the cursor to the other field.
    pub(crate) fn find_other_field(&mut self) -> CommandResult {
        if self.find_window().is_none() {
            return Err(CommandError::bell());
        }
        let Some(f) = self.find.as_mut() else {
            return Err(CommandError::bell());
        };
        let (Some(other), Some(active)) = (f.other.take(), self.prompt.take()) else {
            return Err(CommandError::bell());
        };
        self.prompt = Some(other);
        f.other = Some(active);
        f.in_replace = !f.in_replace;
        Ok(())
    }

    /// Tab in the box (`pr_complete`, which completes a file's name at
    /// other questions).
    pub(crate) fn find_tab(&mut self) -> Option<CommandResult> {
        self.find_window()?;
        Some(self.find_other_field())
    }

    /// What replaces each match, as the replace field and the toggles say.
    fn find_with(&self) -> Option<With> {
        let (_, replace) = self.find_fields()?;
        let regex = self.find_options.regex;
        Some(With {
            new: match regex {
                true => replace_escapes(&replace.answer()),
                false => replace.answer(),
            },
            groups: regex,
            keep_case: self.find_options.keep_case,
        })
    }

    /// What finds what's typed, if it's a search that can be made.
    fn find_finder(&self) -> Option<Regex> {
        let f = self.find.as_ref()?;
        let typed = f.searched.as_ref().is_some_and(|s| !s.0.is_empty());
        self.finder.clone().filter(|_| typed && !f.error)
    }

    /// The match selected, if there is one.
    fn find_selected(&self) -> Option<(usize, usize)> {
        let w = self.current;
        self.selection(w)
            .filter(|_| self.windows[w].selection_is_match)
    }

    /// Notes what replaces, for the replace field to start with next time,
    /// and for `Up`.
    fn note_replacement(&mut self, with: &With) {
        self.replacement = with.new.clone();
        if !with.new.is_empty() {
            self.search_recall.add(&with.new);
        }
    }

    /// Whether All replaces only to the end, or going back from the
    /// beginning: when there are matches on both sides of the one selected
    /// (the user's). Its button says `End` or `Beg` then, and once those
    /// are done, `All` for the rest.
    fn find_all_partly(&self) -> bool {
        let Some(f) = &self.find else {
            return false;
        };
        match (f.count, f.forward) {
            (Some((_, 0)) | None, _) => false,
            // Past those counted: some before it, at least.
            (Some((None, _)), true) => true,
            (Some((None, n)), false) => n > MOST_COUNTED,
            (Some((Some(i), _)), true) => i > 1,
            (Some((Some(i), n)), false) => i < n,
        }
    }

    /// The range to replace in: the selection if it looks there, else the
    /// whole text; when All goes only partly, from the match selected (or
    /// the cursor) to its end, or going back, from its start to the match.
    fn replace_range(&self, forward: bool) -> (usize, usize) {
        let (low, high) = self.scope_range().unwrap_or((0, self.text().len()));
        if !self.find_all_partly() {
            return (low, high);
        }
        let dot = self.dot();
        let (s, e) = self.find_selected().unwrap_or((dot, dot));
        match forward {
            true => (s.clamp(low, high), high),
            false => (low, e.clamp(low, high)),
        }
    }

    /// Notes what was just replaced: counts it, says how many so far, and
    /// highlights where they are.
    fn note_replaced(&mut self, n: usize, now: Vec<(usize, usize)>) {
        let Some(f) = &mut self.find else {
            return;
        };
        f.done += n;
        f.left = true;
        let room = MOST_COUNTED.saturating_sub(f.steps.iter().map(|s| s.places.len()).sum());
        let b = self.windows[f.window].buffer;
        let buffer = &mut self.buffers[b];
        let places = now
            .into_iter()
            .take(room)
            .map(|(s, e)| (buffer.new_position(s), buffer.new_position(e)))
            .collect();
        f.steps.push(Step { n, places });
        f.undone.clear();
        self.say_replaced("");
    }

    /// Says how many have been replaced, of those replaced and those left
    /// (the user's), after `first`.
    fn say_replaced(&mut self, first: &str) {
        let Some(done) = self.find.as_ref().map(|f| f.done) else {
            return;
        };
        let left = match self.find_finder() {
            Some(re) => {
                let (low, high) = self.scope_range().unwrap_or((0, self.text().len()));
                let hay = self.text().haystack();
                hay.find_all(&re, low, high).take(MOST_COUNTED + 1).count()
            }
            None => 0,
        };
        let msg = match left > MOST_COUNTED {
            true => format!("{first}Replaced {done} of {}+.", done + MOST_COUNTED),
            false => format!("{first}Replaced {done} of {}.", done + left),
        };
        self.set_message(&msg);
    }

    /// Forgets where the replacements are, as they've been undone, or the
    /// box is closing.
    fn forget_replaced(&mut self) {
        let Some(f) = &mut self.find else {
            return;
        };
        let b = self.windows[f.window].buffer;
        for (s, e) in f.steps.drain(..).flat_map(|s| s.places) {
            self.buffers[b].remove_position(s);
            self.buffers[b].remove_position(e);
        }
        f.undone.clear();
    }

    /// Return in the replace field, and the Once button: replaces the match
    /// selected, and goes to the next the way it's going.
    fn find_replace_once(&mut self) -> CommandResult {
        let (Some(re), Some(with)) = (self.find_finder(), self.find_with()) else {
            return Err(CommandError::bell());
        };
        self.note_replacement(&with);
        let forward = self.find.as_ref().is_none_or(|f| f.forward);
        let (low, high) = self.scope_range().unwrap_or((0, self.text().len()));
        let hay = self.text().haystack();
        // Still a match, as it's selected.
        let selected = self
            .find_selected()
            .filter(|&(s, e)| hay.find(&re, s.max(low), high) == Some((s, e)));
        drop(hay);
        let Some(m) = selected else {
            let dot = self.dot();
            return self.find_go(dot, forward, false);
        };
        self.seal_groups();
        let done = self.replace_found(&[m], &with, 1);
        self.seal_groups();
        let Some((n, now)) = done else {
            return Ok(());
        };
        let at = match (forward, now.first()) {
            (true, Some(&(_, e))) => e,
            _ => m.0,
        };
        self.note_replaced(n, now);
        // Not an empty match where the one replaced ends: it would be found
        // again and again.
        self.find_go(at, forward, true)
    }

    /// Alt+Return and the All button: replaces every match, in the
    /// selection if it looks there, as one change; or only those to the
    /// end, or the beginning, when its button says so.
    fn find_replace_all(&mut self) -> CommandResult {
        let (Some(re), Some(with)) = (self.find_finder(), self.find_with()) else {
            return Err(CommandError::bell());
        };
        self.note_replacement(&with);
        let forward = self.find.as_ref().is_none_or(|f| f.forward);
        let (low, high) = self.replace_range(forward);
        let found: Vec<_> = self.text().haystack().find_all(&re, low, high).collect();
        self.seal_groups();
        let done = self.replace_found(&found, &with, MOST_COUNTED);
        self.seal_groups();
        let Some((n, now)) = done else {
            return Ok(());
        };
        if n == 0 {
            return Err(self.not_found());
        }
        self.note_replaced(n, now);
        let dot = self.dot();
        if let Some(f) = &mut self.find {
            f.searched = None;
            f.from = dot;
            f.back_first = !forward;
        }
        Ok(())
    }

    /// Selects the next match from `at` the way it's going, round past the
    /// end; `skip_empty`, not an empty one at `at`.
    fn find_go(&mut self, at: usize, forward: bool, skip_empty: bool) -> CommandResult {
        let Some(re) = self.find_finder() else {
            return Err(CommandError::bell());
        };
        let (low, high) = self.scope_range().unwrap_or((0, self.text().len()));
        let at = at.clamp(low, high);
        let hay = self.text().haystack();
        let found = match forward {
            true => hay
                .find(&re, at, high)
                .and_then(|m| match skip_empty && m == (at, at) {
                    true => hay.find(&re, at + 1, high),
                    false => Some(m),
                })
                .or_else(|| hay.find(&re, low, high)),
            false => {
                let before = |until: usize| hay.find_last(&re, low, until).filter(|m| m.0 < at);
                before(at)
                    .or_else(|| at.checked_sub(1).and_then(before))
                    .or_else(|| hay.find_last(&re, low, high))
            }
        };
        let count = found.map_or((None, 0), |m| count_of(&hay, &re, low, high, m.0));
        drop(hay);
        match found {
            Some((s, e)) => self.select_match(s, e),
            None => {
                self.end_selection(self.current);
                self.set_dot(at);
            }
        }
        if let Some(f) = &mut self.find {
            f.count = Some(count);
            f.from = found.map_or(at, |m| m.0);
            f.left = true;
            // What's typed next is a step of its own for `pr_undo`.
            if let Some(p) = &mut self.prompt {
                p.typing = false;
            }
        }
        if found.is_none() {
            let none = "None left.";
            let msg = match self.message.is_empty() {
                true => none.to_string(),
                false => format!("{} {none}", self.message),
            };
            self.set_message(&msg);
        }
        Ok(())
    }

    /// `^Z` and `^Y` in the box, once Return or a click has gone to a match
    /// or replaced and nothing's been typed since: undo and redo the text.
    pub(crate) fn find_undo(&mut self, back: bool) -> Option<CommandResult> {
        self.find_window()?;
        let f = self.find.as_ref()?;
        if !f.left {
            return None;
        }
        // Not what was done before it opened.
        if back && f.steps.is_empty() {
            return Some(Err(CommandError::msg("No replacements left to undo.")));
        }
        if !back && f.undone.is_empty() {
            return Some(Err(CommandError::msg("No replacements to redo.")));
        }
        let b = self.windows[f.window].buffer;
        // Where the step's replacements are, before it's undone.
        let places: Vec<(usize, usize)> = match back {
            true => f.steps.last().map_or(Vec::new(), |s| {
                let buffer = &self.buffers[b];
                s.places
                    .iter()
                    .map(|&(s, e)| (buffer.pos(s), buffer.pos(e)))
                    .collect()
            }),
            false => Vec::new(),
        };
        let done = match back {
            true => self.undo(),
            false => self.redo(),
        };
        let mut first = String::new();
        if done.is_ok()
            && let Some(f) = &mut self.find
        {
            if back {
                let step = f.steps.pop().expect("a step to undo");
                for (s, e) in step.places {
                    self.buffers[b].remove_position(s);
                    self.buffers[b].remove_position(e);
                }
                f.done -= step.n;
                f.undone.push(Undone { n: step.n, places });
                if step.n > 1 {
                    first = format!("Undid {} replacements; this is the first. ", step.n);
                }
            } else {
                let step = f.undone.pop().expect("a step to redo");
                let buffer = &mut self.buffers[b];
                let places = step
                    .places
                    .into_iter()
                    .map(|(s, e)| (buffer.new_position(s), buffer.new_position(e)))
                    .collect();
                f.done += step.n;
                f.steps.push(Step { n: step.n, places });
            }
        }
        // Counted before it searches again, while what it looks for is known.
        if done.is_ok() {
            self.say_replaced(&first);
        }
        // Undone, the match it brings back is selected again, to replace
        // again; redone, the next the way it's going, as when it was
        // replaced (the user's, 2026-12-27: both went on from the cursor,
        // after the match undone).
        let forward = self.find.as_ref().is_none_or(|f| f.forward);
        let dot = self.dot();
        let (from, back_first) = match self.selection(self.current) {
            Some((s, _)) if back => (s, false),
            Some((s, e)) => match forward {
                true => (e, false),
                false => (s, true),
            },
            None => (dot, false),
        };
        if let Some(f) = &mut self.find {
            f.searched = None;
            f.from = from;
            f.back_first = back_first;
        }
        if let Some(p) = &mut self.prompt {
            p.typing = false;
        }
        Some(done)
    }

    /// The replacements window `w` shows from `from` to `until`, to show in
    /// green.
    pub(crate) fn replaced_in(
        &self,
        w: WindowId,
        from: usize,
        until: usize,
    ) -> Vec<(usize, usize)> {
        let Some(f) = self.find.as_ref().filter(|_| self.find_window() == Some(w)) else {
            return Vec::new();
        };
        let b = &self.buffers[self.windows[w].buffer];
        let mut all: Vec<_> = f
            .steps
            .iter()
            .flat_map(|s| &s.places)
            .map(|&(s, e)| (b.pos(s), b.pos(e)))
            .filter(|&(s, e)| s < e && e > from && s < until)
            .collect();
        all.sort_unstable();
        all
    }

    /// After each command: searches again if what's typed, a toggle or the
    /// scope changed.
    pub(crate) fn follow_find(&mut self) {
        let Some((p, replace)) = self.find_fields() else {
            return;
        };
        let replace = replace.answer();
        // Keeping case changes what replaces, not what's found.
        let options = FindOptions {
            keep_case: false,
            ..self.find_options
        };
        let now = (p.answer(), options, self.scope_range());
        let Some(f) = &mut self.find else {
            return;
        };
        // Typed in a field: ^Z and ^Y are the field's again.
        if f.replace_seen != replace {
            f.replace_seen = replace;
            f.left = false;
        }
        if f.searched.as_ref() == Some(&now) {
            return;
        }
        let typed = f.searched.as_ref().is_some_and(|s| s.0 != now.0);
        f.left &= !typed;
        f.searched = Some(now.clone());
        self.find_as_typed(&now.0, now.1);
    }

    /// Selects the first match from where searching starts, round past the
    /// end if need be; or with none, goes back there.
    fn find_as_typed(&mut self, query: &str, options: FindOptions) {
        let Some(f) = &self.find else {
            return;
        };
        let (from, back) = (f.from, f.back_first);
        let w = self.current;
        let (low, high) = self.scope_range().unwrap_or((0, self.text().len()));
        let from = from.clamp(low, high);
        let re = match query.is_empty() {
            true => None,
            false => match finder_with(query, options) {
                Ok(re) => Some(re),
                Err(e) => {
                    self.set_message(&format!("Can't search for that: {e}"));
                    None
                }
            },
        };
        let Some(re) = re else {
            self.end_selection(w);
            self.set_dot(from);
            if let Some(f) = &mut self.find {
                f.count = None;
                f.error = !query.is_empty();
            }
            return;
        };
        let hay = self.text().haystack();
        let found = match back {
            true => hay
                .find_last(&re, low, from)
                .or_else(|| hay.find_last(&re, low, high)),
            false => hay
                .find(&re, from, high)
                .or_else(|| hay.find(&re, low, high)),
        };
        let count = found.map_or((None, 0), |m| count_of(&hay, &re, low, high, m.0));
        drop(hay);
        self.finder = Some(re);
        self.search = query.to_string();
        match found {
            Some((s, e)) => self.select_match(s, e),
            None => {
                self.end_selection(w);
                self.set_dot(from);
            }
        }
        if let Some(f) = &mut self.find {
            f.count = Some(count);
            f.error = false;
            if let (true, Some((s, _))) = (back, found) {
                f.from = s;
                f.back_first = false;
            }
        }
    }

    /// Return, F3 and `^\`: the next match, or the one before, round past
    /// the end; outside the box, opens it.
    fn find_step(&mut self, forward: bool) -> CommandResult {
        if self.find_window().is_none() {
            return self.open_find(!forward);
        }
        let Some(re) = self.find_finder() else {
            return Err(CommandError::bell());
        };
        let w = self.current;
        let dot = self.dot();
        let cur = self
            .selection(w)
            .filter(|_| self.windows[w].selection_is_match)
            .unwrap_or((dot, dot));
        let (low, high) = self.scope_range().unwrap_or((0, self.text().len()));
        let hay = self.text().haystack();
        let found = if forward {
            // Past an empty match, as it's where the cursor is.
            let at = if cur.0 == cur.1 { cur.1 + 1 } else { cur.1 };
            hay.find(&re, at.max(low), high)
                .or_else(|| hay.find(&re, low, high))
        } else {
            // Starting before this one; a match may end inside it.
            let before = |until: usize| hay.find_last(&re, low, until).filter(|m| m.0 < cur.0);
            cur.1
                .checked_sub(1)
                .and_then(before)
                .or_else(|| before(cur.0))
                .or_else(|| hay.find_last(&re, low, high))
        };
        let Some((s, e)) = found else {
            drop(hay);
            return Err(self.not_found());
        };
        let count = count_of(&hay, &re, low, high, s);
        drop(hay);
        self.select_match(s, e);
        if let Some(f) = &mut self.find {
            f.from = s;
            f.forward = forward;
            f.back_first = false;
            f.count = Some(count);
            f.left = true;
            // What's typed next is a step of its own for `pr_undo`.
            if let Some(p) = &mut self.prompt {
                p.typing = false;
            }
        }
        Ok(())
    }

    /// Turns a toggle on or off; the search follows (`follow_find`).
    fn find_toggle(&mut self, t: Toggle) -> CommandResult {
        if self.find_window().is_none() {
            return Err(CommandError::bell());
        }
        let o = &mut self.find_options;
        match t {
            Toggle::KeepCase => o.keep_case = !o.keep_case,
            Toggle::Case => o.case = !o.case,
            Toggle::Word => o.word = !o.word,
            Toggle::Regex => o.regex = !o.regex,
            Toggle::Selection if self.scope_range().is_some() => self.end_scope(),
            Toggle::Selection => {
                let Some((s, e)) = self.find.as_ref().and_then(|f| f.scope_was) else {
                    return Err(CommandError::msg(
                        "Nothing to look in: select the lines first, then open the find box.",
                    ));
                };
                let len = self.text().len();
                self.scope_asked = Some((s.min(len), e.min(len)));
                self.take_scope_asked();
                // In it, so it lasts (`check_scope`), searching from its top.
                self.set_dot(s.min(len));
                if let Some(f) = &mut self.find {
                    f.from = s.min(len);
                }
            }
        }
        Ok(())
    }

    /// The wheel is scrolling the find box's window: how it was first, to
    /// go back to.
    pub(crate) fn note_find_scroll(&mut self, w: WindowId) {
        if self.find_scrolled.is_none() {
            let win = &self.windows[w];
            let top = self.buffers[win.buffer].pos(win.top);
            self.find_scrolled = Some((top, win.hscroll, win.slide));
        }
    }

    /// A key, or a paste, after the wheel scrolled the find box's window:
    /// if its cursor is out of sight, the window goes back to how it was,
    /// and that's all the key does. Whether it did.
    pub(crate) fn back_from_find_scroll(&mut self) -> bool {
        let Some((top, hscroll, slide)) = self.find_scrolled.take() else {
            return false;
        };
        let Some(w) = self.find_window() else {
            return false;
        };
        if self.cursor_in_sight(w) {
            return false;
        }
        let win = &mut self.windows[w];
        (win.hscroll, win.slide) = (hscroll, slide);
        let (b, t) = (win.buffer, win.top);
        self.buffers[b].set_pos(t, top);
        true
    }

    /// Whether window `w` shows its cursor, below the box's rows and
    /// across, where lines don't wrap.
    fn cursor_in_sight(&self, w: WindowId) -> bool {
        let win = &self.windows[w];
        let buffer = &self.buffers[win.buffer];
        let (top, dot) = (buffer.pos(win.top), buffer.pos(win.dot));
        let height = win.height.saturating_sub(self.find_rows(w)).max(1);
        if self.rows_down(self.view(w), top, dot, height).is_none() {
            return false;
        }
        if buffer.wrap {
            return true;
        }
        let col = crate::column::column_of(&buffer.text, dot);
        let room = self.text_width(w).saturating_sub(2).max(1);
        let h = win.slide;
        (h == 0 || col > h) && col <= h + room
    }

    /// Esc: closes the box, leaving the match selected; F3 goes on from it.
    /// Closes the box; `come_back`, Esc, to where `^\\` was pressed, if it
    /// was.
    pub(crate) fn close_find(&mut self, come_back: bool) {
        if self.find_window().is_none() {
            return;
        }
        self.forget_replaced();
        self.find_scrolled = None;
        let Some(p) = self.prompt.take_if(|p| p.purpose.is_find()) else {
            return;
        };
        self.mode = p.return_mode;
        let Some(f) = self.find.take() else {
            return;
        };
        let back = f.back.map(|(dot, top)| {
            let b = self.current_buffer();
            let at = (b.pos(dot), b.pos(top));
            b.remove_position(dot);
            b.remove_position(top);
            at
        });
        let (find, replace) = match f.in_replace {
            true => (f.other.as_ref().unwrap_or(&p), Some(&p)),
            false => (&p, f.other.as_ref()),
        };
        if let Some(r) = replace {
            self.replacement = r.answer();
        }
        let answer = find.answer();
        if !answer.is_empty() && !f.error {
            self.search_recall.add(&answer);
            self.search_forward = f.forward;
        }
        // Lines selected when it opened stay the scope, however it closes
        // and whatever it found, until the cursor leaves them (the user's,
        // 2026-12-27; until then Esc, and a click, could give them back
        // selected).
        if let (true, Some((dot, top))) = (come_back, back) {
            self.end_selection(self.current);
            self.set_dot(dot);
            self.set_top(top);
        }
    }

    /// Alt+N and the Next button: the next match the way it's going, this
    /// one left as it is.
    fn find_skip(&mut self) -> CommandResult {
        let forward = self.find.as_ref().is_none_or(|f| f.forward);
        self.find_step(forward)
    }

    /// `^\\` in the box: Esc comes back here, to the match selected or the
    /// cursor, and the window as it is.
    fn find_come_back_here(&mut self) -> CommandResult {
        let at = self.find_selected().map_or(self.dot(), |m| m.0);
        let top = self.top();
        let Some(f) = &mut self.find else {
            return Err(CommandError::bell());
        };
        let b = &mut self.buffers[self.windows[f.window].buffer];
        let ids = (b.new_position(at), b.new_position(top));
        if let Some((d, t)) = f.back.replace(ids) {
            b.remove_position(d);
            b.remove_position(t);
        }
        self.set_message("Esc comes back here.");
        Ok(())
    }

    /// What follows what's typed in the box: the count, the toggles, and
    /// with `buttons`, the buttons.
    fn find_after(&self, count: &str, buttons: bool) -> Vec<(String, Style, Option<Part>)> {
        // The count apart from what's typed by a column of the box, and on
        // the text's own background, so it's not taken for a button (the
        // user's).
        let mut after = vec![(" ".into(), Style::FindBox, None)];
        if !count.is_empty() {
            after.push((format!(" {count} "), Style::FindCount, None));
            after.push((" ".into(), Style::FindBox, None));
        }
        for (t, s) in TOGGLES {
            let on = match t {
                Toggle::Case => self.find_options.case,
                Toggle::Word => self.find_options.word,
                Toggle::Regex => self.find_options.regex,
                Toggle::Selection => self.scope_range().is_some(),
                Toggle::KeepCase => false,
            };
            let style = match on {
                true => Style::FindOn,
                false => Style::FindBox,
            };
            // The space after it takes its clicks too, so the targets touch.
            after.push((s.into(), style, Some(Part::Toggle(t))));
            after.push((" ".into(), Style::FindBox, Some(Part::Toggle(t))));
        }
        if buttons {
            // Blocks of three columns, as a mode line's buttons, a column
            // of the box between them; the last at the box's edge.
            after.push((" ↑ ".into(), Style::FindButton, Some(Part::Previous)));
            after.push((" ".into(), Style::FindBox, None));
            after.push((" ↓ ".into(), Style::FindButton, Some(Part::Next)));
        }
        after
    }

    /// What follows what replaces, in the replace row: keep case, and with
    /// `buttons`, the buttons.
    fn replace_after(&self, buttons: bool) -> Vec<(String, Style, Option<Part>)> {
        let mut after = vec![(" ".into(), Style::FindBox, None)];
        let style = match self.find_options.keep_case {
            true => Style::FindOn,
            false => Style::FindBox,
        };
        let part = Some(Part::Toggle(Toggle::KeepCase));
        after.push(("AB".into(), style, part));
        after.push((" ".into(), Style::FindBox, part));
        if buttons {
            let forward = self.find.as_ref().is_none_or(|f| f.forward);
            let all = match (self.find_all_partly(), forward) {
                (false, _) => " All ",
                (true, true) => " End ",
                (true, false) => " Beg ",
            };
            after.push((" Once ".into(), Style::FindButton, Some(Part::Once)));
            after.push((" ".into(), Style::FindBox, None));
            after.push((" Next ".into(), Style::FindButton, Some(Part::Skip)));
            after.push((" ".into(), Style::FindBox, None));
            after.push((all.into(), Style::FindButton, Some(Part::All)));
        }
        after
    }

    /// The box, if it's open in window `w`.
    pub(crate) fn find_layout(&self, w: WindowId) -> Option<Layout> {
        if self.find_window() != Some(w) {
            return None;
        }
        let (find, replace) = self.find_fields()?;
        let f = self.find.as_ref()?;
        let pane = self.windows[w].width;
        let width = pane.min(BOX_WIDTH);
        let left = pane - width;
        let count = match (f.error, f.count) {
            (true, _) => "Not a regex".to_string(),
            (false, None) => String::new(),
            (false, Some((_, 0))) => "No results".to_string(),
            (false, Some((index, n))) => {
                let index = index.map_or("?".to_string(), |i| i.to_string());
                match n > MOST_COUNTED {
                    true => format!("{index} of {MOST_COUNTED}+"),
                    false => format!("{index} of {n}"),
                }
            }
        };
        // After what's typed: the count, as wide as it is (the user's), the
        // toggles and the buttons; without the buttons where that leaves
        // too little room.
        let fits = |after: Vec<(String, Style, Option<Part>)>| {
            (width.saturating_sub(width_of(&after) + 1) >= LEAST_TYPED_ROOM).then_some(after)
        };
        let after =
            fits(self.find_after(&count, true)).unwrap_or_else(|| self.find_after(&count, false));
        let replace_after =
            fits(self.replace_after(true)).unwrap_or_else(|| self.replace_after(false));
        let rows_of = [(find, false, after), (replace, true, replace_after)];
        let typing = self.prompt.as_ref().is_some_and(|p| p.purpose.is_find());
        let (mut rows, mut parts, mut cursor, mut field_starts) =
            (Vec::new(), Vec::new(), None, [0, 0]);
        for (row, (p, is_replace, after)) in rows_of.into_iter().enumerate() {
            // What's typed gets the rest, less a space before it.
            let field = width.saturating_sub(width_of(&after) + 1).max(4);
            let focus = typing && f.in_replace == is_replace;
            let name = if is_replace { "Replace" } else { "Find" };
            let shown = match focus {
                true => self.shown_prompt(p),
                false => std::borrow::Cow::Borrowed(p),
            };
            let (typed, at, start) = field_parts(&shown, field, focus, name);
            if focus {
                cursor = Some((left + 1 + at, row));
            }
            field_starts[usize::from(is_replace)] = start;
            let mut row_parts = vec![(" ".to_string(), Style::FindBox)];
            row_parts.extend(typed);
            parts.push((row, 1, field, Part::Field(is_replace)));
            let mut col = 1 + field;
            for (s, style, part) in after {
                let n = s.width();
                if let Some(part) = part {
                    parts.push((row, col, n, part));
                }
                row_parts.push((s, style));
                col += n;
            }
            let row_parts: Vec<(&str, Style)> =
                row_parts.iter().map(|(s, st)| (s.as_str(), *st)).collect();
            rows.push(row_of(&row_parts, width, Some(Style::FindBox)));
        }
        Some(Layout {
            left,
            width,
            rows,
            cursor,
            parts: parts
                .into_iter()
                .filter(|&(_, c, n, _)| c + n <= width)
                .map(|(r, c, n, t)| (r, left + c, n, t))
                .collect(),
            field_starts,
        })
    }

    /// The matches in window `w` from `from` to `until`, to highlight while
    /// the box is open there.
    pub(crate) fn found_in(&self, w: WindowId, from: usize, until: usize) -> Vec<(usize, usize)> {
        let ok = self
            .find
            .as_ref()
            .is_some_and(|f| !f.error && f.count.is_some());
        let Some(re) = self
            .finder
            .as_ref()
            .filter(|_| ok && self.find_window() == Some(w))
        else {
            return Vec::new();
        };
        let text = &self.buffers[self.windows[w].buffer].text;
        let (low, high) = self.scope_in(w).unwrap_or((0, text.len()));
        let (from, until) = (from.max(low), until.min(high));
        if from >= until {
            return Vec::new();
        }
        // From the start of the line, for `^` and `\b`.
        let hay = text.haystack_of(text.bol(from), until);
        // Empty ones too (`\b`), shown on the character after them.
        hay.find_all(re, text.bol(from).max(low), until)
            .filter(|&(s, e)| e > from || (s == e && s >= from))
            .collect()
    }

    /// The message line while the box is open: what's been said, or else
    /// the keys.
    pub(crate) fn find_message(&self) -> String {
        if !self.message.is_empty() {
            return self.message.clone();
        }
        let mode = crate::bindings::Mode::Prompt;
        let key = |c| self.key_text(mode, c);
        let text_mode = self.prompt.as_ref().map_or(mode, |p| p.return_mode);
        let f = self.find.as_ref();
        let forward = f.is_none_or(|f| f.forward);
        // The other way: the key that finds that way in the text (`^R`, `^F`).
        let other_way = match forward {
            true => self.key_text(text_mode, "find_previous"),
            false => self.key_text(text_mode, "find"),
        };
        let (next, back) = match forward {
            true => ("next", "prev"),
            false => ("prev", "next"),
        };
        // Not Tab, which goes between them as anywhere, nor the toggles'
        // keys, which don't fit, and the toggles are there to see (the
        // user's).
        let all = key("find_replace_all");
        let how = match (self.find_all_partly(), forward) {
            (false, _) => "all",
            (true, true) => "to the end",
            (true, false) => "to the start",
        };
        let in_replace = f.is_some_and(|f| f.in_replace);
        let parts = match in_replace {
            true => vec![
                (key("exit_prompt_mode"), "replace one".into()),
                (key("find_skip"), next.into()),
                (all, format!("replace {how}")),
                (key("find_keep_case"), "keep case".into()),
                (key("pr_abort"), "close".into()),
                (key("find_come_back_here"), "come back here".into()),
            ],
            false => vec![
                (key("exit_prompt_mode"), next.into()),
                (other_way, back.into()),
                (key("pr_abort"), "close".into()),
                (key("find_match_case"), "case".into()),
                (key("find_whole_word"), "word".into()),
                (key("find_regex"), "regex".into()),
                (key("find_in_selection"), "in selection".into()),
                (key("find_come_back_here"), "come back here".into()),
            ],
        };
        // Past the screen's edge, a `$` says there's more (drawing it).
        parts
            .into_iter()
            .filter_map(|(k, does)| Some(format!("{}: {does}", k?)))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// New: a drag from what's typed in the field with the cursor selects
    /// from where it began, past either end of the field to its ends.
    pub(crate) fn find_drag(&mut self, w: WindowId, anchor: usize, col: usize) {
        let Some(l) = self.find_layout(w) else {
            return;
        };
        let Some(in_replace) = self.find.as_ref().map(|f| f.in_replace) else {
            return;
        };
        let field = l.parts.iter().find(|p| p.3 == Part::Field(in_replace));
        let (Some(&(_, at, n, _)), Some(p)) = (field, &mut self.prompt) else {
            return;
        };
        let col = col.clamp(at, at + n.saturating_sub(1));
        let i = match col + 1 >= at + n {
            true => p.text.len(),
            false => field_place(p, l.field_starts[usize::from(in_replace)], col - at),
        };
        p.cursor = i;
        p.mark = (i != anchor).then_some(anchor);
    }

    /// A click on the box: in what's typed, the cursor goes there; a toggle
    /// turns on or off; a button does what its key does. Whether it was on
    /// the box.
    pub(crate) fn find_click(&mut self, w: WindowId, row: usize, col: usize) -> bool {
        let Some(l) = self.find_layout(w) else {
            return false;
        };
        if col < l.left || row >= l.rows.len() {
            return false;
        }
        let Some(&(_, at, _, part)) = l
            .parts
            .iter()
            .find(|&&(r, c, n, _)| r == row && col >= c && col < c + n)
        else {
            return true;
        };
        let done = match part {
            Part::Field(is_replace) => {
                // Back in the fields: ^Z and ^Y are theirs.
                if let Some(f) = &mut self.find {
                    f.left = false;
                }
                if self
                    .find
                    .as_ref()
                    .is_some_and(|f| f.in_replace != is_replace)
                {
                    let _ = self.find_other_field();
                }
                if let Some(p) = &mut self.prompt {
                    let i = field_place(p, l.field_starts[usize::from(is_replace)], col - at);
                    p.cursor = i;
                    p.fresh = false;
                    p.mark = None;
                    self.answer_drag = Some(i);
                }
                Ok(())
            }
            Part::Toggle(t) => self.find_toggle(t),
            Part::Previous => self.find_step(false),
            Part::Next => self.find_step(true),
            Part::Skip => self.find_skip(),
            Part::Once => self.find_replace_once(),
            Part::All => self.find_replace_all(),
        };
        if let Err(e) = done {
            self.fail(e);
        }
        true
    }

    /// In the box, a key that finds in the text (`find`, `find_previous`,
    /// `search_again` and its ways: `^F`, `^R`, F3, F2) steps through the
    /// matches instead of doing what it would at a question. Not a key
    /// that types, such as `/` and `\` with the original Zilch's keys on,
    /// which type, or quote, in the box (the user's, 2027-01-01).
    pub(crate) fn find_keys(&self, keys: &[crate::keys::Key]) -> Option<crate::bindings::Action> {
        self.find_window()?;
        if let [key] = keys
            && key.typed_char().is_some_and(|c| !c.is_control())
        {
            return None;
        }
        let mode = self
            .prompt
            .as_ref()
            .filter(|p| p.purpose.is_find())?
            .return_mode;
        match self.bindings.lookup(mode, keys) {
            crate::bindings::Lookup::Found(a @ crate::bindings::Action::Command(c))
                if [
                    "find",
                    "find_previous",
                    "search_again",
                    "search_again_forward",
                    "search_again_backward",
                ]
                .contains(&c.as_str()) =>
            {
                Some(a.clone())
            }
            _ => None,
        }
    }

    /// F3 in the box: on the way it last went.
    pub(crate) fn find_again(&mut self) -> Option<CommandResult> {
        self.find_window()?;
        let forward = self.find.as_ref()?.forward;
        Some(self.find_step(forward))
    }

    /// Whether the box would hide text in window `w` that reaches to
    /// column `reach`.
    pub(crate) fn find_covers(&self, w: WindowId, reach: usize) -> bool {
        self.find_window() == Some(w)
            && self.windows[w].width.min(BOX_WIDTH) + reach > self.windows[w].width
    }

    /// Return in the box: in the replace field, replaces the match and goes
    /// on; in the find field, the next match the way it's going, or with
    /// `shifted` the other way.
    pub(crate) fn find_return(&mut self, shifted: bool) -> CommandResult {
        let Some(f) = &self.find else {
            return Err(CommandError::bell());
        };
        match (f.in_replace, f.forward ^ shifted) {
            (true, _) => self.find_replace_once(),
            (false, forward) => self.find_step(forward),
        }
    }
}

// ---- Commands --------------------------------------------------------------

/// Return in the box; with Shift, where it arrives, the other way.
pub(crate) fn find_return(e: &mut Editor, shifted: bool) -> CommandResult {
    e.find_return(shifted)
}

/// `^F` in `default`: opens the box; in it, the next match, and the way is
/// forward.
pub fn find(e: &mut Editor) -> CommandResult {
    e.find_step(true)
}

/// `^R` in `default`: in the box, the match before, and the way is back;
/// outside it, opens it, looking back.
pub fn find_previous(e: &mut Editor) -> CommandResult {
    e.find_step(false)
}

/// `c` with the original Zilch's keys: opens the box looking forward, the
/// cursor in the replace field, as the original's query replace began; in
/// the box, to the replace field.
pub fn find_to_replace(e: &mut Editor) -> CommandResult {
    if e.find_window().is_none() {
        e.open_find(false)?;
        // What it finds, there to see: the last search, or the text
        // selected, which is put in only once a field has the cursor.
        if let Some(p) = e.prompt.as_mut()
            && !p.selected.is_empty()
        {
            p.set_answer(&p.selected.clone());
            p.started_selected = true;
            p.fresh = true;
        }
    }
    match e.find.as_ref().is_some_and(|f| f.in_replace) {
        true => Ok(()),
        false => e.find_other_field(),
    }
}

pub fn find_skip(e: &mut Editor) -> CommandResult {
    e.find_skip()
}

pub fn find_come_back_here(e: &mut Editor) -> CommandResult {
    e.find_come_back_here()
}

/// Alt+Enter and Ctrl+Alt+Enter in the replace field: replaces every
/// match. Not in the find field, where nothing's replaced (the user's);
/// the All button does it from either.
pub fn find_replace_all(e: &mut Editor) -> CommandResult {
    if !e.find.as_ref().is_some_and(|f| f.in_replace) {
        return Err(CommandError::bell());
    }
    e.find_replace_all()
}

/// `Shift+Tab` in the box: the other field (`Tab` too, through
/// `pr_complete`).
pub fn find_other_field(e: &mut Editor) -> CommandResult {
    e.find_other_field()
}

pub fn find_keep_case(e: &mut Editor) -> CommandResult {
    e.find_toggle(Toggle::KeepCase)
}

pub fn find_match_case(e: &mut Editor) -> CommandResult {
    e.find_toggle(Toggle::Case)
}

pub fn find_whole_word(e: &mut Editor) -> CommandResult {
    e.find_toggle(Toggle::Word)
}

pub fn find_regex(e: &mut Editor) -> CommandResult {
    e.find_toggle(Toggle::Regex)
}

pub fn find_in_selection(e: &mut Editor) -> CommandResult {
    e.find_toggle(Toggle::Selection)
}
