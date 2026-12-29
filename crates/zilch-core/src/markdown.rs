//! Markdown laid out for reading (new): what a preview window shows.
//!
//! The text is parsed with `pulldown-cmark` and laid out to a width, with
//! the markup taken away and its meaning kept as [`Kind`]s: headings, bold,
//! italic, code, links and quotes. Paragraphs are wrapped, lists get bullets
//! or numbers, block quotes a bar, code blocks an indent, and tables are
//! lined up. Every character of the result remembers where in the source
//! it came from, so a preview can follow the source and go back to it.

use crate::highlight::{Engine, Highlighter, Kinds, in_range, shift_kinds};
use crate::screen::Kind;
use crate::text::Text;
use crate::undo::Edit;
use pulldown_cmark::{
    Alignment, BlockQuoteKind, CodeBlockKind, Event, HeadingLevel, MetadataBlockKind, Options,
    Parser, Tag, TagEnd,
};
use std::ops::Range;
use unicode_width::UnicodeWidthChar;

/// Markdown laid out for reading.
#[derive(Debug, Default)]
pub struct Layout {
    pub text: String,
    /// Sorted ranges of characters in `text` that don't overlap.
    pub styles: Vec<(Range<usize>, Kind)>,
    /// For each character of `text`, the character in the source it came
    /// from.
    pub source: Vec<usize>,
    /// New: a diff's tints (`diff.rs`), as `styles` are; none here.
    pub tints: Vec<(Range<usize>, crate::screen::Tint)>,
    /// New: a diff's runs of changes (`diff.rs`); none here.
    pub hunks: Vec<crate::diff::Hunk>,
}

/// One character of the result.
#[derive(Clone, Copy, Debug)]
struct Cell {
    c: char,
    kind: Option<Kind>,
    src: usize,
}

type Line = Vec<Cell>;

/// What goes in front of each line inside a list item or a block quote.
#[derive(Debug)]
struct Prefix {
    /// For the item's first line only: its bullet or number.
    first: Option<String>,
    /// For its other lines.
    rest: String,
    kind: Option<Kind>,
}

/// A table being collected: rows of cells, then laid out at its end.
#[derive(Debug, Default)]
struct Table {
    aligns: Vec<Alignment>,
    rows: Vec<Vec<Line>>,
    head_rows: usize,
}

struct Writer<'a> {
    src: &'a str,
    /// Character offsets of the source's bytes.
    chars: &'a CharIndex,
    width: usize,
    lines: Vec<Line>,
    prefixes: Vec<Prefix>,
    /// Text waiting to be wrapped into lines at the end of its block.
    inline: Line,
    /// Kinds for inline text: the innermost wins.
    kinds: Vec<Kind>,
    /// Where the block being written starts in the source.
    block_src: usize,
    /// Which of them have blank lines between their items.
    loose: Vec<bool>,
    /// A blank line goes before the next block.
    blank: bool,
    /// Numbers for ordered lists, `None` for bullets; one per list.
    lists: Vec<Option<u64>>,
    code_block: bool,
    /// The language a fenced code block names, and its text so far, by
    /// character with its place in the source.
    code_language: String,
    code_text: Vec<(char, usize)>,
    /// The kinds of a code block's text in a language, if there's an
    /// engine for it.
    code_kinds: &'a dyn Fn(&str, &str) -> Option<Kinds>,
    table: Option<Table>,
}

/// The options both the layout and the engine parse with.
const OPTIONS: Options = Options::ENABLE_TABLES
    .union(Options::ENABLE_STRIKETHROUGH)
    .union(Options::ENABLE_TASKLISTS)
    // Notes: `> [!NOTE]`.
    .union(Options::ENABLE_GFM);

/// Lays out Markdown `src` to fit in `width` columns, code blocks plain.
pub fn layout(src: &str, width: usize) -> Layout {
    layout_with(src, width, &|_, _| None)
}

/// Lays out Markdown `src` to fit in `width` columns, highlighting code
/// blocks with `code_kinds(language, code)`.
pub fn layout_with(
    src: &str,
    width: usize,
    code_kinds: &dyn Fn(&str, &str) -> Option<Kinds>,
) -> Layout {
    layout_parsed(&parse(src), width, code_kinds)
}

/// Markdown parsed once, for both the source's highlighting and its
/// preview: the parser's events, each with its bytes in the source.
#[derive(Debug)]
pub struct Parsed {
    src: String,
    chars: CharIndex,
    events: Vec<(Event<'static>, Range<usize>)>,
}

/// Parses Markdown `src`.
pub fn parse(src: &str) -> Parsed {
    let mut events = Vec::new();
    let mut start = 0;
    if let Some((settings, end)) = settings_block(src) {
        let kind = MetadataBlockKind::YamlStyle;
        let text = src[settings.clone()].to_string();
        events.push((Event::Start(Tag::MetadataBlock(kind)), 0..end));
        events.push((Event::Text(text.into()), settings));
        events.push((Event::End(TagEnd::MetadataBlock(kind)), 0..end));
        start = end;
    }
    let rest = Parser::new_ext(&src[start..], OPTIONS).into_offset_iter();
    events.extend(rest.map(|(e, r)| (e.into_static(), r.start + start..r.end + start)));
    Parsed {
        src: src.to_string(),
        chars: CharIndex::new(src),
        events,
    }
}

/// A file's settings, between lines of `---` at its very top, and where they
/// end. (The parser's own option for them takes the text between any two
/// rules in the file for some.)
fn settings_block(src: &str) -> Option<(Range<usize>, usize)> {
    let start = "---\n".len();
    let body = src.strip_prefix("---\n")?;
    let mut at = start;
    for line in body.split_inclusive('\n') {
        match line.trim_end() {
            "---" | "..." if at > start => return Some((start..at, at + line.len())),
            "" if at == start => return None,
            _ => at += line.len(),
        }
    }
    None
}

/// Turns byte offsets in a text into character offsets. Only characters of
/// more than one byte are recorded, so ASCII text needs nothing.
#[derive(Debug, Default)]
struct CharIndex {
    /// For each character of more than one byte: where it starts, its
    /// length, and the bytes beyond one per character before it.
    wide: Vec<(usize, usize, usize)>,
    /// The number of characters.
    len: usize,
}

impl CharIndex {
    fn new(src: &str) -> Self {
        let mut index = CharIndex::default();
        let mut extra = 0;
        for (b, c) in src.char_indices() {
            index.len += 1;
            let n = c.len_utf8();
            if n > 1 {
                index.wide.push((b, n, extra));
                extra += n - 1;
            }
        }
        index
    }

    /// The number of characters that start before byte `b`.
    fn char_at(&self, b: usize) -> usize {
        let i = self.wide.partition_point(|&(start, _, _)| start < b);
        match i.checked_sub(1).map(|i| self.wide[i]) {
            None => b,
            // Inside that character: it and those before it.
            Some((start, n, extra)) if b < start + n => start - extra + 1,
            Some((_, n, extra)) => b - extra - (n - 1),
        }
    }
}

/// Lays out parsed Markdown, as [`layout_with`].
pub fn layout_parsed(
    parsed: &Parsed,
    width: usize,
    code_kinds: &dyn Fn(&str, &str) -> Option<Kinds>,
) -> Layout {
    let mut w = Writer {
        src: &parsed.src,
        chars: &parsed.chars,
        // Not the last column, which shows `$` on a full line.
        width: width.saturating_sub(1).max(10),
        lines: Vec::new(),
        prefixes: Vec::new(),
        inline: Vec::new(),
        kinds: Vec::new(),
        block_src: 0,
        loose: Vec::new(),
        blank: false,
        lists: Vec::new(),
        code_block: false,
        code_language: String::new(),
        code_text: Vec::new(),
        code_kinds,
        table: None,
    };
    for (event, range) in &parsed.events {
        w.event(event, range.clone());
    }
    w.flush();
    w.finish()
}

impl Writer<'_> {
    /// The character offset in the source of byte `b`.
    fn char_at(&self, b: usize) -> usize {
        self.chars.char_at(b)
    }

    fn kind(&self) -> Option<Kind> {
        self.kinds.last().copied()
    }

    fn event(&mut self, event: &Event, range: Range<usize>) {
        match event {
            Event::Start(tag) => self.start(tag, range),
            Event::End(tag) => self.end(*tag),
            Event::Text(t) => {
                if self.code_block {
                    self.code_text(t, range);
                } else {
                    let kind = self.kind();
                    self.push_source_text(t, range, kind);
                }
            }
            Event::Code(t) => self.push_source_text(t, range, Some(Kind::Code)),
            Event::InlineMath(t) | Event::DisplayMath(t) => {
                self.push_source_text(t, range, Some(Kind::Code))
            }
            // A line at a time: kept until the block's end.
            Event::Html(t) => self.code_text(t, range),
            Event::InlineHtml(t) => {
                if is_break(t) {
                    self.push_str("\n", None, range.start);
                } else if !t.starts_with("<!--") {
                    self.push_source_text(t, range, Some(Kind::Comment));
                }
            }
            Event::FootnoteReference(t) => {
                let s = format!("[^{t}]");
                self.push_str(&s, Some(Kind::Link), range.start);
            }
            Event::SoftBreak => self.push_str(" ", None, range.start),
            Event::HardBreak => self.push_str("\n", None, range.start),
            Event::Rule => {
                self.flush();
                self.start_block(range.start);
                let n = self.width.saturating_sub(self.prefix_width());
                let at = self.char_at(range.start);
                self.emit(vec![
                    Cell {
                        c: '─',
                        kind: Some(Kind::Punctuation),
                        src: at
                    };
                    n
                ]);
                self.blank = true;
            }
            Event::TaskListMarker(done) => {
                let mark = if *done { "☒ " } else { "☐ " };
                self.push_str(mark, Some(Kind::Punctuation), range.start);
            }
        }
    }

    fn start(&mut self, tag: &Tag, range: Range<usize>) {
        match tag {
            Tag::Paragraph => {
                self.flush();
                self.start_block(range.start);
                // Items have them only in a list with blank lines.
                let in_item = |p: &Prefix| p.rest.trim().is_empty();
                if self.prefixes.last().is_some_and(in_item)
                    && let Some(loose) = self.loose.last_mut()
                {
                    *loose = true;
                }
            }
            Tag::Heading { .. } => {
                self.flush();
                self.start_block(range.start);
                self.kinds.push(Kind::Heading);
            }
            Tag::BlockQuote(note) => {
                self.flush();
                self.start_block(range.start);
                self.blank = false;
                self.prefixes.push(Prefix {
                    first: None,
                    rest: "│ ".into(),
                    kind: Some(Kind::Punctuation),
                });
                self.kinds.push(Kind::Quote);
                if let Some(note) = note {
                    let title = match note {
                        BlockQuoteKind::Note => "Note",
                        BlockQuoteKind::Tip => "Tip",
                        BlockQuoteKind::Important => "Important",
                        BlockQuoteKind::Warning => "Warning",
                        BlockQuoteKind::Caution => "Caution",
                    };
                    self.push_str(title, Some(Kind::Strong), range.start);
                    self.flush();
                }
            }
            Tag::CodeBlock(kind) => {
                self.flush();
                self.start_block(range.start);
                self.code_block = true;
                self.code_language = match kind {
                    CodeBlockKind::Fenced(info) => {
                        info.split_whitespace().next().unwrap_or("").to_string()
                    }
                    CodeBlockKind::Indented => String::new(),
                };
                self.prefixes.push(Prefix {
                    first: None,
                    rest: "    ".into(),
                    kind: None,
                });
            }
            Tag::HtmlBlock => {
                self.flush();
                self.code_text.clear();
            }
            Tag::List(start) => {
                self.flush();
                if self.lists.is_empty() {
                    self.start_block(range.start);
                }
                self.lists.push(*start);
                self.loose.push(false);
            }
            Tag::Item => {
                self.flush();
                // Before the bullet, not between it and its text.
                if self.blank {
                    self.start_block(range.start);
                }
                self.block_src = self.char_at(range.start);
                let depth = self.lists.len().saturating_sub(1);
                let marker = match self.lists.last_mut() {
                    Some(Some(n)) => {
                        let m = format!("{n}. ");
                        *n += 1;
                        m
                    }
                    _ => format!("{} ", ["•", "◦", "▪"][depth % 3]),
                };
                let rest = " ".repeat(str_width(&marker));
                self.prefixes.push(Prefix {
                    first: Some(marker),
                    rest,
                    kind: Some(Kind::Punctuation),
                });
            }
            Tag::Table(aligns) => {
                self.flush();
                self.start_block(range.start);
                self.table = Some(Table {
                    aligns: aligns.clone(),
                    ..Table::default()
                });
            }
            Tag::TableHead | Tag::TableRow => {
                if let Some(t) = &mut self.table {
                    t.rows.push(Vec::new());
                }
            }
            Tag::TableCell => self.inline.clear(),
            Tag::Emphasis => self.kinds.push(Kind::Emphasis),
            Tag::Strong => self.kinds.push(Kind::Strong),
            Tag::Strikethrough => self.kinds.push(Kind::Strikethrough),
            Tag::Superscript | Tag::Subscript => {
                let k = self.kind();
                self.kinds.push(k.unwrap_or(Kind::Emphasis));
            }
            Tag::Link { .. } => self.kinds.push(Kind::Link),
            Tag::Image { .. } => {
                self.kinds.push(Kind::Link);
                self.push_str("[image: ", Some(Kind::Punctuation), range.start);
            }
            Tag::FootnoteDefinition(name) => {
                self.flush();
                self.start_block(range.start);
                let s = format!("[^{name}]: ");
                self.push_str(&s, Some(Kind::Link), range.start);
            }
            Tag::DefinitionList | Tag::DefinitionListTitle | Tag::DefinitionListDefinition => {
                self.flush();
                self.start_block(range.start);
            }
            // A file's settings, before its text: as they are.
            Tag::MetadataBlock(_) => {
                self.start_block(range.start);
                self.code_block = true;
                self.code_language.clear();
            }
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph => {
                self.flush();
                self.blank = true;
            }
            TagEnd::Heading(level) => {
                self.kinds.pop();
                let text = std::mem::take(&mut self.inline);
                let at = text.first().map_or(self.block_src, |c| c.src);
                let lines = self.wrap(&text);
                let widest = lines.iter().map(|l| line_width(l)).max().unwrap_or(0);
                for line in lines {
                    self.emit(line);
                }
                let rule = match level {
                    HeadingLevel::H1 => Some('═'),
                    HeadingLevel::H2 => Some('─'),
                    _ => None,
                };
                if let Some(c) = rule {
                    self.emit(vec![
                        Cell {
                            c,
                            kind: Some(Kind::Heading),
                            src: at
                        };
                        widest
                    ]);
                }
                self.blank = true;
            }
            TagEnd::BlockQuote(_) => {
                self.flush();
                self.prefixes.pop();
                self.kinds.pop();
                self.blank = true;
            }
            TagEnd::CodeBlock => {
                self.code_block = false;
                self.emit_code();
                self.prefixes.pop();
                self.blank = true;
            }
            TagEnd::HtmlBlock => self.emit_html(),
            TagEnd::List(_) => {
                self.flush();
                self.lists.pop();
                self.loose.pop();
                // One inside another is spaced as that one is.
                if self.loose.last().is_none_or(|&loose| loose) {
                    self.blank = true;
                }
            }
            TagEnd::Item => {
                self.flush();
                // An empty item still shows its bullet.
                if self.prefixes.last().is_some_and(|p| p.first.is_some()) {
                    self.emit(Vec::new());
                }
                self.prefixes.pop();
            }
            TagEnd::Table => {
                if let Some(t) = self.table.take() {
                    self.emit_table(t);
                }
                self.blank = true;
            }
            TagEnd::TableHead => {
                if let Some(t) = &mut self.table {
                    t.head_rows = t.rows.len();
                }
            }
            TagEnd::TableRow => {}
            TagEnd::TableCell => {
                let cell = std::mem::take(&mut self.inline);
                if let Some(row) = self.table.as_mut().and_then(|t| t.rows.last_mut()) {
                    row.push(cell);
                }
            }
            TagEnd::Emphasis
            | TagEnd::Strong
            | TagEnd::Strikethrough
            | TagEnd::Superscript
            | TagEnd::Subscript
            | TagEnd::Link => {
                self.kinds.pop();
            }
            TagEnd::Image => {
                self.kinds.pop();
                let at = self.inline.last().map_or(self.block_src, |c| c.src);
                self.inline.push(Cell {
                    c: ']',
                    kind: Some(Kind::Punctuation),
                    src: at,
                });
            }
            TagEnd::FootnoteDefinition
            | TagEnd::DefinitionList
            | TagEnd::DefinitionListTitle
            | TagEnd::DefinitionListDefinition => {
                self.flush();
                self.blank = true;
            }
            TagEnd::MetadataBlock(_) => {
                self.code_block = false;
                self.emit_code();
                self.blank = true;
            }
        }
    }

    /// A new block: a blank line first if one is due.
    fn start_block(&mut self, at: usize) {
        self.block_src = self.char_at(at);
        if self.blank && !self.lines.is_empty() {
            self.emit(Vec::new());
        }
        self.blank = false;
    }

    /// Text from the source at `range`: each character maps to its place in
    /// the source if the text is found there as it is (not when escapes or
    /// entities changed it), else to the start.
    fn push_source_text(&mut self, text: &str, range: Range<usize>, kind: Option<Kind>) {
        let slice = self.src.get(range.clone()).unwrap_or("");
        let start = slice.find(text).map(|i| range.start + i);
        let fallback = self.char_at(range.start);
        let mut at = start.map(|b| self.char_at(b));
        for c in text.chars() {
            self.inline.push(Cell {
                c,
                kind,
                src: at.unwrap_or(fallback),
            });
            if let Some(a) = &mut at {
                *a += 1;
            }
        }
    }

    fn push_str(&mut self, s: &str, kind: Option<Kind>, at: usize) {
        let src = self.char_at(at);
        self.inline.extend(s.chars().map(|c| Cell { c, kind, src }));
    }

    /// A code block's text, kept until its end.
    fn code_text(&mut self, text: &str, range: Range<usize>) {
        let slice = self.src.get(range.clone()).unwrap_or("");
        let base = slice.find(text).map(|i| self.char_at(range.start + i));
        let fallback = self.char_at(range.start);
        for (i, c) in text.chars().enumerate() {
            self.code_text.push((c, base.map_or(fallback, |b| b + i)));
        }
    }

    /// Writes a code block: its lines as they are, never wrapped,
    /// highlighted in the language its fence names if there's an engine
    /// for it, else all code.
    fn emit_code(&mut self) {
        let cells = std::mem::take(&mut self.code_text);
        let text: String = cells.iter().map(|&(c, _)| c).collect();
        let per_char: Vec<Option<Kind>> = match (self.code_kinds)(&self.code_language, &text) {
            Some(kinds) => {
                let mut v = vec![None; cells.len()];
                for (r, k) in kinds {
                    for slot in v.iter_mut().take(r.end).skip(r.start) {
                        *slot = Some(k);
                    }
                }
                v
            }
            None => vec![Some(Kind::Code); cells.len()],
        };
        let mut line = Vec::new();
        for (&(c, src), kind) in cells.iter().zip(per_char) {
            if c == '\n' {
                self.emit(std::mem::take(&mut line));
            } else {
                line.push(Cell { c, kind, src });
            }
        }
        if !line.is_empty() {
            self.emit(line);
        }
    }

    /// Writes a block of HTML: its lines as they are, but without comments,
    /// nor the lines left empty by them.
    fn emit_html(&mut self) {
        let text = std::mem::take(&mut self.code_text);
        let is = |at: usize, s: &str| {
            let here = text[at..].iter().map(|&(c, _)| c);
            here.take(s.len()).eq(s.chars())
        };
        let mut lines: Vec<(Line, bool)> = vec![Default::default()];
        let mut comment = false;
        for (i, &(c, src)) in text.iter().enumerate() {
            comment = comment || is(i, "<!--");
            let (line, had_comment) = lines.last_mut().expect("a line");
            *had_comment |= comment;
            if c == '\n' {
                lines.push((Vec::new(), comment));
            } else if !comment {
                let kind = Some(Kind::Comment);
                line.push(Cell { c, kind, src });
            }
            comment = comment && !(i >= 2 && is(i - 2, "-->"));
        }
        // After the last line's break.
        if lines.last().is_some_and(|(line, _)| line.is_empty()) {
            lines.pop();
        }
        lines.retain(|(line, had_comment)| !had_comment || !trim(line).is_empty());
        let Some(at) = lines.iter().find_map(|(line, _)| line.first()) else {
            return;
        };
        let at = at.src;
        self.start_block(0);
        self.block_src = at;
        for (line, _) in lines {
            self.emit(line);
        }
        self.blank = true;
    }

    /// Writes the waiting inline text as wrapped lines. With none, a bullet
    /// waits for the text to come.
    fn flush(&mut self) {
        let text = std::mem::take(&mut self.inline);
        if text.iter().all(|c| c.c == ' ') {
            return;
        }
        for line in self.wrap(&text) {
            self.emit(line);
        }
    }

    fn prefix_width(&self) -> usize {
        self.prefixes
            .iter()
            .map(|p| str_width(p.first.as_deref().unwrap_or(&p.rest)))
            .sum()
    }

    /// Breaks text into lines that fit beside the prefixes.
    fn wrap(&self, text: &[Cell]) -> Vec<Line> {
        wrap_to(text, self.width.saturating_sub(self.prefix_width()).max(10))
    }

    /// Writes a line after the prefixes; an item's bullet goes on its
    /// first line only.
    fn emit(&mut self, cells: Line) {
        let src = cells.first().map_or(self.block_src, |c| c.src);
        let mut line = Vec::new();
        for p in &mut self.prefixes {
            let s = p.first.take().unwrap_or_else(|| p.rest.clone());
            line.extend(s.chars().map(|c| Cell {
                c,
                kind: p.kind,
                src,
            }));
        }
        line.extend(cells);
        // No trailing blanks from prefixes on an empty line.
        while line.last().is_some_and(|c| c.c == ' ') {
            line.pop();
        }
        self.lines.push(line);
    }

    /// Lines a table up. A table whose header row is empty is laid out as
    /// plain columns, without its header or bars; one with a header has
    /// bars between columns and a rule under the header, which is in bold.
    /// When a table is too wide, its widest columns narrow and wrap.
    fn emit_table(&mut self, t: Table) {
        let plain = t.head_rows > 0
            && t.rows[..t.head_rows]
                .iter()
                .all(|r| r.iter().all(|c| trim(c).is_empty()));
        let skip = if plain { t.head_rows } else { 0 };
        let rows = &t.rows[skip..];
        let ncols = rows.iter().map(Vec::len).max().unwrap_or(0);
        if ncols == 0 {
            return;
        }
        let mut widths = vec![0; ncols];
        for row in rows {
            for (i, cell) in row.iter().enumerate() {
                let lines = trim(cell).split(|c| c.c == '\n').map(line_width);
                widths[i] = widths[i].max(lines.max().unwrap_or(0));
            }
        }
        let gap = if plain { "  " } else { " │ " };
        let room = self.width.saturating_sub(self.prefix_width());
        // Too wide: the widest column narrows, a column at a time, but not
        // below its longest word; cells then wrap to their column. If even
        // that can't fit, the widest columns narrow further, breaking words,
        // but not below BROKEN_COLUMN; if even that can't fit, the table is
        // left whole, and cut off at the edge.
        let longest_word: Vec<usize> = (0..ncols)
            .map(|i| {
                rows.iter()
                    .filter_map(|r| r.get(i))
                    .flat_map(|c| c.split(|cell| matches!(cell.c, ' ' | '\n')).map(line_width))
                    .max()
                    .unwrap_or(0)
            })
            .collect();
        let gaps = gap.chars().count() * (ncols - 1);
        let floors: [Vec<usize>; 2] = [
            longest_word.iter().map(|w| (*w).max(1)).collect(),
            longest_word
                .iter()
                .map(|w| (*w).clamp(1, BROKEN_COLUMN))
                .collect(),
        ];
        let whole = widths.clone();
        for floor in &floors {
            while widths.iter().sum::<usize>() + gaps > room {
                let narrowest_possible = (0..ncols)
                    .filter(|&i| widths[i] > floor[i])
                    .max_by_key(|&i| (widths[i], i));
                match narrowest_possible {
                    Some(i) => widths[i] -= 1,
                    None => break,
                }
            }
        }
        if widths.iter().sum::<usize>() + gaps > room {
            widths = whole;
        }
        let bar = |src: usize, s: &str| -> Vec<Cell> {
            s.chars()
                .map(|c| Cell {
                    c,
                    kind: Some(Kind::Punctuation),
                    src,
                })
                .collect()
        };
        for (r, row) in rows.iter().enumerate() {
            let head = r + skip < t.head_rows;
            let src = row
                .iter()
                .find_map(|c| c.first())
                .map_or(self.block_src, |c| c.src);
            let space = Cell {
                c: ' ',
                kind: None,
                src,
            };
            // Each cell's lines.
            let cells: Vec<Vec<Line>> = widths
                .iter()
                .enumerate()
                .map(|(i, &width)| {
                    let cell = row.get(i).map_or(&[][..], |c| trim(c));
                    let cell: Line = cell
                        .iter()
                        .map(|&c| Cell {
                            kind: if head {
                                Some(c.kind.unwrap_or(Kind::Strong))
                            } else {
                                c.kind
                            },
                            ..c
                        })
                        .collect();
                    if line_width(&cell) > width || cell.iter().any(|c| c.c == '\n') {
                        wrap_to(&cell, width)
                    } else {
                        vec![cell]
                    }
                })
                .collect();
            let height = cells.iter().map(Vec::len).max().unwrap_or(1);
            for k in 0..height {
                let mut line = Vec::new();
                for (i, &width) in widths.iter().enumerate() {
                    if i > 0 && plain {
                        line.extend(std::iter::repeat_n(space, gap.len()));
                    } else if i > 0 {
                        line.extend(bar(src, gap));
                    }
                    let empty = Vec::new();
                    let cell = cells[i].get(k).unwrap_or(&empty);
                    let pad = width.saturating_sub(line_width(cell));
                    let (before, after) = match t.aligns.get(i) {
                        Some(Alignment::Right) => (pad, 0),
                        Some(Alignment::Center) => (pad / 2, pad - pad / 2),
                        _ => (0, pad),
                    };
                    line.extend(std::iter::repeat_n(space, before));
                    line.extend(cell.iter().copied());
                    line.extend(std::iter::repeat_n(space, after));
                }
                self.emit(line);
            }
            if head && r + skip + 1 == t.head_rows {
                // The rows' own bars, joined by plain hyphens: some terminals'
                // fonts draw `─` a little wider or narrower than a letter,
                // and a line of them drifts from the rows.
                let rule: Vec<String> = widths.iter().map(|w| "-".repeat(*w)).collect();
                let rule = bar(src, &rule.join("-│-"));
                self.emit(rule);
            }
        }
    }

    fn finish(self) -> Layout {
        let mut out = Layout::default();
        let mut pos = 0;
        let mut open: Option<(usize, Kind)> = None;
        let close = |out: &mut Layout, open: &mut Option<(usize, Kind)>, pos: usize| {
            if let Some((start, k)) = open.take() {
                out.styles.push((start..pos, k));
            }
        };
        for line in self.lines {
            for cell in &line {
                if open.map(|(_, k)| k) != cell.kind {
                    close(&mut out, &mut open, pos);
                    open = cell.kind.map(|k| (pos, k));
                }
                out.text.push(cell.c);
                out.source.push(cell.src);
                pos += 1;
            }
            close(&mut out, &mut open, pos);
            out.text.push('\n');
            // A blank line's is from where the one before it ends.
            let before = out.source.last().copied().unwrap_or(0);
            out.source.push(line.last().map_or(before, |c| c.src));
            pos += 1;
        }
        out
    }
}

/// The narrowest a table column gets by breaking its words.
const BROKEN_COLUMN: usize = 10;

/// Breaks text into lines of at most `room` columns, at spaces, and within
/// words too long for a line.
fn wrap_to(text: &[Cell], room: usize) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut line: Line = Vec::new();
    let mut col = 0;
    for part in text.split(|c| c.c == '\n') {
        for word in part.split(|c| c.c == ' ').filter(|w| !w.is_empty()) {
            let w = line_width(word);
            if col > 0 && col + 1 + w > room {
                lines.push(std::mem::take(&mut line));
                col = 0;
            }
            if col > 0 {
                // The space keeps the kind of the word before, so a link or
                // bold phrase is styled across its spaces.
                let before = line.last().copied().expect("a character");
                let kind = if before.kind == word[0].kind {
                    before.kind
                } else {
                    None
                };
                line.push(Cell {
                    c: ' ',
                    kind,
                    src: before.src + 1,
                });
                col += 1;
            }
            for &cell in word {
                let cw = cell.c.width().unwrap_or(0);
                if col + cw > room && col > 0 {
                    lines.push(std::mem::take(&mut line));
                    col = 0;
                }
                line.push(cell);
                col += cw;
            }
        }
        lines.push(std::mem::take(&mut line));
        col = 0;
    }
    while lines.len() > 1 && lines.last().is_some_and(Vec::is_empty) {
        lines.pop();
    }
    lines
}

/// The Markdown engine: the kinds of a Markdown file's own text, from the
/// same parser as the layout. The markup (`#`, `**`, backticks, brackets
/// and link targets, bullets, `>`, fences, table bars) is
/// [`Kind::Markup`]; the text inside takes the kind of what it's in.
#[derive(Debug)]
pub struct MarkdownEngine;

impl Engine for MarkdownEngine {
    fn highlight(&self, src: &str) -> Kinds {
        kinds(&parse(src))
    }

    fn incremental(&self) -> Option<Box<dyn Highlighter>> {
        Some(Box::new(MarkdownHighlighter::default()))
    }
}

/// Characters below which the kinds are worked out again at once after an
/// edit, rather than once typing pauses.
const AT_ONCE: usize = 1_000_000;

/// The Markdown engine at work on a buffer. It keeps only the kinds; a
/// preview asking for the parse gets it, and the kinds are worked out from
/// the same parse then, so a change is parsed once for both. After an edit
/// the kinds are moved along by it, and worked out again once typing
/// pauses (`Editor::highlight_due`), as parsing a big file takes long: a
/// second for 100 MB.
#[derive(Debug, Default)]
struct MarkdownHighlighter {
    kinds: Option<Kinds>,
    stale: bool,
}

impl Highlighter for MarkdownHighlighter {
    fn edited(&mut self, _text: &Text, edit: &Edit) {
        if let Some(kinds) = &mut self.kinds {
            shift_kinds(kinds, edit);
            self.stale = true;
        }
    }

    fn replaced(&mut self, _text: &Text) {
        self.kinds = None;
        self.stale = false;
    }

    fn kinds(&mut self, text: &Text, range: Range<usize>) -> Kinds {
        // A small file at once, not when typing pauses: a million
        // characters parse in about 3 ms on a phone (the user's,
        // 2026-12-27).
        if text.len() < AT_ONCE {
            self.refresh(text);
        }
        let all = self
            .kinds
            .get_or_insert_with(|| kinds(&parse(&text.to_string())));
        in_range(all, range)
    }

    fn markdown(&mut self, text: &Text) -> Option<Parsed> {
        let parsed = parse(&text.to_string());
        if self.kinds.is_none() || self.stale {
            self.kinds = Some(kinds(&parsed));
            self.stale = false;
        }
        Some(parsed)
    }

    fn stale(&self) -> bool {
        self.stale
    }

    fn refresh(&mut self, text: &Text) {
        if self.stale {
            self.kinds = Some(kinds(&parse(&text.to_string())));
            self.stale = false;
        }
    }
}

/// The kinds of parsed Markdown's own text.
fn kinds(parsed: &Parsed) -> Kinds {
    let src = parsed.src.as_str();
    let char_at = |b: usize| parsed.chars.char_at(b);
    let mut per_char: Vec<Option<Kind>> = vec![None; parsed.chars.len];
    let mut paint = |range: Range<usize>, kind: Option<Kind>| {
        let (a, b) = (char_at(range.start), char_at(range.end));
        for slot in &mut per_char[a..b] {
            *slot = kind;
        }
    };
    // The kind of text inside each element open now.
    let mut inside: Vec<Option<Kind>> = Vec::new();
    for (event, range) in &parsed.events {
        let range = range.clone();
        let here = inside.last().copied().flatten();
        match event {
            Event::Start(tag) => {
                // Whether the element's own range is markup, before its
                // text is painted over it; and the kind of that text.
                let (markup, kind) = match tag {
                    Tag::Heading { .. } => (true, Some(Kind::Heading)),
                    Tag::Emphasis => (true, Some(Kind::Emphasis)),
                    Tag::Strong => (true, Some(Kind::Strong)),
                    Tag::Link { .. } | Tag::Image { .. } => (true, Some(Kind::Link)),
                    Tag::BlockQuote(_) => (true, Some(Kind::Quote)),
                    Tag::CodeBlock(_) => (true, Some(Kind::Code)),
                    Tag::HtmlBlock => (false, Some(Kind::Comment)),
                    Tag::TableHead => (false, Some(Kind::Strong)),
                    Tag::Strikethrough => (true, Some(Kind::Strikethrough)),
                    Tag::MetadataBlock(_) => (true, Some(Kind::Code)),
                    Tag::Superscript
                    | Tag::Subscript
                    | Tag::Item
                    | Tag::Table(_)
                    | Tag::FootnoteDefinition(_) => (true, here),
                    _ => (false, here),
                };
                if markup {
                    paint(range, Some(Kind::Markup));
                }
                inside.push(kind);
            }
            Event::End(_) => {
                inside.pop();
            }
            Event::Text(_) => paint(range, here),
            Event::Code(code) | Event::InlineMath(code) | Event::DisplayMath(code) => {
                let slice = src.get(range.clone()).unwrap_or("");
                paint(range.clone(), Some(Kind::Markup));
                if let Some(i) = slice.find(&**code) {
                    let start = range.start + i;
                    paint(start..start + code.len(), Some(Kind::Code));
                }
            }
            Event::Html(_) | Event::InlineHtml(_) => paint(range, Some(Kind::Comment)),
            Event::Rule | Event::TaskListMarker(_) => paint(range, Some(Kind::Markup)),
            Event::FootnoteReference(_) => paint(range, Some(Kind::Link)),
            Event::SoftBreak | Event::HardBreak => {}
        }
    }
    crate::highlight::ranges(&per_char)
}

/// Whether an HTML tag is `<br>`, however it's written.
fn is_break(tag: &str) -> bool {
    let name = tag
        .trim_start_matches('<')
        .trim_end_matches(['/', '>', ' ']);
    name.eq_ignore_ascii_case("br")
}

/// A cell's text without spaces around it.
fn trim(cell: &[Cell]) -> &[Cell] {
    let start = cell.iter().position(|c| c.c != ' ').unwrap_or(cell.len());
    let end = cell
        .iter()
        .rposition(|c| c.c != ' ')
        .map_or(start, |e| e + 1);
    &cell[start..end]
}

fn line_width(cells: &[Cell]) -> usize {
    cells.iter().map(|c| c.c.width().unwrap_or(0)).sum()
}

fn str_width(s: &str) -> usize {
    s.chars().map(|c| c.width().unwrap_or(0)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The layout's text, and its kinds as a parallel line: a letter for
    /// each kind, `.` for none.
    fn show(src: &str, width: usize) -> (String, String) {
        let l = layout(src, width);
        let mut kinds = String::new();
        for (i, c) in l.text.chars().enumerate() {
            if c == '\n' {
                kinds.push('\n');
                continue;
            }
            let k = l
                .styles
                .iter()
                .find(|(r, _)| r.contains(&i))
                .map(|(_, k)| *k);
            kinds.push(match k {
                None => '.',
                Some(Kind::Heading) => 'H',
                Some(Kind::Emphasis) => 'e',
                Some(Kind::Strong) => 's',
                Some(Kind::Code) => 'c',
                Some(Kind::Link) => 'l',
                Some(Kind::Quote) => 'q',
                Some(Kind::Strikethrough) => 'x',
                Some(Kind::Punctuation) => 'p',
                Some(Kind::Comment) => '#',
                Some(Kind::Markup) => 'm',
                Some(_) => '?',
            });
        }
        assert_eq!(l.source.len(), l.text.chars().count());
        (l.text, kinds)
    }

    /// A small file's kinds are worked out again at once after an edit,
    /// not when typing pauses: new markup shows as it's typed.
    #[test]
    fn a_small_file_is_highlighted_again_at_once() {
        let mut h = MarkdownHighlighter::default();
        let text = Text::new("x\n");
        assert_eq!(h.kinds(&text, 0..2), vec![]);
        let text = Text::new("# x\n");
        h.edited(
            &text,
            &Edit::Insert {
                at: 0,
                text: "# ".into(),
            },
        );
        assert!(h.stale());
        assert!(
            h.kinds(&text, 0..4)
                .iter()
                .any(|(_, k)| *k == Kind::Heading)
        );
        assert!(!h.stale());
    }

    #[test]
    fn a_preview_parse_gives_the_highlighter_its_kinds_too() {
        let mut h = MarkdownHighlighter::default();
        let text = Text::new("# Title\n");
        assert!(h.markdown(&text).is_some());
        assert_eq!(
            h.kinds,
            Some(vec![
                (0..2, Kind::Markup),
                (2..7, Kind::Heading),
                (7..8, Kind::Markup)
            ])
        );
        // A change: the kinds move along, the `!` going on with the title,
        // until they're worked out again: once typing pauses, in a big file;
        // in a small one, at once, as here.
        let text = Text::new("# Title!\n");
        h.edited(
            &text,
            &Edit::Insert {
                at: 7,
                text: "!".into(),
            },
        );
        assert!(h.stale());
        assert_eq!(
            h.kinds(&text, 0..9),
            vec![
                (0..2, Kind::Markup),
                (2..8, Kind::Heading),
                (8..9, Kind::Markup)
            ]
        );
        h.refresh(&text);
        assert!(!h.stale());
        assert_eq!(
            h.kinds(&text, 0..9),
            vec![
                (0..2, Kind::Markup),
                (2..8, Kind::Heading),
                (8..9, Kind::Markup)
            ]
        );
    }

    #[test]
    fn character_offsets_of_bytes() {
        let src = "a→b€€c\u{1F600}d";
        let index = CharIndex::new(src);
        assert_eq!(index.len, src.chars().count());
        for b in 0..=src.len() {
            let want = src.char_indices().filter(|&(i, _)| i < b).count();
            assert_eq!(index.char_at(b), want, "byte {b}");
        }
        assert_eq!(CharIndex::new("plain").wide, vec![]);
    }

    #[test]
    fn headings_and_inline_kinds() {
        let (text, kinds) = show("# Title\n\nSome **bold**, *it* and `x`.\n", 40);
        assert_eq!(text, "Title\n═════\n\nSome bold, it and x.\n");
        assert_eq!(kinds, "HHHHH\nHHHHH\n\n.....ssss..ee.....c.\n");
    }

    #[test]
    fn paragraphs_wrap() {
        // In 20 columns, lines are at most 19 wide: the last column is for
        // the `$` of a line that doesn't fit.
        let (text, _) = show("one two three four five six seven eight nine ten\n", 20);
        assert_eq!(text, "one two three four\nfive six seven\neight nine ten\n");
    }

    #[test]
    fn html() {
        let text = |src: &str| show(src, 40).0;
        // A block's lines are together, without its comments.
        assert_eq!(
            text("a\n\n<div>\n<b>\n</div>\n\nb\n"),
            "a\n\n<div>\n<b>\n</div>\n\nb\n"
        );
        assert_eq!(text("a\n\n<!-- x\n\ny -->\n\nb\n"), "a\n\nb\n");
        assert_eq!(text("a\n\n<!-- x -->\n"), "a\n");
        assert_eq!(text("<p>\n<!-- x -->\n\nb <!-- y --> c\n"), "<p>\n\nb c\n");
        assert_eq!(text("<div><!-- x -->a</div>\n"), "<div>a</div>\n");
        // One that's never closed.
        assert_eq!(text("a\n\n<!-- x\n"), "a\n");
        // `<br>`, in tables too.
        assert_eq!(
            text("a<br>b<BR />c <kbd>d</kbd>\n"),
            "a\nb\nc <kbd>d</kbd>\n"
        );
        assert_eq!(
            text("| a | b |\n|---|---|\n| one<br>two | x |\n"),
            "a   │ b\n----│--\none │ x\ntwo │\n"
        );
    }

    #[test]
    fn notes_settings_and_strikethrough() {
        let (text, kinds) = show("> [!NOTE]\n> Take care.\n", 40);
        assert_eq!(text, "│ Note\n│ Take care.\n");
        assert!(kinds.starts_with("ppssss\n"), "{kinds}");
        let (text, kinds) = show("~~gone~~ *it*\n", 40);
        assert_eq!((&*text, &*kinds), ("gone it\n", "xxxx.ee\n"));
        // Settings are only at the top.
        let (text, kinds) = show("---\na: 1\nb: 2\n---\n# H\n", 40);
        assert_eq!(text, "a: 1\nb: 2\n\nH\n═\n");
        assert!(kinds.starts_with("cccc\ncccc\n"), "{kinds}");
        let (text, _) = show("a\n\n---\nb\n\n---\n", 12);
        assert_eq!(text, "a\n\n───────────\n\nb\n\n───────────\n");
        // The file's own text.
        let of = |src: &str| {
            let parsed = parse(src);
            super::kinds(&parsed)
        };
        assert_eq!(of("---\na: 1\n---\n")[1], (4..9, Kind::Code));
        assert_eq!(of("~~x~~")[1], (2..3, Kind::Strikethrough));
    }

    #[test]
    fn lists_quotes_and_code() {
        let (text, _) = show(
            "- a\n- b\n  - c\n\n1. x\n2. y\n\n> q\n\n```\nfn f() {}\n```\n",
            40,
        );
        assert_eq!(
            text,
            "• a\n• b\n  ◦ c\n\n1. x\n2. y\n\n│ q\n\n    fn f() {}\n"
        );
    }

    #[test]
    fn tables_line_up() {
        let (text, _) = show("| a | bb |\n|---|---:|\n| ccc | d |\n", 40);
        assert_eq!(text, "a   │ bb\n----│---\nccc │  d\n");
    }

    #[test]
    fn tables_without_a_header_and_too_wide() {
        let (text, kinds) = show(
            "| | |\n|---|---|\n| `a` | one two three four five six |\n| bb | x |\n",
            25,
        );
        assert_eq!(text, "a   one two three four\n    five six\nbb  x\n");
        assert!(kinds.starts_with("c..."), "{kinds}");
    }

    #[test]
    fn a_table_too_narrow_for_its_words_breaks_them() {
        let (text, _) = show(
            "| | |\n|---|---|\n| `a` | one delete_next_character |\n",
            16,
        );
        assert_eq!(text, "a  one\n   delete_next_\n   character\n");
        // Not below ten columns: a table that can't fit even so is left
        // whole, and cut off at the edge.
        let (text, _) = show(
            "| | |\n|---|---|\n| `abcdefgh` | delete_next_character |\n",
            16,
        );
        assert_eq!(text, "abcdefgh  delete_next_character\n");
    }

    #[test]
    fn wide_tables_narrow_their_widest_columns() {
        // 24 columns: "a" can't narrow, the middle column wraps, "end" fits.
        let (text, _) = show(
            "| a | b | c |\n|---|---|---|\n| x | one two three four | end |\n",
            24,
        );
        assert_eq!(
            text,
            "a │ b             │ c\n--│---------------│----\nx │ one two three │ end\n  │ four          │\n"
        );
    }

    #[test]
    fn the_source_of_each_character() {
        let src = "# Hi\n\nSee **this**.\n";
        let l = layout(src, 40);
        let chars: Vec<char> = src.chars().collect();
        // "this" in the preview comes from "this" in the source.
        let i = l.text[..l.text.find("this").unwrap()].chars().count();
        let s = l.source[i];
        assert_eq!(chars[s..s + 4].iter().collect::<String>(), "this");
    }
}
