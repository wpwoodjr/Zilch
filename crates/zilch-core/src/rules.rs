//! The rules engine (new; plan section 3.8): highlighting from settings in
//! a language's mapping file, a line at a time.
//!
//! - Words: `%keywords`, `%types`, `%constants` and `%functions` list
//!   words of each kind.
//! - Spans: `%block_comment OPEN CLOSE` and `%string OPEN CLOSE`, which may
//!   run on over several lines, and `%line_comment OPEN`.
//! - Patterns: `%match KINDS REGEX` for anything else (numbers, function
//!   names, attributes). With groups in the pattern, each group takes the
//!   kind in the same place in the list.
//!
//! Spans and patterns are found left to right: whichever starts first wins,
//! and of those starting at the same place, spans (the longest opening
//! first), then line comments, then patterns in the order written. A listed
//! word keeps its kind even inside a pattern's match, so `if (` isn't a
//! function call. The rest is looked up word by word.
//!
//! Only a span that runs on carries from one line to the next, so the
//! highlighter keeps the state at the start of each line: after an edit it
//! starts again from the edited line, and only the lines on the screen are
//! highlighted.

use crate::highlight::{Engine, Highlighter, Kinds, in_range};
use crate::screen::Kind;
use crate::text::Text;
use crate::undo::Edit;
use regex::{CaptureLocations, Regex};
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

/// The settings of a language's rules, as its mapping file gives them.
#[derive(Debug, Default)]
pub struct RulesBuilder {
    words: HashMap<String, Kind>,
    spans: Vec<Span>,
    line_comments: Vec<String>,
    patterns: Vec<(Vec<Kind>, String)>,
}

/// Something that starts with one string and ends with another.
#[derive(Clone, Debug)]
struct Span {
    open: String,
    close: String,
    kind: Kind,
    /// `\` takes the next character as it is.
    escape: bool,
    /// It can run on over several lines; else it ends with its line.
    multiline: bool,
    /// Another opening inside needs its own close.
    nested: bool,
}

/// A kind by the name a mapping file uses.
pub fn kind_named(name: &str) -> Option<Kind> {
    Some(match name {
        "keyword" => Kind::Keyword,
        "type" => Kind::Type,
        "function" => Kind::Function,
        "comment" => Kind::Comment,
        "string" => Kind::String,
        "number" => Kind::Number,
        "constant" => Kind::Constant,
        "operator" => Kind::Operator,
        "punctuation" => Kind::Punctuation,
        _ => return None,
    })
}

impl RulesBuilder {
    /// Whether it has any rules.
    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
            && self.spans.is_empty()
            && self.line_comments.is_empty()
            && self.patterns.is_empty()
    }

    /// One of its settings (`keywords`, `block_comment`, ...): `Ok(false)`
    /// if `name` isn't one.
    pub fn setting(&mut self, name: &str, value: &str) -> Result<bool, String> {
        let words = || value.split_whitespace();
        match name {
            "keywords" | "types" | "constants" | "functions" => {
                let kind = match name {
                    "keywords" => Kind::Keyword,
                    "types" => Kind::Type,
                    "functions" => Kind::Function,
                    _ => Kind::Constant,
                };
                for w in words() {
                    self.words.insert(w.to_string(), kind);
                }
            }
            "line_comment" => self.line_comments.extend(words().map(String::from)),
            "block_comment" | "string" => {
                let mut parts = words();
                let (Some(open), Some(close)) = (parts.next(), parts.next()) else {
                    return Err(format!("%{name} needs an opening and a closing"));
                };
                let comment = name == "block_comment";
                let mut span = Span {
                    open: open.to_string(),
                    close: close.to_string(),
                    kind: if comment { Kind::Comment } else { Kind::String },
                    escape: !comment,
                    multiline: comment,
                    nested: false,
                };
                for flag in parts {
                    match flag {
                        "multiline" => span.multiline = true,
                        "raw" => span.escape = false,
                        "nested" => span.nested = true,
                        _ => {
                            return Err(format!(
                                "%{name}: \"{flag}\" isn't multiline, raw or nested"
                            ));
                        }
                    }
                }
                self.spans.push(span);
            }
            "match" => {
                let (kinds, pattern) = value
                    .split_once([' ', '\t'])
                    .ok_or("%match needs kinds and a pattern")?;
                let kinds = kinds
                    .split(',')
                    .map(|k| kind_named(k).ok_or(format!("%match: no kind is called \"{k}\"")))
                    .collect::<Result<Vec<Kind>, String>>()?;
                let pattern = pattern.trim_start_matches([' ', '\t']);
                Regex::new(pattern).map_err(|e| format!("%match: {e}"))?;
                self.patterns.push((kinds, pattern.to_string()));
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// The engine.
    pub fn build(self) -> Result<RulesEngine, String> {
        let mut spans = self.spans;
        // The longest opening first, so `"""` before `"`.
        spans.sort_by_key(|s| std::cmp::Reverse(s.open.len()));
        let mut alternatives = Vec::new();
        let mut what = Vec::new();
        let mut group = 1;
        // A literal, with a word boundary before it if it starts with a
        // letter (`r"` isn't the end of `bar"`).
        let literal = |s: &str| {
            let word = s.starts_with(|c: char| c.is_alphanumeric() || c == '_');
            format!("{}{}", if word { r"\b" } else { "" }, regex::escape(s))
        };
        for (i, s) in spans.iter().enumerate() {
            alternatives.push(format!("({})", literal(&s.open)));
            what.push((group, Found::Span(i)));
            group += 1;
        }
        for c in &self.line_comments {
            alternatives.push(format!("({}.*)", literal(c)));
            what.push((group, Found::Pattern(vec![Kind::Comment], 0)));
            group += 1;
        }
        for (kinds, p) in self.patterns {
            let groups = Regex::new(&p).map_err(|e| e.to_string())?.captures_len() - 1;
            alternatives.push(format!("({p})"));
            what.push((group, Found::Pattern(kinds, groups)));
            group += 1 + groups;
        }
        let tokens = if alternatives.is_empty() {
            None
        } else {
            Some(Regex::new(&alternatives.join("|")).map_err(|e| e.to_string())?)
        };
        Ok(RulesEngine(Rc::new(Rules {
            words: self.words,
            spans,
            tokens,
            what,
        })))
    }
}

/// What an alternative of the combined pattern finds.
#[derive(Debug)]
enum Found {
    /// The opening of a span.
    Span(usize),
    /// A pattern's match: its kinds, and how many groups it has.
    Pattern(Vec<Kind>, usize),
}

#[derive(Debug)]
struct Rules {
    words: HashMap<String, Kind>,
    spans: Vec<Span>,
    /// Every span's opening, line comment and pattern, each in a group.
    tokens: Option<Regex>,
    /// For each alternative: its group, and what it finds.
    what: Vec<(usize, Found)>,
}

/// The state at the start of a line: inside a span that ran on (which, and
/// how deeply nested), or not.
type State = Option<(usize, usize)>;

/// Kinds of the bytes of one line.
type LineKinds = Vec<(Range<usize>, Kind)>;

impl Rules {
    /// The kinds in `line` (without its newline), starting in `state`, and
    /// the state at the start of the next line.
    fn line(&self, line: &str, state: State, out: &mut LineKinds) -> State {
        let mut pos = 0;
        if let Some((span, depth)) = state {
            match self.span_end(span, depth, line, 0) {
                Ok(end) => {
                    push(out, 0..end, self.spans[span].kind);
                    pos = end;
                }
                Err(depth) => {
                    push(out, 0..line.len(), self.spans[span].kind);
                    return self.spans[span].multiline.then_some((span, depth));
                }
            }
        }
        let Some(tokens) = &self.tokens else {
            self.words(line, 0..line.len(), out);
            return None;
        };
        let mut locs = tokens.capture_locations();
        while pos < line.len() {
            let Some((start, end)) = find(tokens, &mut locs, line, pos) else {
                break;
            };
            self.words(line, pos..start, out);
            let Some((group, found)) = self.what.iter().find(|(g, _)| locs.get(*g).is_some())
            else {
                break;
            };
            match found {
                Found::Span(i) => {
                    let span = &self.spans[*i];
                    match self.span_end(*i, 1, line, end) {
                        Ok(close) => {
                            push(out, start..close, span.kind);
                            pos = close;
                        }
                        Err(depth) => {
                            push(out, start..line.len(), span.kind);
                            return span.multiline.then_some((*i, depth));
                        }
                    }
                    continue;
                }
                Found::Pattern(kinds, groups) => {
                    if *groups == 0 {
                        self.painted(line, start..end, kinds[0], out);
                    } else {
                        // Outside its groups, words as usual.
                        let mut at = start;
                        for g in 1..=*groups {
                            let Some((a, b)) = locs.get(group + g) else {
                                continue;
                            };
                            if a < at {
                                continue;
                            }
                            self.words(line, at..a, out);
                            let kind = kinds.get(g - 1).or(kinds.last()).copied();
                            if let Some(kind) = kind {
                                self.painted(line, a..b, kind, out);
                            }
                            at = b;
                        }
                        self.words(line, at..end, out);
                    }
                }
            }
            // An empty match moves on a character.
            pos = if end > pos {
                end
            } else {
                let next = line[pos..].chars().next().map_or(1, char::len_utf8);
                self.words(line, pos..pos + next, out);
                pos + next
            };
        }
        self.words(line, pos..line.len(), out);
        None
    }

    /// Where span `i`, `depth` deep, ends in `line` (after its closing),
    /// looking from `from`; else how deep it still is at the end.
    fn span_end(
        &self,
        i: usize,
        mut depth: usize,
        line: &str,
        from: usize,
    ) -> Result<usize, usize> {
        let span = &self.spans[i];
        let mut at = from;
        while at < line.len() {
            let rest = &line[at..];
            if span.escape && rest.starts_with('\\') {
                at += 1 + rest[1..].chars().next().map_or(0, char::len_utf8);
                continue;
            }
            if rest.starts_with(span.close.as_str()) {
                depth -= 1;
                at += span.close.len();
                if depth == 0 {
                    return Ok(at);
                }
                continue;
            }
            if span.nested && rest.starts_with(span.open.as_str()) {
                depth += 1;
                at += span.open.len();
                continue;
            }
            at += rest.chars().next().map_or(1, char::len_utf8);
        }
        Err(depth)
    }

    /// Text of `kind`, except listed words, which keep their own.
    fn painted(&self, line: &str, range: Range<usize>, kind: Kind, out: &mut LineKinds) {
        match self.words.get(&line[range.clone()]) {
            Some(&k) => push(out, range, k),
            None => push(out, range, kind),
        }
    }

    /// The listed words in `range` of `line`.
    fn words(&self, line: &str, range: Range<usize>, out: &mut LineKinds) {
        if self.words.is_empty() {
            return;
        }
        let text = &line[range.clone()];
        let mut start = None;
        let word = |c: char| c.is_alphanumeric() || c == '_';
        for (i, c) in text.char_indices().chain([(text.len(), ' ')]) {
            match (start, word(c)) {
                (None, true) => start = Some(i),
                (Some(s), false) => {
                    if let Some(&k) = self.words.get(&text[s..i]) {
                        push(out, range.start + s..range.start + i, k);
                    }
                    start = None;
                }
                _ => {}
            }
        }
    }
}

/// The next of the combined pattern's matches in `line` from `pos`.
fn find(
    tokens: &Regex,
    locs: &mut CaptureLocations,
    line: &str,
    pos: usize,
) -> Option<(usize, usize)> {
    tokens
        .captures_read_at(locs, line, pos)
        .map(|m| (m.start(), m.end()))
}

fn push(out: &mut LineKinds, range: Range<usize>, kind: Kind) {
    if !range.is_empty() {
        out.push((range, kind));
    }
}

/// A line's byte ranges as the character ranges of the text it starts at
/// character `base`.
fn to_chars(line: &str, base: usize, kinds: LineKinds, out: &mut Kinds) {
    let ascii = line.is_ascii();
    let char_at = |b: usize| {
        if ascii { b } else { line[..b].chars().count() }
    };
    for (r, k) in kinds {
        let range = base + char_at(r.start)..base + char_at(r.end);
        match out.last_mut() {
            Some((last, lk)) if last.end == range.start && *lk == k => last.end = range.end,
            _ => out.push((range, k)),
        }
    }
}

/// The rules engine for one language.
#[derive(Clone, Debug)]
pub struct RulesEngine(Rc<Rules>);

impl Engine for RulesEngine {
    fn highlight(&self, text: &str) -> Kinds {
        let mut out = Kinds::new();
        let mut state = None;
        let mut base = 0;
        for line in text.split('\n') {
            let mut kinds = LineKinds::new();
            state = self.0.line(line, state, &mut kinds);
            to_chars(line, base, kinds, &mut out);
            base += line.chars().count() + 1;
        }
        out
    }

    fn incremental(&self) -> Option<Box<dyn Highlighter>> {
        Some(Box::new(RulesHighlighter {
            rules: self.0.clone(),
            states: vec![None],
        }))
    }
}

/// The rules engine at work on a buffer: the state at the start of each
/// line, as far as it's been worked out.
#[derive(Debug)]
struct RulesHighlighter {
    rules: Rc<Rules>,
    states: Vec<State>,
}

impl Highlighter for RulesHighlighter {
    fn edited(&mut self, text: &Text, edit: &Edit) {
        let at = match edit {
            Edit::Insert { at, .. } | Edit::Delete { at, .. } => *at,
        };
        // Lines up to the edited one start as they did.
        self.states.truncate(text.line_of(at) + 1);
    }

    fn replaced(&mut self, _text: &Text) {
        self.states.truncate(1);
    }

    fn kinds(&mut self, text: &Text, range: Range<usize>) -> Kinds {
        let len = text.len();
        let (start, end) = (range.start.min(len), range.end.min(len));
        let first = text.line_of(start);
        let last = text.line_of(end.max(start));
        let line_text = |l: usize| {
            let mut s = text.slice_string(text.line_start(l)..text.line_start(l + 1));
            if s.ends_with('\n') {
                s.pop();
            }
            s
        };
        let mut scratch = LineKinds::new();
        // The state at the start of the first line wanted.
        while self.states.len() <= first {
            let l = self.states.len() - 1;
            scratch.clear();
            let next = self.rules.line(&line_text(l), self.states[l], &mut scratch);
            self.states.push(next);
        }
        let mut out = Kinds::new();
        for l in first..=last {
            let line = line_text(l);
            let mut kinds = LineKinds::new();
            let next = self.rules.line(&line, self.states[l], &mut kinds);
            if self.states.len() == l + 1 {
                self.states.push(next);
            }
            to_chars(&line, text.line_start(l), kinds, &mut out);
        }
        in_range(&out, range)
    }
}
