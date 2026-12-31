//! Language modes and templates: the original's "mapping types" and
//! "mapping sequences" (`MAPPINGS.RAT`; plan section 3.11).
//!
//! Everything about a language comes from its mapping file; nothing here
//! knows any language. A file has settings (`%language`, `%extensions`,
//! `%definition`, ...) and templates: a key, then the text that insert-mode
//! `\` and that key inserts, written as typed in insert mode (`^I` tabs to
//! the tab stop, `^M` is Return, `^E` and `^W` indent, `^P`...`^P` is a
//! prompt) with `^[` marking a stop: what follows it is held back until the
//! next Esc.

use crate::bindings::parse_notation;
use crate::column::column_of;
use crate::commands::{CommandError, CommandResult};
use crate::editor::Editor;
use crate::keys::Key;
use crate::prompt::Purpose;
use regex::{Regex, RegexBuilder};
use std::collections::{HashMap, VecDeque};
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

/// One piece of a template.
#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    /// A character; upper-cased in an upper-case buffer unless written
    /// after `\`.
    Char(char, bool),
    /// `^I`: to the tab stop, or a space if already past it.
    Tab,
    /// `^M`
    Return,
    /// `^E` (true) and `^W`: the tab stop a step in or out, and the line
    /// indented to it, as in insert mode.
    Indent(bool),
    /// `^P`text`^P`: shown on the message line.
    Prompt(String),
    /// `^[`xy: a stop. x indents the line a step in (`+`) or out (`-`), y
    /// then moves only the tab stop; `0` leaves it.
    Stop(char, char),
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
    /// The first tab stop, counting columns from 0.
    pub tab_stop: usize,
    /// Where `\{` goes, counting from 0.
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
    pub templates: HashMap<char, Rc<[Item]>>,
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
            tab_stop: 0,
            comment_column: 40,
            comment: None,
            comment_with: None,
            attached: None,
            definition: None,
            not_definition: None,
            templates: HashMap::new(),
            preview: false,
            highlighter: None,
            first_line: None,
            wrap: false,
            wrap_indent: None,
            indent_after: None,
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
    for (i, line) in source.lines().enumerate() {
        let mut warn = |m: String| warnings.push(format!("{file}:{}: {m}", i + 1));
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.trim().is_empty() || line.starts_with('#') {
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
                "tab_stop" => {
                    if let Some(n) = number(&mut warn) {
                        lang.tab_stop = n - 1;
                    }
                }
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
        match parse_template(text) {
            Ok(items) => {
                lang.templates.insert(key, items.into());
            }
            Err(e) => warn(e),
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

/// A template's text: characters, `\` then a character (or one to three
/// octal digits) for that character as it is, and `^` codes.
pub fn parse_template(text: &str) -> Result<Vec<Item>, String> {
    let mut items = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                let Some(d) = chars.next() else {
                    return Err("\\ at the end of a template".into());
                };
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
                let c = code.and_then(char::from_u32).unwrap_or(d);
                items.push(Item::Char(c, false));
            }
            '^' => match chars.next().map(|c| c.to_ascii_uppercase()) {
                Some('I') => items.push(Item::Tab),
                Some('M') => items.push(Item::Return),
                Some('E') => items.push(Item::Indent(true)),
                Some('W') => items.push(Item::Indent(false)),
                Some('P') => {
                    let mut prompt = String::new();
                    loop {
                        match chars.next() {
                            Some('^')
                                if chars.peek().is_some_and(|c| c.eq_ignore_ascii_case(&'P')) =>
                            {
                                chars.next();
                                break;
                            }
                            Some(c) => prompt.push(c),
                            None => return Err("^P without a closing ^P".into()),
                        }
                    }
                    items.push(Item::Prompt(prompt));
                }
                Some('[') => {
                    let mut code = || match chars.next() {
                        Some(c @ ('+' | '-' | '0')) => Ok(c),
                        _ => Err("^[ is followed by two of + - 0".to_string()),
                    };
                    let x = code()?;
                    let y = code()?;
                    items.push(Item::Stop(x, y));
                }
                Some(c) => return Err(format!("^{c} isn't a template code (^I ^M ^E ^W ^P ^[)")),
                None => return Err("^ at the end of a template (\\^ for a ^)".into()),
            },
            c => items.push(Item::Char(c, true)),
        }
    }
    Ok(items)
}

/// A template being inserted: what's left of it, and the tab stop to
/// restore when the next part comes out.
#[derive(Debug)]
pub(crate) struct Held {
    items: VecDeque<Item>,
    tab_stop: Option<usize>,
}

/// Where the last template began, for `\` Rubout.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CancelMark {
    buffer: crate::buffer::BufferId,
    at: usize,
    tab_stop: usize,
    held: usize,
}

/// Commands that keep a template cancellable: typing on, Rubout, Tab, the
/// indent keys, and Esc while it inserts held-back parts.
pub(crate) const KEEPS_CANCEL: &[&str] = &[
    "in_self_insert",
    "type_closing_bracket",
    "delete_previous_character",
    "tab_to_indent",
    "tab_to_expected_indent",
    "in_increase_indent",
    "in_decrease_indent",
    "get_mapping",
    "end_selection_or_exit_insert_mode",
];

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

    /// Sets a buffer's language, and its tab stop to the language's first
    /// (`MAPPINGS.RAT:182-187`).
    pub(crate) fn set_language(&mut self, b: crate::buffer::BufferId, lang: usize) {
        let buffer = &mut self.buffers[b];
        buffer.language = lang;
        buffer.indent = self.languages[lang].tab_stop;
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

    /// Insert-mode `\` and a key (`MAPPINGS.RAT:9-53`).
    pub(crate) fn get_mapping(&mut self, c: char) -> CommandResult {
        if c == '\x7f' {
            return self.cancel_mapping();
        }
        let key = c.to_lowercase().next().unwrap_or(c);
        let Some(items) = self.language().templates.get(&key).cloned() else {
            self.insert_text(&c.to_string());
            return Ok(());
        };
        let b = self.buffer_id();
        self.cancel_mark = Some(CancelMark {
            buffer: b,
            at: self.dot(),
            tab_stop: self.indent(),
            held: self.held.len(),
        });
        if key == '{' {
            // The comment column (MAPPINGS.RAT:32-43).
            let col = column_of(self.text(), self.dot());
            let to = self.language().comment_column;
            let s = if col >= to {
                " ".to_string()
            } else {
                self.fill_to(col, to)
            };
            self.insert_text(&s);
        }
        self.held.push(Held {
            items: items.iter().cloned().collect(),
            tab_stop: None,
        });
        self.next_part();
        Ok(())
    }

    /// Whether templates have parts held back, for Esc.
    pub(crate) fn has_held_parts(&self) -> bool {
        !self.held.is_empty()
    }

    /// Inserts the next held-back part (`mp_pop`).
    pub(crate) fn next_part(&mut self) {
        let Some(mut part) = self.held.pop() else {
            return;
        };
        if let Some(t) = part.tab_stop {
            self.set_indent(t);
        }
        while let Some(item) = part.items.pop_front() {
            match item {
                Item::Char(c, convert) => {
                    let s = if convert && self.upper_case() {
                        c.to_uppercase().collect()
                    } else {
                        c.to_string()
                    };
                    self.insert_text(&s);
                }
                Item::Tab => {
                    let col = column_of(self.text(), self.dot());
                    let indent = self.indent();
                    let s = if col <= indent {
                        self.fill_to(col, indent)
                    } else {
                        " ".to_string()
                    };
                    self.insert_text(&s);
                }
                Item::Return => self.insert_text("\n"),
                Item::Indent(more) => crate::commands::change_indent(self, more),
                Item::Prompt(p) => self.message = p,
                Item::Stop(x, y) => {
                    if x != '0' {
                        crate::commands::change_indent(self, x == '+');
                    }
                    let step = self.indent_step();
                    match y {
                        '+' => self.set_indent(self.indent() + step),
                        '-' => self.set_indent(self.indent().saturating_sub(step)),
                        _ => {}
                    }
                    if !part.items.is_empty() {
                        part.tab_stop = Some(self.indent());
                        self.held.push(part);
                    }
                    return;
                }
            }
        }
    }

    /// `\` Rubout: takes out the last template and what was typed since,
    /// and its held-back parts (`mp_cancel`).
    fn cancel_mapping(&mut self) -> CommandResult {
        let Some(mark) = self.cancel_mark.take() else {
            return Err(CommandError::msg("Can't cancel mapping!"));
        };
        if mark.buffer != self.buffer_id() {
            return Err(CommandError::msg("Can't cancel mapping!"));
        }
        self.held.truncate(mark.held);
        let dot = self.dot();
        if dot > mark.at {
            self.delete(mark.at, dot);
            self.set_dot(mark.at);
        }
        self.set_indent(mark.tab_stop);
        Ok(())
    }

    /// Ends the chance to cancel: Return, a cursor move, leaving insert
    /// mode, or any other command.
    pub(crate) fn forget_cancel(&mut self) {
        self.cancel_mark = None;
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
            parse_template("^Iif\\40(^[0+").unwrap(),
            [
                Item::Tab,
                Item::Char('i', true),
                Item::Char('f', true),
                Item::Char(' ', false),
                Item::Char('(', true),
                Item::Stop('0', '+'),
            ]
        );
        assert_eq!(
            parse_template("a^Pwhat?^P\\^^M^E^W").unwrap(),
            [
                Item::Char('a', true),
                Item::Prompt("what?".into()),
                Item::Char('^', false),
                Item::Return,
                Item::Indent(true),
                Item::Indent(false),
            ]
        );
        assert!(parse_template("^[0").is_err());
        assert!(parse_template("^X").is_err());
        assert!(parse_template("x^").is_err());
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
             %tab_stop 9\n%comment //\n%definition ^fn\\b\n%definition ^struct\\b\n\
             i ^Iif ^[00\n\\# #include\n\\40 \\040=\\040\n%bogus\n%indent_step x\nxy z\n\
             %comment_with\n",
        );
        assert_eq!(lang.name, "Test");
        assert_eq!(lang.extensions, ["tst", "t2"]);
        assert_eq!(
            (lang.indent_step, lang.tabs, lang.tab_stop),
            (Some(4), false, 8)
        );
        assert!(lang.is_comment("   // x") && !lang.is_comment("x // y"));
        assert!(lang.definition.as_ref().unwrap().is_match("a\nstruct S"));
        assert_eq!(lang.templates.len(), 3);
        assert_eq!(lang.templates[&'#'][0], Item::Char('#', true));
        assert_eq!(lang.templates[&' '].len(), 3);
        assert_eq!(
            warnings,
            [
                "t.map:13: unknown setting %bogus",
                "t.map:14: %indent_step needs a number, not \"x\"",
                "t.map:15: a template's key is one character, not \"xy\"",
                "t.map:16: %comment_with needs an opening, and a closing if any",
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
