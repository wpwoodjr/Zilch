//! New (the user's, 2026-12-25): VS Code's find box, in `new`. It floats at
//! the top right of the window, or takes a row above the text where it
//! would hide some. It searches as you type, highlights every match the
//! window shows and counts them ("3 of 12"), and has toggles for capitals,
//! whole words, regular expressions and looking in the selection (the
//! search scope, `search::Scope`). Return goes to the next match, Esc closes
//! it and leaves the match selected, and searches wrap around the end. The
//! original asked on the message line, as `og-zilch` and `default` still do
//! (search.rs).

use crate::commands::{CommandError, CommandResult};
use crate::editor::Editor;
use crate::prompt::Purpose;
use crate::screen::{Row, Style, row_of};
use crate::text::Haystack;
use crate::window::WindowId;
use regex_automata::meta::Regex;
use unicode_width::UnicodeWidthStr;

/// How the find box searches, kept from one time to the next, as VS Code
/// does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FindOptions {
    /// Capitals count, as Zilch's searches never did.
    pub case: bool,
    /// Only whole words: no letter, digit or `_` just before or after.
    pub word: bool,
    /// A regular expression, as the regex crate has them.
    pub regex: bool,
}

/// The most matches counted; past it, "of 9999+".
const MOST_COUNTED: usize = 9_999;
/// How wide the box is, at most.
const BOX_WIDTH: usize = 58;
/// Room for the count: "9999 of 9999+".
const COUNT_WIDTH: usize = 13;
/// What's typed has at least this much room, if the box can fit it.
const LEAST_TYPED_ROOM: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toggle {
    Case,
    Word,
    Regex,
    Selection,
}

/// A part of the box a click does something on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    /// What's typed: the cursor goes there.
    Field,
    Toggle(Toggle),
    /// The buttons, as VS Code's: the match before and the next. No `×`:
    /// Esc closes it, and so does a click in the text.
    Previous,
    Next,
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
    /// The selection of several lines it opened with, as it was selected
    /// (anchor, head), to have back if it closes with no match.
    lines: Option<(usize, usize)>,
    /// Something was typed, or Return or another key went to a match: Esc
    /// then leaves the match, not the lines it opened with.
    moved: bool,
}

/// What was searched for, how, and where.
type Searched = (String, FindOptions, Option<(usize, usize)>);

/// The box as drawn in its window: from column `left`, its row, where the
/// cursor is in it, where each part a click does something on is (column
/// and width), and the first character of what's typed that shows.
pub(crate) struct Layout {
    pub left: usize,
    pub width: usize,
    pub row: Row,
    pub cursor: usize,
    pub parts: Vec<(usize, usize, Part)>,
    pub field_start: usize,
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
fn field_widths(p: &crate::prompt::Prompt) -> Vec<usize> {
    p.text
        .iter()
        .map(|c| p.shown(&c.to_string()).width())
        .collect()
}

impl Editor {
    /// The window the find box is open in.
    pub(crate) fn find_window(&self) -> Option<WindowId> {
        let open = self.prompt.as_ref().is_some_and(|p| p.purpose.is_find());
        self.find.as_ref().filter(|_| open).map(|f| f.window)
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
        let lines = several.and_then(|_| {
            let (anchor, head) = self.windows[w].selection?;
            let b = self.current_buffer();
            Some((b.pos(anchor), b.pos(head)))
        });
        if several.is_some() {
            self.scope_asked = several;
            self.take_scope_asked();
        }
        let scope = self.scope_range();
        let from = match scope.or(selection) {
            Some((s, e)) => match back {
                true => e,
                false => s,
            },
            None => self.dot(),
        };
        self.ask("Find: ", Purpose::Find);
        if let Some(p) = &mut self.prompt {
            p.selected = seed;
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
            lines,
            moved: false,
        });
        Ok(())
    }

    /// After each command: searches again if what's typed, a toggle or the
    /// scope changed.
    pub(crate) fn follow_find(&mut self) {
        let Some(p) = self.prompt.as_ref().filter(|p| p.purpose.is_find()) else {
            return;
        };
        let now = (p.answer(), self.find_options, self.scope_range());
        // What it started with has been typed over or edited.
        let edited = !p.fresh;
        let Some(f) = &mut self.find else {
            return;
        };
        f.moved |= edited;
        if f.searched.as_ref() == Some(&now) {
            return;
        }
        f.moved |= f.searched.as_ref().is_some_and(|s| s.0 != now.0);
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
        let Some(f) = &self.find else {
            return Err(CommandError::bell());
        };
        let typed = f.searched.as_ref().is_some_and(|s| !s.0.is_empty());
        let Some(re) = self.finder.clone().filter(|_| typed && !f.error) else {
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
            f.moved = true;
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

    /// Esc: closes the box, leaving the match selected; F3 goes on from it.
    pub(crate) fn close_find(&mut self) {
        let Some(p) = self.prompt.take_if(|p| p.purpose.is_find()) else {
            return;
        };
        self.mode = p.return_mode;
        let Some(f) = self.find.take() else {
            return;
        };
        let answer = p.answer();
        if !answer.is_empty() && !f.error {
            self.search_recall.add(&answer);
            self.search_forward = f.forward;
        }
        // Nothing found, or nothing done but the first search: the lines it
        // opened with are selected again, as the question's Esc leaves them.
        let w = self.current;
        let matched = self.selection(w).is_some() && self.windows[w].selection_is_match;
        if let (false, Some((anchor, head))) = (matched && f.moved, f.lines) {
            self.end_scope();
            let len = self.text().len();
            self.set_selection(anchor.min(len), head.min(len));
            // Selected, not found: the marks go on it.
            self.windows[w].selection_is_match = false;
            self.mark_entered_selection();
        }
    }

    /// What follows what's typed in the box: the count, padded to `pad`,
    /// the toggles, and with `buttons`, the buttons.
    fn find_after(
        &self,
        count: &str,
        pad: usize,
        buttons: bool,
    ) -> Vec<(String, Style, Option<Part>)> {
        let mut after = vec![(format!(" {count:<pad$} "), Style::FindBox, None)];
        for (t, s) in TOGGLES {
            let on = match t {
                Toggle::Case => self.find_options.case,
                Toggle::Word => self.find_options.word,
                Toggle::Regex => self.find_options.regex,
                Toggle::Selection => self.scope_range().is_some(),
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

    /// The box, if it's open in window `w`, and its pane is wide enough.
    pub(crate) fn find_layout(&self, w: WindowId) -> Option<Layout> {
        if self.find_window() != Some(w) {
            return None;
        }
        let (p, f) = (self.prompt.as_ref()?, self.find.as_ref()?);
        let pane = self.windows[w].width;
        let width = pane.min(BOX_WIDTH);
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
        // After what's typed: the count, the toggles and the buttons. Where
        // that leaves too little room, without the buttons, then the count
        // as short as it is.
        let fits = |pad: usize, buttons: bool| {
            let after = self.find_after(&count, pad, buttons);
            let n: usize = after.iter().map(|(s, ..)| s.width()).sum();
            (width.saturating_sub(n + 1) >= LEAST_TYPED_ROOM).then_some(after)
        };
        let after = fits(COUNT_WIDTH, true)
            .or_else(|| fits(COUNT_WIDTH, false))
            .unwrap_or_else(|| self.find_after(&count, 0, false));
        let after_width: usize = after.iter().map(|(s, ..)| s.width()).sum();
        // What's typed gets the rest, less a space before it.
        let field = width.saturating_sub(after_width + 1).max(4);
        let widths = field_widths(p);
        let shown_from = |from: usize| widths[from..p.cursor].iter().sum::<usize>();
        // Too long: from where the cursor still shows.
        let mut start = 0;
        while shown_from(start) > field.saturating_sub(1) {
            start += 1;
        }
        let (mut typed, mut used) = (String::new(), 0);
        for (c, w) in p.text[start..].iter().zip(&widths[start..]) {
            if used + w > field {
                break;
            }
            typed.push_str(&p.shown(&c.to_string()));
            used += w;
        }
        let field_style = match p.fresh {
            true => Style::Selected,
            false => Style::FindField,
        };
        let mut row_parts: Vec<(String, Style)> = vec![
            (" ".into(), Style::FindBox),
            (typed, field_style),
            (" ".repeat(field - used), Style::FindField),
        ];
        let mut parts = vec![(1, field, Part::Field)];
        let mut col = 1 + field;
        for (s, style, part) in after {
            let n = s.width();
            if let Some(part) = part {
                parts.push((col, n, part));
            }
            row_parts.push((s, style));
            col += n;
        }
        let row_parts: Vec<(&str, Style)> =
            row_parts.iter().map(|(s, st)| (s.as_str(), *st)).collect();
        let row = row_of(&row_parts, width, Some(Style::FindBox));
        let left = pane - width;
        Some(Layout {
            left,
            width,
            row,
            cursor: left + (1 + shown_from(start)).min(field),
            parts: parts
                .into_iter()
                .filter(|&(c, n, _)| c + n <= width)
                .map(|(c, n, t)| (left + c, n, t))
                .collect(),
            field_start: start,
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
        hay.find_all(re, text.bol(from).max(low), until)
            .filter(|&(s, e)| s < e && e > from)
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
        let previous = self
            .key_text(text_mode, "find_previous")
            .or_else(|| key("find_previous"));
        let parts = [
            (key("exit_prompt_mode"), "next"),
            (previous, "previous"),
            (key("pr_abort"), "close"),
            (key("find_match_case"), "case"),
            (key("find_whole_word"), "word"),
            (key("find_regex"), "regex"),
            (key("find_in_selection"), "in selection"),
        ];
        parts
            .into_iter()
            .filter_map(|(k, does)| Some(format!("{} {does}", k?)))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// A click on the box: in what's typed, the cursor goes there; a toggle
    /// turns on or off; a button does what its key does. Whether it was on
    /// the box.
    pub(crate) fn find_click(&mut self, w: WindowId, col: usize) -> bool {
        let Some(l) = self.find_layout(w) else {
            return false;
        };
        if col < l.left {
            return false;
        }
        let Some(&(at, _, part)) = l.parts.iter().find(|&&(c, n, _)| col >= c && col < c + n)
        else {
            return true;
        };
        let done = match part {
            Part::Field => {
                if let Some(p) = &mut self.prompt {
                    let widths = field_widths(p);
                    let (mut i, mut across) = (l.field_start, 0);
                    while i < widths.len() && across + widths[i] <= col - at {
                        across += widths[i];
                        i += 1;
                    }
                    p.cursor = i;
                    p.fresh = false;
                }
                Ok(())
            }
            Part::Toggle(t) => self.find_toggle(t),
            Part::Previous => self.find_step(false),
            Part::Next => self.find_step(true),
        };
        if let Err(e) = done {
            self.fail(e);
        }
        true
    }

    /// In the box, a key that finds in the text (`find`, `find_previous`,
    /// `search_again`: `^F`, `^\`, F3) steps through the matches instead
    /// of doing what it would at a question.
    pub(crate) fn find_keys(&self, keys: &[crate::keys::Key]) -> Option<crate::bindings::Action> {
        self.find_window()?;
        let mode = self.prompt.as_ref()?.return_mode;
        match self.bindings.lookup(mode, keys) {
            crate::bindings::Lookup::Found(a @ crate::bindings::Action::Command(c))
                if ["find", "find_previous", "search_again"].contains(&c.as_str()) =>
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

    /// Whether the box takes a row of its own above the text in window `w`,
    /// as the top row's text reaches under it, from column `reach`.
    pub(crate) fn find_pushes(&self, w: WindowId, reach: usize) -> bool {
        self.find_window() == Some(w)
            && self.windows[w].width.min(BOX_WIDTH) + reach > self.windows[w].width
    }
}

// ---- Commands --------------------------------------------------------------

/// Return in the box, forward or, with Shift, back.
pub(crate) fn find_step(e: &mut Editor, forward: bool) -> CommandResult {
    e.find_step(forward)
}

/// `^F` in `new`: opens the box; in it, the next match.
pub fn find(e: &mut Editor) -> CommandResult {
    e.find_step(true)
}

/// `^\`: in the box, the match before; outside it, opens it, looking back.
pub fn find_previous(e: &mut Editor) -> CommandResult {
    e.find_step(false)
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
