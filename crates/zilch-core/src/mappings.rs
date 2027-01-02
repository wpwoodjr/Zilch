//! Language modes and templates: the original's "mapping types" and
//! "mapping sequences" (`MAPPINGS.RAT`; plan section 3.11).
//!
//! Everything about a language comes from its mapping file; nothing here
//! knows any language. A file has settings (`%language`, `%extensions`,
//! `%definition`, ...) and templates: a key, then the text that insert-mode
//! `\` and that key inserts, written as it looks, over lines indented as
//! they'll be, with `{{}}` for a field to fill in (`{{name}}` with a
//! placeholder). New (the user's, 2027-01-01): the whole template goes in
//! at once, and Tab goes from field to field, as snippets do in other
//! editors; the original held back what followed each stop till the next
//! Esc (`MAPPINGS.RAT:80-149`).

use crate::bindings::parse_notation;
use crate::buffer::PosId;
use crate::column::column_of;
use crate::commands::{CommandError, CommandResult};
use crate::editor::Editor;
use crate::keys::Key;
use crate::prompt::Purpose;
use regex::{Regex, RegexBuilder};
use std::collections::HashMap;
use std::rc::Rc;

/// The built-in mapping files, plain text first.
pub const BUILT_IN: &[(&str, &str)] = &[
    ("text.map", include_str!("../../../maps/text.map")),
    ("rust.map", include_str!("../../../maps/rust.map")),
    ("go.map", include_str!("../../../maps/go.map")),
    ("c.map", include_str!("../../../maps/c.map")),
    ("cpp.map", include_str!("../../../maps/cpp.map")),
    (
        "javascript.map",
        include_str!("../../../maps/javascript.map"),
    ),
    (
        "typescript.map",
        include_str!("../../../maps/typescript.map"),
    ),
    ("python.map", include_str!("../../../maps/python.map")),
    ("swift.map", include_str!("../../../maps/swift.map")),
    ("bash.map", include_str!("../../../maps/bash.map")),
    ("markdown.map", include_str!("../../../maps/markdown.map")),
];

/// One piece of a template's line.
#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    /// A character; upper-cased in an upper-case buffer unless written
    /// after `\`.
    Char(char, bool),
    /// `{{}}`, or `{{text}}` with a placeholder: a field, which Tab goes to.
    Field(String),
}

/// A line of a template: how many steps in from its first line, and what's
/// on it.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub steps: usize,
    pub items: Vec<Item>,
}

impl Line {
    /// A field alone on its line: a body, where lines selected go.
    fn is_body(&self) -> bool {
        matches!(self.items[..], [Item::Field(_)])
    }
}

/// How a template's first line reads in the menu after `\`: its fields
/// as `…`, or their placeholders.
pub fn first_line(template: &[Line]) -> String {
    let Some(line) = template.first() else {
        return String::new();
    };
    let mut s: String = (line.items.iter())
        .map(|i| match i {
            Item::Char(c, _) => c.to_string(),
            Item::Field(p) if p.is_empty() => "…".into(),
            Item::Field(p) => p.clone(),
        })
        .collect();
    if template.len() > 1 {
        s.push_str(" …");
    }
    s
}

#[derive(Debug)]
pub struct Language {
    pub name: String,
    /// Lower case, without the dot.
    pub extensions: Vec<String>,
    /// The step for `^E ^W ^B ^V` and templates; else the editor's.
    pub indent_step: Option<usize>,
    /// Indent with tabs and spaces (the original), or spaces only.
    pub tabs: bool,
    /// Where a comment after text goes, counting from 0.
    pub comment_column: usize,
    /// Matched at a line's first non-blank character.
    pub comment: Option<Regex>,
    /// What `toggle_comment` puts before a line, and after it (or "").
    pub comment_with: Option<(String, String)>,
    pub attached: Option<Regex>,
    /// Matched across the text: the line where a match ends is a
    /// definition line, unless `not_definition` matches it.
    pub definition: Option<Regex>,
    pub not_definition: Option<Regex>,
    /// By lower-case key.
    pub templates: HashMap<char, Rc<[Line]>>,
    /// Their keys in the file's order, for the menu after `\`.
    pub template_keys: Vec<char>,
    /// `xp` shows it laid out as Markdown (`%preview markdown`).
    pub preview: bool,
    /// The engine that highlights it (`%highlighter NAME`).
    pub highlighter: Option<Rc<dyn crate::highlight::Engine>>,
    /// A file of no known extension is this language if its first line
    /// matches (`#!/bin/bash`).
    pub first_line: Option<Regex>,
    /// Long lines go on over more rows (`%wrap on`).
    pub wrap: bool,
    /// After its indentation, what a wrapped line's later rows start
    /// under too (a list marker).
    pub wrap_indent: Option<Regex>,
    /// New: a line whose text up to the cursor matches this has the next
    /// indented a step more by `newline_and_indent` (`%indent_after`).
    pub indent_after: Option<Regex>,
    /// New: a block ends where its indentation does, with nothing to close
    /// it (`%blocks_by_indentation`, Python's): where Tab would go after a
    /// block is only as deep as the line can be, so a template on a blank
    /// line starts at the cursor, not there.
    pub blocks_by_indentation: bool,
    /// The first `%block_comment`'s opening and closing, for a comment
    /// put around part of a line.
    pub block_comment: Option<(String, String)>,
    /// New: what `goto_opening_bracket` and `goto_closing_bracket` go by (`%brackets`), each pair
    /// opening then closing.
    pub brackets: Vec<(char, char)>,
}

impl Language {
    fn new(name: &str) -> Self {
        Language {
            name: name.to_string(),
            extensions: Vec::new(),
            indent_step: None,
            tabs: true,
            comment_column: 40,
            comment: None,
            comment_with: None,
            attached: None,
            definition: None,
            not_definition: None,
            templates: HashMap::new(),
            template_keys: Vec::new(),
            preview: false,
            highlighter: None,
            first_line: None,
            wrap: false,
            wrap_indent: None,
            indent_after: None,
            blocks_by_indentation: false,
            block_comment: None,
            brackets: vec![('(', ')'), ('[', ']'), ('{', '}')],
        }
    }

    fn is_comment(&self, line: &str) -> bool {
        starts_with(&self.comment, line)
    }

    fn is_attached(&self, line: &str) -> bool {
        starts_with(&self.attached, line)
    }
}

fn starts_with(re: &Option<Regex>, line: &str) -> bool {
    re.as_ref()
        .is_some_and(|re| re.is_match(line.trim_start_matches([' ', '\t'])))
}

fn blank(line: &str) -> bool {
    line.trim_matches([' ', '\t', '\r']).is_empty()
}

/// Reads a mapping file. Problems are returned as warnings, each naming the
/// file and line.
pub fn parse(file: &str, source: &str) -> (Language, Vec<String>) {
    let mut lang = Language::new("");
    let mut warnings = Vec::new();
    let (mut definitions, mut not_definitions) = (Vec::new(), Vec::new());
    let mut rules = crate::rules::RulesBuilder::default();
    let mut use_rules = false;
    // Templates, read once the settings are (their lines are indented by
    // the step): and whether lines under the last go on it, and blank
    // lines since, which are its if more of it follows.
    let mut raw: Vec<Raw> = Vec::new();
    let (mut open, mut blanks) = (false, 0);
    for (i, line) in source.lines().enumerate() {
        let mut warn = |m: String| warnings.push(format!("{file}:{}: {m}", i + 1));
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.starts_with([' ', '\t']) && !line.trim().is_empty() {
            match raw.last_mut().filter(|_| open) {
                Some(t) => {
                    let text = line.trim_start_matches([' ', '\t']);
                    let col = columns(&line[..line.len() - text.len()]);
                    let blank = (i, None);
                    t.rest.extend(std::iter::repeat_n(blank, blanks));
                    t.rest.push((i, Some((col, text.to_string()))));
                }
                None => warn("a line starting with a space, but no template above it".into()),
            }
            blanks = 0;
            continue;
        }
        if line.trim().is_empty() {
            blanks += 1;
            continue;
        }
        (open, blanks) = (false, 0);
        if line.starts_with('#') {
            continue;
        }
        if let Some(setting) = line.strip_prefix('%') {
            let (name, value) = setting.split_once([' ', '\t']).unwrap_or((setting, ""));
            let value = value.trim();
            let number = |warn: &mut dyn FnMut(String)| match value.parse::<usize>() {
                Ok(n) if n > 0 => Some(n),
                _ => {
                    warn(format!("%{name} needs a number, not \"{value}\""));
                    None
                }
            };
            if name == "block_comment"
                && lang.block_comment.is_none()
                && let [open, close, ..] = value.split_whitespace().collect::<Vec<_>>()[..]
            {
                lang.block_comment = Some((open.into(), close.into()));
            }
            match rules.setting(name, value) {
                Ok(true) => continue,
                Ok(false) => {}
                Err(e) => {
                    warn(e);
                    continue;
                }
            }
            match name {
                "language" => lang.name = value.to_string(),
                "extensions" => {
                    lang.extensions = value
                        .split_whitespace()
                        .map(|e| e.trim_start_matches('.').to_lowercase())
                        .collect();
                }
                "indent_step" => {
                    if let Some(n) = number(&mut warn) {
                        lang.indent_step = Some(n);
                    }
                }
                "indent_with" => match value {
                    "tabs" => lang.tabs = true,
                    "spaces" => lang.tabs = false,
                    _ => warn(format!("%indent_with is tabs or spaces, not \"{value}\"")),
                },
                "comment_column" => {
                    if let Some(n) = number(&mut warn) {
                        lang.comment_column = n - 1;
                    }
                }
                "comment_with" => {
                    let words: Vec<&str> = value.split_whitespace().collect();
                    match words[..] {
                        [open] => lang.comment_with = Some((open.into(), String::new())),
                        [open, close] => lang.comment_with = Some((open.into(), close.into())),
                        _ => warn("%comment_with needs an opening, and a closing if any".into()),
                    }
                }
                "blocks_by_indentation" => match value {
                    "" | "on" => lang.blocks_by_indentation = true,
                    "off" => lang.blocks_by_indentation = false,
                    _ => warn(format!(
                        "%blocks_by_indentation is on or off, not \"{value}\""
                    )),
                },
                "wrap" => match value {
                    "on" => lang.wrap = true,
                    "off" => lang.wrap = false,
                    _ => warn(format!("%wrap is on or off, not \"{value}\"")),
                },
                "wrap_indent" => match Regex::new(&format!("^(?:{value})")) {
                    Ok(re) => lang.wrap_indent = Some(re),
                    Err(e) => warn(format!("%wrap_indent: {e}")),
                },
                "indent_after" => match Regex::new(value) {
                    Ok(re) => lang.indent_after = Some(re),
                    Err(e) => warn(format!("%indent_after: {e}")),
                },
                "brackets" => {
                    let c: Vec<char> = value.chars().filter(|c| !c.is_whitespace()).collect();
                    let pairs: Vec<(char, char)> = c
                        .chunks(2)
                        .filter(|p| p.len() == 2)
                        .map(|p| (p[0], p[1]))
                        .collect();
                    if c.len() % 2 == 1 || pairs.iter().any(|(o, c)| o == c) {
                        warn(
                            "%brackets needs pairs of different characters, opening then closing"
                                .into(),
                        );
                    } else {
                        lang.brackets = pairs;
                    }
                }
                "first_line" => match Regex::new(value) {
                    Ok(re) => lang.first_line = Some(re),
                    Err(e) => warn(format!("%first_line: {e}")),
                },
                "comment" | "attached" => match Regex::new(&format!("^(?:{value})")) {
                    Ok(re) if name == "comment" => lang.comment = Some(re),
                    Ok(re) => lang.attached = Some(re),
                    Err(e) => warn(format!("%{name}: {e}")),
                },
                "highlighter" if value == "rules" => use_rules = true,
                "highlighter" => match crate::highlight::engine_named(value) {
                    Some(engine) => lang.highlighter = Some(engine),
                    None => warn(format!("no highlighter is called \"{value}\"")),
                },
                "preview" => match value {
                    "markdown" => lang.preview = true,
                    _ => warn(format!("%preview can only be markdown, not \"{value}\"")),
                },
                "definition" => definitions.push((i, value.to_string())),
                "not_definition" => not_definitions.push((i, value.to_string())),
                _ => warn(format!("unknown setting %{name}")),
            }
            continue;
        }
        let (key, text) = line.split_once([' ', '\t']).unwrap_or((line, ""));
        let key = match parse_notation(key).as_slice() {
            [Key::Char(c)] => c.to_lowercase().next().unwrap_or(*c),
            _ => {
                warn(format!("a template's key is one character, not \"{key}\""));
                continue;
            }
        };
        let text = text.trim_start_matches([' ', '\t']);
        let col = columns(&line[..line.len() - text.len()]);
        raw.push(Raw {
            key,
            first: (i, col, text.to_string()),
            rest: Vec::new(),
        });
        open = true;
    }
    let step = lang.indent_step.unwrap_or(2);
    for t in raw {
        match template(&t, step) {
            Ok(lines) => {
                if lang.templates.insert(t.key, lines.into()).is_none() {
                    lang.template_keys.push(t.key);
                }
            }
            Err((i, e)) => warnings.push(format!("{file}:{}: {e}", i + 1)),
        }
    }
    if use_rules {
        match rules.build() {
            Ok(engine) => lang.highlighter = Some(Rc::new(engine)),
            Err(e) => warnings.push(format!("{file}: {e}")),
        }
    } else if !rules.is_empty() {
        warnings.push(format!(
            "{file}: highlighting rules, but no %highlighter rules"
        ));
    }
    let mut join = |patterns: Vec<(usize, String)>| -> Option<Regex> {
        if patterns.is_empty() {
            return None;
        }
        // Each pattern on its own first, for its line number in a warning.
        for (i, p) in &patterns {
            if let Err(e) = Regex::new(p) {
                warnings.push(format!("{file}:{}: {e}", i + 1));
            }
        }
        let all: Vec<String> = patterns.iter().map(|(_, p)| format!("(?:{p})")).collect();
        RegexBuilder::new(&all.join("|"))
            .multi_line(true)
            .build()
            .ok()
    };
    lang.definition = join(definitions);
    lang.not_definition = join(not_definitions);
    if lang.name.is_empty() {
        warnings.push(format!("{file}: no %language"));
    }
    (lang, warnings)
}

/// A template as written: its key, its first line (its line number, the
/// column its text starts at, and the text), and the lines under it, or
/// none for a blank one.
struct Raw {
    key: char,
    first: (usize, usize, String),
    rest: Vec<(usize, Option<(usize, String)>)>,
}

/// How many columns `blanks` takes, with tabs every 8.
fn columns(blanks: &str) -> usize {
    blanks.chars().fold(
        0,
        |col, c| if c == '\t' { col / 8 * 8 + 8 } else { col + 1 },
    )
}

/// A template's lines, each as many steps in as its indentation is past
/// the first line's text; or a problem, and its line.
fn template(t: &Raw, step: usize) -> Result<Vec<Line>, (usize, String)> {
    let (i, first, ref text) = t.first;
    let mut lines = vec![Line {
        steps: 0,
        items: parse_template(text).map_err(|e| (i, e))?,
    }];
    for (i, line) in &t.rest {
        let Some((col, text)) = line else {
            lines.push(Line {
                steps: 0,
                items: Vec::new(),
            });
            continue;
        };
        let Some(past) = col.checked_sub(first) else {
            return Err((*i, "indented less than its template's first line".into()));
        };
        if past % step != 0 {
            return Err((
                *i,
                format!(
                    "indented {past} columns past its template's first line, not steps of {step}"
                ),
            ));
        }
        lines.push(Line {
            steps: past / step,
            items: parse_template(text).map_err(|e| (*i, e))?,
        });
    }
    Ok(lines)
}

/// A template's line: characters, `\` then a character (or one to three
/// octal digits) for that character as it is, and `{{}}` fields. Spaces at
/// its end are dropped, as editors drop them: `\40` for one.
pub fn parse_template(text: &str) -> Result<Vec<Item>, String> {
    let mut items = Vec::new();
    let mut chars = text.trim_end_matches([' ', '\t']).chars().peekable();
    let escaped = |d: char, chars: &mut std::iter::Peekable<std::str::Chars>| {
        // One to three octal digits, as in a bindings file (\40).
        let mut code = d.to_digit(8);
        if code.is_some() {
            for _ in 0..2 {
                let Some(n) = chars.peek().and_then(|c| c.to_digit(8)) else {
                    break;
                };
                code = code.map(|c| c * 8 + n);
                chars.next();
            }
        }
        code.and_then(char::from_u32).unwrap_or(d)
    };
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                let Some(d) = chars.next() else {
                    return Err("\\ at the end of a template".into());
                };
                items.push(Item::Char(escaped(d, &mut chars), false));
            }
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                let mut placeholder = String::new();
                loop {
                    match chars.next() {
                        Some('}') if chars.peek() == Some(&'}') => {
                            chars.next();
                            break;
                        }
                        Some('\\') => match chars.next() {
                            Some(d) => placeholder.push(escaped(d, &mut chars)),
                            None => return Err("\\ at the end of a template".into()),
                        },
                        Some(c) => placeholder.push(c),
                        None => return Err("{{ without a closing }}".into()),
                    }
                }
                items.push(Item::Field(placeholder));
            }
            c => items.push(Item::Char(c, true)),
        }
    }
    Ok(items)
}

/// A template being filled in: where it is, its fields, and the one the
/// cursor went to last.
#[derive(Debug)]
pub(crate) struct Snippet {
    buffer: crate::buffer::BufferId,
    start: PosId,
    end: PosId,
    fields: Vec<(PosId, PosId)>,
    /// Fields Delete or Backspace took out: Tab goes past them.
    gone: Vec<bool>,
    current: usize,
    /// The buffer's `edits` when the cursor came to the field: until it
    /// changes, the field is a block, which Delete and Backspace take out.
    arrived: u64,
}

/// Where the last template began and ends, for `\` Rubout, and what it
/// put lines around, to put back.
#[derive(Clone, Debug)]
pub(crate) struct CancelMark {
    buffer: crate::buffer::BufferId,
    at: usize,
    end: PosId,
    around: Option<String>,
}

/// Commands that keep a template cancellable: typing on, Rubout, Tab, the
/// indent keys, and Esc while it ends a template.
pub(crate) const KEEPS_CANCEL: &[&str] = &[
    "in_self_insert",
    "type_closing_bracket",
    "delete_previous_character",
    "tab_to_expected_indent",
    "exdent_line_in_place",
    "get_mapping",
    "end_selection_or_exit_insert_mode",
];

/// What's selected when a template is asked for, to go in it.
enum Around {
    /// Whole lines: their indentation's column and text, in the first field
    /// alone on its line.
    Lines(Vec<(usize, String)>),
    /// Part of a line, in the first field.
    Part(String),
}

impl Editor {
    /// Adds a mapping file, replacing a language of the same name.
    pub fn load_mapping(&mut self, file: &str, source: &str) {
        let (lang, warnings) = parse(file, source);
        self.mapping_warnings.extend(warnings);
        if lang.name.is_empty() {
            return;
        }
        match self
            .languages
            .iter()
            .position(|l| l.name.eq_ignore_ascii_case(&lang.name))
        {
            Some(i) => self.languages[i] = lang,
            None => self.languages.push(lang),
        }
    }

    /// Problems found in mapping files.
    pub fn mapping_warnings(&self) -> &[String] {
        &self.mapping_warnings
    }

    /// The language for a file, by its last extension; else plain text.
    pub(crate) fn language_for(&self, path: Option<&str>) -> usize {
        let ext = path
            .and_then(|p| p.rsplit(['/', '\\']).next())
            .and_then(|name| name.rsplit_once('.'))
            .map(|(_, e)| e.to_lowercase());
        ext.and_then(|e| {
            self.languages
                .iter()
                .position(|l| l.extensions.contains(&e))
        })
        .unwrap_or(0)
    }

    pub(crate) fn language(&self) -> &Language {
        &self.languages[self.buffers[self.buffer_id()].language]
    }

    /// Sets a buffer's language (`MAPPINGS.RAT:182-187`; its first tab stop
    /// went with the tab stop, 2026-12-31).
    pub(crate) fn set_language(&mut self, b: crate::buffer::BufferId, lang: usize) {
        let buffer = &mut self.buffers[b];
        buffer.language = lang;
        buffer.wrap = self.languages[lang].wrap;
        buffer.highlighter = self.languages[lang].highlighter.as_ref().map(|e| {
            let mut h = crate::highlight::highlighter(e);
            h.replaced(&buffer.text);
            std::cell::RefCell::new(h)
        });
        self.follow_wraps();
    }

    /// The language whose `%first_line` matches the start of `text`.
    pub(crate) fn language_by_first_line(&self, text: &crate::text::Text) -> Option<usize> {
        let first = text.slice_string(0..text.line_start(1).min(200));
        let first = first.trim_end_matches(['\n', '\r']);
        self.languages
            .iter()
            .position(|l| l.first_line.as_ref().is_some_and(|re| re.is_match(first)))
    }

    pub(crate) fn language_named(&self, name: &str) -> Option<usize> {
        self.languages
            .iter()
            .position(|l| l.name.eq_ignore_ascii_case(name))
    }

    /// Tabs and spaces from column `from` to `to`, or spaces only.
    pub(crate) fn fill_to(&self, from: usize, to: usize) -> String {
        if self.language().tabs {
            crate::column::fill(from, to)
        } else {
            " ".repeat(to.saturating_sub(from))
        }
    }

    /// Insert-mode `\` and a key (`MAPPINGS.RAT:9-53`): the template, all
    /// of it, from its line's indentation, the cursor in its first field.
    /// New: what's selected goes in it (the user's, 2027-01-01, as other
    /// editors' "surround with"): whole lines in its body, a field alone on
    /// its line, a step in; part of a line in its first field.
    pub(crate) fn get_mapping(&mut self, c: char) -> CommandResult {
        if c == '\x7f' {
            return self.cancel_mapping();
        }
        let key = c.to_lowercase().next().unwrap_or(c);
        let Some(template) = self.language().templates.get(&key).cloned() else {
            self.delete_selection();
            self.insert_text(&c.to_string());
            return Ok(());
        };
        if let Some(done) = self.around_specially(&template) {
            self.forget_cancel();
            return done;
        }
        let b = self.buffer_id();
        let step = self.indent_step();
        let upper = self.upper_case();
        let (around, level, prefix) = self.take_around(&template);
        let (around, taken) = match around {
            Some((a, taken)) => (Some(a), Some(taken)),
            None => (None, None),
        };
        // The field what's selected goes in: for lines, the first alone on
        // its line.
        let mut body = None;
        let mut k = 0;
        for line in template.iter() {
            for item in &line.items {
                if let Item::Field(_) = item {
                    if body.is_none() && line.is_body() {
                        body = Some(k);
                    }
                    k += 1;
                }
            }
        }
        let target = match &around {
            Some(Around::Lines(_)) => body.or(Some(0)),
            Some(Around::Part(_)) => Some(0),
            None => None,
        };
        let filling = |around: &Option<Around>, col: usize, e: &Editor| match around {
            Some(Around::Lines(lines)) => {
                let least = lines.iter().map(|(c, _)| *c).min().unwrap_or(0);
                let mut s = String::new();
                for (n, (c, text)) in lines.iter().enumerate() {
                    if n > 0 {
                        s.push('\n');
                        if !text.is_empty() {
                            s.push_str(&e.fill_to(0, col + c - least));
                        }
                    }
                    s.push_str(text);
                }
                s
            }
            Some(Around::Part(text)) => text.clone(),
            None => String::new(),
        };
        let mut s = prefix;
        let mut n = s.chars().count();
        let mut fields = Vec::new();
        for (i, line) in template.iter().enumerate() {
            let col = level + line.steps * step;
            if i > 0 {
                s.push('\n');
                n += 1;
                if !line.items.is_empty() {
                    let fill = self.fill_to(0, col);
                    n += fill.chars().count();
                    s.push_str(&fill);
                }
            }
            for item in &line.items {
                let text = match item {
                    Item::Char(c, true) if upper => c.to_uppercase().collect(),
                    Item::Char(c, _) => c.to_string(),
                    Item::Field(_) if target == Some(fields.len()) => filling(&around, col, self),
                    Item::Field(p) if upper => p.to_uppercase(),
                    Item::Field(p) => p.clone(),
                };
                let start = n;
                n += text.chars().count();
                s.push_str(&text);
                if let Item::Field(_) = item {
                    fields.push((start, n));
                }
            }
        }
        let end = n;
        // What's after the cursor goes on the line after a template of
        // lines, at its indentation, but after one whose last line is a
        // field (Python's), where the cursor goes on from the block.
        // A comment before a line's text goes on a line of its own.
        let last_open = template.last().is_some_and(Line::is_body);
        let lines = template.len() > 1 || self.is_comment(&template);
        if around.is_none() && lines && !last_open {
            let (t, dot) = (self.text(), self.dot());
            let after = t.slice_string(dot..t.eol(dot));
            if !after.trim_matches([' ', '\t']).is_empty() {
                let blanks = after.chars().take_while(|&c| c == ' ' || c == '\t').count();
                self.delete(dot, dot + blanks);
                s.push('\n');
                s.push_str(&self.fill_to(0, level));
            }
        }
        if target.is_some() && fields.is_empty() {
            s.push_str(&filling(&around, level, self));
        }
        // Lines it was put around keep their line break.
        if let Some(taken) = &taken
            && matches!(around, Some(Around::Lines(_)))
            && taken.ends_with('\n')
        {
            s.push('\n');
        }
        let at = self.dot();
        self.insert_text(&s);
        let buffer = &mut self.buffers[b];
        let end_id = buffer.new_position_after(at + end);
        self.forget_cancel();
        self.cancel_mark = Some(CancelMark {
            buffer: b,
            at,
            end: end_id,
            around: taken.map(|t| t.strip_suffix('\n').map_or(t.clone(), str::to_string)),
        });
        let buffer = &mut self.buffers[b];
        let fields: Vec<(PosId, PosId)> = (fields.iter())
            .map(|&(a, z)| {
                (
                    buffer.new_position(at + a),
                    buffer.new_position_after(at + z),
                )
            })
            .collect();
        // The cursor to the first field not filled, else past it all.
        let next = (0..fields.len()).find(|&i| Some(i) != target);
        let Some(next) = next else {
            for (a, z) in fields {
                buffer.remove_position(a);
                buffer.remove_position(z);
            }
            self.set_dot(at + end);
            return Ok(());
        };
        let start = buffer.new_position(at);
        let end = buffer.new_position_after(at + end);
        self.snippets.push(Snippet {
            buffer: b,
            start,
            end,
            gone: vec![false; fields.len()],
            fields,
            current: next,
            arrived: 0,
        });
        self.go_to_field(next);
        Ok(())
    }

    /// Takes out what's selected, for a template to go around, and where
    /// the template goes: its indentation and what goes before it, blanks
    /// to its indentation or a space after text.
    fn take_around(&mut self, template: &[Line]) -> (Option<(Around, String)>, usize, String) {
        let selected = self.selection(self.current).filter(|(a, z)| a < z);
        let t = self.text();
        if let Some((a, z)) = selected {
            let bol = t.bol(a);
            if self.selected_lines().is_some() {
                let end = if z == t.bol(z) { z } else { t.eol(z) };
                let taken = t.slice_string(bol..end);
                let mut lines: Vec<(usize, String)> = Vec::new();
                for line in taken.strip_suffix('\n').unwrap_or(&taken).split('\n') {
                    let text = line.trim_start_matches([' ', '\t']);
                    let col = columns(&line[..line.len() - text.len()]);
                    lines.push((col, text.trim_end_matches([' ', '\t']).to_string()));
                }
                let level = (lines.iter())
                    .filter(|(_, l)| !l.is_empty())
                    .map(|(c, _)| *c)
                    .min()
                    .unwrap_or(0);
                for (c, l) in &mut lines {
                    if l.is_empty() {
                        *c = level;
                    }
                }
                self.set_selection(bol, end);
                self.delete_selection();
                let prefix = self.fill_to(0, level);
                return (Some((Around::Lines(lines), taken)), level, prefix);
            }
            let part = t.slice_string(a..z);
            self.delete_selection();
            let (level, prefix) = self.template_start(template);
            return (Some((Around::Part(part.clone()), part)), level, prefix);
        }
        let (level, prefix) = self.template_start(template);
        (None, level, prefix)
    }

    /// A template's indentation and what goes before it at the cursor: in
    /// a line's blanks before its text, where the text starts; in a blank
    /// line, blanks to where Tab would go; after text a space,
    /// but after a space or an opening bracket, or before a space or what
    /// follows on (`:`, `;`, `,`, `.` and closing brackets); a comment
    /// after text at the line's end, at the comment column (the original's
    /// `\{`, `MAPPINGS.RAT:32-43`; any comment's since 2027-01-01, the
    /// user's, as `\/`, and at the line's end).
    fn template_start(&mut self, template: &[Line]) -> (usize, String) {
        // In a line's blanks before its text, where the text starts.
        let (t, dot) = (self.text(), self.dot());
        let text_start = crate::commands::first_nonblank(self);
        if dot <= text_start && text_start < t.eol(dot) {
            self.set_dot(text_start);
            return (column_of(self.text(), text_start), String::new());
        }
        let level = crate::indent::template_level(self);
        let before = t.slice_string(t.bol(dot)..dot);
        let blank = before.trim_matches([' ', '\t']).is_empty();
        if !blank && self.is_comment(template) {
            let eol = t.eol(dot);
            let col = column_of(t, eol);
            let to = self.language().comment_column;
            let s = if col >= to {
                " ".to_string()
            } else {
                self.fill_to(col, to)
            };
            self.set_dot(eol);
            return (level, s);
        }
        let col = column_of(t, dot);
        if blank {
            return (level, self.fill_to(col, level.max(col)));
        }
        let first = template.first().and_then(|l| match l.items.first() {
            Some(Item::Char(c, _)) => Some(*c),
            _ => None,
        });
        let last = before.chars().last();
        // One that starts with a space (`\40:=`) has its own.
        let joins = last.is_some_and(|c| c == ' ' || c == '\t' || "([{".contains(c))
            || first.is_some_and(|c| " :;,.)]}".contains(c));
        (level, if joins { String::new() } else { " ".into() })
    }

    /// Whether what's selected is taken as whole lines: from a line's
    /// blanks to a line's end or the next line's start, or over more than
    /// one line, whole or not (the user's, 2027-01-01: text over lines is
    /// a body, not a condition). How many, if so.
    fn selected_lines(&self) -> Option<usize> {
        let (a, z) = self.selection(self.current).filter(|(a, z)| a < z)?;
        let t = self.text();
        let bol = t.bol(a);
        let blank = |s: String| s.trim_matches([' ', '\t']).is_empty();
        let ends = z == t.bol(z) && z > bol;
        let last = if ends { z - 1 } else { z };
        let n = t.line_of(last) - t.line_of(a) + 1;
        let whole = blank(t.slice_string(bol..a)) && (ends || blank(t.slice_string(z..t.eol(z))));
        (whole || n > 1).then_some(n)
    }

    /// A template over a selection that doesn't go in a field (the user's,
    /// 2027-01-01): a comment over whole lines comments each, as
    /// `toggle_comment` does; over part of a line, it goes around it in
    /// place, as the language's `%block_comment` (or a `%comment_with`
    /// with a closing), else the line is commented. A one-line template
    /// (with no field alone on a line) over one whole line takes its
    /// text, and over several is refused. `None` when it goes in a
    /// field, as usual.
    fn around_specially(&mut self, template: &[Line]) -> Option<CommandResult> {
        let (a, z) = self.selection(self.current).filter(|(a, z)| a < z)?;
        let lines = self.selected_lines();
        if self.is_comment(template) {
            if lines.is_some() {
                return Some(crate::lines::toggle_comment(self));
            }
            let lang = self.language();
            let closed = (lang.comment_with.clone()).filter(|(_, close)| !close.is_empty());
            let Some((open, close)) = lang.block_comment.clone().or(closed) else {
                return Some(crate::lines::toggle_comment(self));
            };
            let text = self.text().slice_string(a..z);
            self.delete_selection();
            self.insert_text(&format!("{open} {text} {close}"));
            return Some(Ok(()));
        }
        if template.iter().any(Line::is_body) {
            return None;
        }
        match lines? {
            1 => {
                // Its text alone, as part of a line.
                let t = self.text();
                let start = (a..t.eol(a))
                    .find(|&i| !matches!(t.char_at(i), Some(' ' | '\t')))
                    .unwrap_or(a);
                let line = t.slice_string(start..t.eol(start));
                let end = start + line.trim_end_matches([' ', '\t']).chars().count();
                self.set_selection(start, end);
                None
            }
            _ => Some(Err(crate::commands::CommandError::msg(
                "That template has no place for lines.",
            ))),
        }
    }

    /// Whether a template is a comment: its first line starts as the
    /// language's comments do (`%comment`).
    fn is_comment(&self, template: &[Line]) -> bool {
        let Some(re) = &self.language().comment else {
            return false;
        };
        let text: String = (template.first().into_iter())
            .flat_map(|l| &l.items)
            .filter_map(|i| match i {
                Item::Char(c, _) => Some(*c),
                Item::Field(_) => None,
            })
            .collect();
        re.is_match(&text)
    }

    /// Goes to a template's field: selects what's in it, so typing
    /// replaces it; at a template's end, its last, it's done with.
    pub(crate) fn go_to_field(&mut self, i: usize) {
        let Some(s) = self.snippets.last_mut() else {
            return;
        };
        s.current = i;
        let b = &self.buffers[s.buffer];
        let (a, z) = (b.pos(s.fields[i].0), b.pos(s.fields[i].1));
        let last = !(i + 1..s.fields.len()).any(|j| !s.gone[j]);
        let done = last && z >= b.pos(s.end);
        if a < z {
            self.set_selection(a, z);
            self.keep_selection = true;
        } else {
            self.set_dot(a);
        }
        let edits = self.buffers[self.buffer_id()].edits;
        if let Some(s) = self.snippets.last_mut() {
            s.arrived = edits;
        }
        if done {
            self.end_snippet();
        }
    }

    /// Tab and Shift+Tab in a template: its next field or the one before.
    /// Past the last, to its end, and it's done; in one put in another's
    /// field, that's still the outer's, whose next the Tab after goes to (a
    /// `let` in a body leaves the body only at the next Tab). Whether there
    /// was one.
    pub(crate) fn next_field(&mut self, forward: bool) -> bool {
        self.prune_snippets();
        let Some(s) = self.snippets.last() else {
            return false;
        };
        let i = s.current;
        // Going on from a blank line at the end of a field with text before
        // it, the line after a block (Python's), the line goes.
        let b = &self.buffers[s.buffer];
        let (a, z) = (b.pos(s.fields[i].0), b.pos(s.fields[i].1));
        let (t, dot) = (self.text(), self.dot());
        let (bol, eol) = (t.bol(dot), t.eol(dot));
        let blank = t
            .slice_string(bol..eol)
            .trim_matches([' ', '\t'])
            .is_empty();
        if forward && blank && z == eol && a < bol && bol > 0 {
            self.delete(bol - 1, eol);
        }
        // The field left stops being selected: Tab keeps a selection, to
        // indent it, so an empty field, or the end, would keep it (the
        // user's, 2027-01-01: typing there replaced the field left).
        self.end_selection(self.current);
        let Some(s) = self.snippets.last() else {
            return false;
        };
        let next = match forward {
            true => (i + 1..s.fields.len()).find(|&j| !s.gone[j]),
            false => (0..i).rev().find(|&j| !s.gone[j]),
        };
        match forward {
            _ if let Some(j) = next => self.go_to_field(j),
            false if s.gone[i] => {}
            true => {
                let end = self.buffers[s.buffer].pos(s.end);
                self.end_snippet();
                self.set_dot(end);
            }
            // None before: this one again.
            false => self.go_to_field(i),
        }
        true
    }

    /// Ends the template being filled in, the innermost.
    fn end_snippet(&mut self) {
        let Some(s) = self.snippets.pop() else {
            return;
        };
        if let Some(b) = self.buffers.get_mut(s.buffer) {
            for (a, z) in s.fields {
                b.remove_position(a);
                b.remove_position(z);
            }
            b.remove_position(s.start);
            b.remove_position(s.end);
        }
    }

    /// Esc: ends the templates being filled in. Whether there were any.
    pub(crate) fn end_snippets(&mut self) -> bool {
        self.prune_snippets();
        let any = !self.snippets.is_empty();
        while !self.snippets.is_empty() {
            self.end_snippet();
        }
        any
    }

    /// After each command: the templates the cursor has left, or that are
    /// out of insert mode or another buffer's, are done with; while one
    /// is being filled in, the message line says how.
    pub(crate) fn check_snippets(&mut self) {
        self.prune_snippets();
        if let Some(s) = self.snippets.last()
            && self.message.is_empty()
            && self.prompt.is_none()
        {
            let more = (s.current + 1..s.fields.len())
                .filter(|&j| !s.gone[j])
                .count();
            self.message = match more {
                0 => "Tab or Esc: done.".into(),
                n => format!("Tab: next field ({n} more), Esc: done."),
            };
        }
    }

    /// The templates the cursor has left are done with.
    fn prune_snippets(&mut self) {
        while let Some(s) = self.snippets.last() {
            let b = &self.buffers[s.buffer];
            let dot = self.dot();
            let inside = s.buffer == self.buffer_id()
                && !matches!(
                    self.mode,
                    crate::bindings::Mode::Control | crate::bindings::Mode::ReadOnly
                )
                && (b.pos(s.start)..=b.pos(s.end)).contains(&dot);
            if inside {
                break;
            }
            self.end_snippet();
        }
    }

    /// The fields of the template being filled in, if it's in window `w`.
    pub(crate) fn fields_in(&self, w: crate::window::WindowId) -> Vec<(usize, usize)> {
        let Some(s) = self.snippets.last() else {
            return Vec::new();
        };
        if w != self.current || self.windows[w].buffer != s.buffer {
            return Vec::new();
        }
        let b = &self.buffers[s.buffer];
        (s.fields.iter().zip(&s.gone))
            .filter(|(_, gone)| !**gone)
            .map(|(&(a, z), _)| (b.pos(a), b.pos(z)))
            .collect()
    }

    /// The field the cursor has come to, while it's as it came to it (the
    /// user's, 2027-01-01): selected, or empty with the cursor in it. It's
    /// a block, drawn selected, which Delete and Backspace take out.
    fn block_field(&self) -> Option<(usize, usize)> {
        let s = self.snippets.last()?;
        let b = &self.buffers[s.buffer];
        if self.buffer_id() != s.buffer || s.gone[s.current] || b.edits != s.arrived {
            return None;
        }
        let (a, z) = s.fields[s.current];
        let (a, z) = (b.pos(a), b.pos(z));
        let selected = self.selection(self.current).filter(|(a, z)| a < z);
        let here = match a < z {
            true => selected == Some((a, z)),
            false => selected.is_none() && self.dot() == a,
        };
        here.then_some((a, z))
    }

    /// Where the field the cursor has come to is, if it's empty and still
    /// a block: drawn as a space selected, as one with text is.
    pub(crate) fn empty_field_in(&self, w: crate::window::WindowId) -> Option<usize> {
        if w != self.current {
            return None;
        }
        self.block_field().filter(|(a, z)| a == z).map(|(a, _)| a)
    }

    /// Delete and Backspace on a field that's a block: take it out, what's
    /// in it and the field, and nothing around it, so the cursor is where
    /// something else can be typed (`if | {`, the user's, 2027-01-01). Tab
    /// goes past it after. Whether there was one.
    pub(crate) fn delete_field(&mut self) -> bool {
        let Some((a, z)) = self.block_field() else {
            return false;
        };
        self.end_selection(self.current);
        if a < z {
            self.delete(a, z);
        }
        self.set_dot(a);
        if let Some(s) = self.snippets.last_mut() {
            s.gone[s.current] = true;
        }
        true
    }

    /// `\` Rubout: takes out the last template and what was typed since
    /// (`mp_cancel`), putting back what it went around.
    fn cancel_mapping(&mut self) -> CommandResult {
        let Some(mark) = self.cancel_mark.take() else {
            return Err(CommandError::msg("Can't cancel mapping!"));
        };
        let b = self.buffer_id();
        let end = self
            .buffers
            .get(mark.buffer)
            .map(|buffer| buffer.pos(mark.end));
        if let Some(buffer) = self.buffers.get_mut(mark.buffer) {
            buffer.remove_position(mark.end);
        }
        if mark.buffer != b {
            return Err(CommandError::msg("Can't cancel mapping!"));
        }
        while self
            .snippets
            .last()
            .is_some_and(|s| self.buffers[s.buffer].pos(s.start) >= mark.at)
        {
            self.end_snippet();
        }
        let end = end.unwrap_or(mark.at).max(self.dot());
        if end > mark.at {
            self.delete(mark.at, end);
        }
        self.set_dot(mark.at);
        if let Some(text) = mark.around.filter(|t| !t.is_empty()) {
            self.insert_text(&text);
            self.set_dot(mark.at);
        }
        Ok(())
    }

    /// Ends the chance to cancel: Return, a cursor move, leaving insert
    /// mode, or any other command.
    pub(crate) fn forget_cancel(&mut self) {
        if let Some(mark) = self.cancel_mark.take()
            && let Some(b) = self.buffers.get_mut(mark.buffer)
        {
            b.remove_position(mark.end);
        }
    }

    /// The lines where `f` and `v` stop: for each definition, the first
    /// non-blank line after the code before it, going back over comments,
    /// attached lines and blank lines (`MAPPINGS.RAT:331-527`).
    fn section_lines(&self) -> Vec<usize> {
        let lang = self.language();
        let Some(def) = &lang.definition else {
            return Vec::new();
        };
        let text = self.text().to_string();
        let lines: Vec<&str> = text.split('\n').collect();
        let mut starts = Vec::with_capacity(lines.len());
        let mut at = 0;
        for l in &lines {
            starts.push(at);
            at += l.len() + 1;
        }
        let mut targets = Vec::new();
        for m in def.find_iter(&text) {
            let end = if m.end() > m.start() {
                m.end() - 1
            } else {
                m.start()
            };
            let line = starts.partition_point(|&s| s <= end) - 1;
            if lang
                .not_definition
                .as_ref()
                .is_some_and(|re| re.is_match(lines[line]))
            {
                continue;
            }
            let mut l = line;
            while l > 0 {
                let above = lines[l - 1];
                if blank(above) || lang.is_comment(above) || lang.is_attached(above) {
                    l -= 1;
                } else {
                    break;
                }
            }
            while l < line && blank(lines[l]) {
                l += 1;
            }
            targets.push(l);
        }
        targets.sort_unstable();
        targets.dedup();
        targets
    }

    fn go_to_section(&mut self, line: Option<usize>, forward: bool) {
        let t = self.text();
        let pos = match line {
            Some(l) => t.line_start(l),
            None if forward => t.len(),
            None => 0,
        };
        self.set_dot(pos);
        // Selecting to it only scrolls as far as it must, to keep in sight
        // what's selected.
        if line.is_some() && !self.selecting {
            self.set_top(pos);
        }
    }
}

/// `v`: the next procedure, heading or paragraph.
pub fn next_section(e: &mut Editor) -> CommandResult {
    let here = e.text().line_of(e.dot());
    let next = e.section_lines().into_iter().find(|&l| l > here);
    e.go_to_section(next, true);
    Ok(())
}

/// `f`: the previous one.
pub fn previous_section(e: &mut Editor) -> CommandResult {
    let here = e.text().line_of(e.dot());
    let previous = e.section_lines().into_iter().rev().find(|&l| l < here);
    e.go_to_section(previous, false);
    Ok(())
}

/// `wm`: the buffer's language, in readonly mode too, as it leaves the text
/// alone; but not a preview's, help's or the buffer list's: they're text that
/// Zilch colours and wraps itself.
pub fn change_mappings(e: &mut Editor) -> CommandResult {
    let buffer = e.current_buffer_ref();
    if buffer.preview.is_some() {
        return Err(CommandError::msg(format!(
            "The language of {} can't be changed.",
            buffer.name
        )));
    }
    let languages = e.languages[1..].iter().chain(&e.languages[..1]);
    let names: Vec<String> = languages.map(|l| l.name.clone()).collect();
    // New: Return alone keeps the language it has, named last.
    let now = e.language().name.clone();
    // Where there are menus, one of them all.
    if e.bindings.settings(e.mode).menu {
        e.ask(&format!("Language [{now}]? "), Purpose::Language);
        let current = names.iter().position(|n| *n == now).unwrap_or(0);
        let prompt = e.prompt_mut()?;
        (prompt.choices, prompt.current) = (names, current);
        return Ok(());
    }
    let question = format!("Language ({}) [{now}]? ", names.join(", "));
    e.ask(&question, Purpose::Language);
    Ok(())
}

impl Editor {
    pub(crate) fn language_answer(&mut self, answer: &str) -> CommandResult {
        let answer = answer.trim();
        let b = self.buffer_id();
        let now = self.buffers[b].language;
        let lang = match self.language_named(answer) {
            _ if answer.is_empty() => now,
            Some(lang) => lang,
            None => return Err(CommandError::msg(format!("Unknown language: {answer}"))),
        };
        // Setting it again would undo `toggle_wrap`.
        if lang == now {
            self.message = format!("Language is still {}.", self.languages[lang].name);
            return Ok(());
        }
        self.set_language(b, lang);
        self.message = format!("Language is now {}.", self.languages[lang].name);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates() {
        assert_eq!(
            parse_template("if\\40{{}} {{cond}}\\{  ").unwrap(),
            [
                Item::Char('i', true),
                Item::Char('f', true),
                Item::Char(' ', false),
                Item::Field(String::new()),
                Item::Char(' ', true),
                Item::Field("cond".into()),
                Item::Char('{', false),
            ]
        );
        assert_eq!(
            parse_template("{{a\\}}}x").unwrap(),
            [Item::Field("a}".into()), Item::Char('x', true)]
        );
        assert!(parse_template("{{x").is_err());
        assert!(parse_template("x\\").is_err());
        assert_eq!(
            parse_template("\\0401").unwrap(),
            [Item::Char(' ', false), Item::Char('1', true)]
        );
    }

    #[test]
    fn mapping_files() {
        let (lang, warnings) = parse(
            "t.map",
            "# A test\n%language Test\n%extensions .tst T2\n%indent_step 4\n%indent_with spaces\n\
             %comment //\n%definition ^fn\\b\n%definition ^struct\\b\n\
             i   if {{}} {\n        {{}}\n\n    }\n\\# #include\n\\40 \\040=\\040\n%bogus\n\
             %indent_step x\nxy z\n%comment_with\n  stray\nw   a\n      b\n",
        );
        assert_eq!(lang.name, "Test");
        assert_eq!(lang.extensions, ["tst", "t2"]);
        assert_eq!((lang.indent_step, lang.tabs), (Some(4), false));
        assert!(lang.is_comment("   // x") && !lang.is_comment("x // y"));
        assert!(lang.definition.as_ref().unwrap().is_match("a\nstruct S"));
        assert_eq!(lang.templates.len(), 3);
        let i = &lang.templates[&'i'];
        let steps: Vec<usize> = i.iter().map(|l| l.steps).collect();
        assert_eq!(steps, [0, 1, 0, 0]);
        assert!(i[1].is_body() && i[2].items.is_empty());
        assert_eq!(first_line(i), "if … { …");
        assert_eq!(lang.templates[&'#'][0].items[0], Item::Char('#', true));
        assert_eq!(lang.templates[&' '][0].items.len(), 3);
        assert_eq!(
            warnings,
            [
                "t.map:15: unknown setting %bogus",
                "t.map:16: %indent_step needs a number, not \"x\"",
                "t.map:17: a template's key is one character, not \"xy\"",
                "t.map:18: %comment_with needs an opening, and a closing if any",
                "t.map:19: a line starting with a space, but no template above it",
                "t.map:21: indented 2 columns past its template's first line, not steps of 4",
            ]
        );
    }

    #[test]
    fn the_built_in_files_are_clean() {
        for (file, source) in BUILT_IN {
            let (lang, warnings) = parse(file, source);
            assert!(warnings.is_empty(), "{warnings:?}");
            assert!(!lang.name.is_empty());
        }
    }
}
