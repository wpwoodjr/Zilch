//! The rendered screen (plan section 3.8).
//!
//! A [`Frame`] is rows of styled spans plus a cursor. Each span has an explicit
//! starting column, and every non-ASCII character gets its own span, so a front
//! end can position the cursor before each one rather than trusting the
//! terminal's idea of character widths.

use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// What a piece of the screen is, not what colour it is. Front ends choose
/// the look.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Style {
    Text,
    /// A control character or other character shown as an escape (`^X`,
    /// `\177`, `<U+0085>`).
    Escape,
    /// The `$` marking a line cut off at the right, or slid off the left.
    Truncated,
    /// A line number.
    LineNumber,
    /// New: a line number with a change mark (`changes.rs`): tinted as the
    /// line's changed since saved (green put in, yellow changed, red on the
    /// first line for lines taken out above it), and a red line under it
    /// for lines taken out after it; on a row with no number, the line's
    /// last of several, only the line, under blanks. With line numbers off,
    /// their column, a blank, on every row of the line.
    LineNumberChange(Option<Tint>, bool),
    ModeLine,
    /// The mode lines of the windows other than the current one.
    OtherModeLine,
    /// A button at the end of a mode line (`≡`, `—`, `=`, `+`, `×`), in the
    /// current window's and in the others'.
    ModeLineButton,
    OtherModeLineButton,
    /// One that would do nothing now, such as `×` on the only window.
    ModeLineButtonOff,
    OtherModeLineButtonOff,
    /// New: the `│` between two panes, like a mode line on its side, and the
    /// `┴` where it meets one; beside the current pane, like the current
    /// window's. A front end can draw them blank, as the shade shows which is
    /// lit.
    Divider,
    CurrentDivider,
    Message,
    /// Text being selected with the mouse.
    Selected,
    /// New: where searches look, a selection of several lines when the
    /// question was asked (search.rs), shown faintly behind the text, of
    /// its kind if it has one.
    SearchScope(Option<Kind>),
    /// New: the find box's matches (find.rs), but the one selected, of
    /// their kind if they have one; and the box, where what's being looked
    /// for is typed, a toggle that's on, and the `↑` and `↓` buttons; and
    /// what it's replaced.
    Found(Option<Kind>),
    Replaced(Option<Kind>),
    FindBox,
    FindField,
    FindOn,
    FindButton,
    FindCount,
    /// A field's name while it's empty, dim.
    FindPlaceholder,
    /// The menu of keys (menu.rs): what each does, the key, and the one
    /// selected.
    Menu,
    MenuKey,
    MenuSelected,
    /// Text of a particular kind, from syntax highlighting or a preview.
    Kind(Kind),
    /// New: the scroll marker in a pane's last column (marker.rs), behind
    /// the text there, of its kind if it has one.
    ScrollMarker(Option<Kind>),
    /// New: what a diff (`diff.rs`) shows as changed, tinted behind the
    /// text, of its kind if it has one.
    Diff(Tint, Option<Kind>),
    /// New: where a diff's changes are in the whole file, in a pane's last
    /// column (marker.rs), behind the text there, of its kind if it has
    /// one: green put in, red taken out, yellow both.
    ChangeMark(Tint, Option<Kind>),
    /// New: a change mark in a blank cell whose halves differ, its top
    /// half's and its bottom's, either none (the user's, 2026-12-30): a
    /// terminal draws it as a half block.
    ChangeHalves(Option<Tint>, Option<Tint>),
}

/// A diff's tints: sorted ranges of characters that don't overlap.
pub type Tints = Vec<(std::ops::Range<usize>, Tint)>;

/// How a diff tints what's changed (`Style::Diff`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tint {
    /// A line put in, or words put into a line.
    Added,
    /// A line taken out.
    Removed,
    /// Words taken out of a line, struck through.
    Deleted,
    /// New: a run of changes that both takes out and puts in, as the
    /// marks in the last column show it (`Style::ChangeMark`): yellow, as
    /// `~ ` is.
    Changed,
}

/// What a piece of text is, as syntax highlighting or a preview sees it.
/// Every highlighting engine reports these same kinds, and front ends (and
/// later colour themes) choose how each looks, so engines can be swapped
/// without changing either. Text of no particular kind is plain
/// [`Style::Text`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    // Code.
    Keyword,
    Type,
    Function,
    Comment,
    String,
    Number,
    Constant,
    Operator,
    Punctuation,
    // Documents.
    Heading,
    Emphasis,
    Strong,
    Code,
    Link,
    Quote,
    Strikethrough,
    /// The markup of a document, such as Markdown's `#`, `**` and backticks.
    Markup,
    // New: a diff's marks (`diff.rs`): `+`, `-` and `~`.
    Added,
    Removed,
    Changed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub col: u16,
    pub text: String,
    pub style: Style,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    pub spans: Vec<Span>,
    /// New: the columns, from and up to, of the cursor's line in a map
    /// with `line=tint`, to be shaded behind what has no background of its
    /// own (the user's, 2026-12-31).
    pub band: Option<(u16, u16)>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Frame {
    pub width: u16,
    pub height: u16,
    pub rows: Vec<Row>,
    /// (column, row)
    pub cursor: (u16, u16),
    /// The cursor's shape, as the current map says (`cursor=`).
    pub cursor_shape: crate::bindings::CursorShape,
}

impl Frame {
    /// The frame as plain text, one line per row, trailing spaces removed.
    /// Wide characters are followed by nothing in their second column.
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        for row in &self.rows {
            let mut line = String::new();
            let mut col = 0usize;
            for span in &row.spans {
                while col < span.col as usize {
                    line.push(' ');
                    col += 1;
                }
                line.push_str(&span.text);
                col += span.text.width();
            }
            out.push_str(line.trim_end());
            out.push('\n');
        }
        out
    }
}

/// One screen column.
#[derive(Clone, Debug)]
enum Cell {
    Glyph(String, Style),
    /// The second column of a wide character.
    Continuation,
}

/// Lays out one line of text in `width` columns, as the original's
/// `sc_fill_window` did: tabs every 8 columns, control characters as `^X`,
/// DEL as `\177`, and a `$` in the last column when the line doesn't fit.
pub struct LineLayout {
    cells: Vec<Cell>,
    width: usize,
    full: bool,
    /// Column of the cursor, if it was on this line.
    pub cursor: Option<usize>,
    /// Whether what's pushed next is being selected with the mouse.
    selected: bool,
    /// In the search scope (search.rs), shown faintly.
    scoped: bool,
    /// A match of the find box's.
    found: bool,
    /// What the find box replaced.
    replaced: bool,
    /// New: how a diff tints it.
    tint: Option<Tint>,
    /// The kind of text pushed next.
    kind: Option<Kind>,
    /// Columns of the line before this row's first (slid off the left), for
    /// tab stops.
    offset: usize,
}

impl LineLayout {
    pub fn new(width: usize) -> Self {
        LineLayout {
            cells: Vec::with_capacity(width),
            width,
            full: false,
            cursor: None,
            selected: false,
            scoped: false,
            found: false,
            replaced: false,
            tint: None,
            kind: None,
            offset: 0,
        }
    }

    /// Tab stops as if `offset` columns came before the row's first.
    pub fn set_offset(&mut self, offset: usize) {
        self.offset = offset;
    }

    /// A `$` for text slid off the left.
    pub fn push_left_marker(&mut self) {
        self.push_cell("$", Style::Truncated, 1);
    }

    /// Blank columns.
    pub fn push_spaces(&mut self, n: usize) {
        for _ in 0..n {
            self.push_cell(" ", Style::Text, 1);
        }
    }

    pub fn is_full(&self) -> bool {
        self.full
    }

    pub fn col(&self) -> usize {
        self.cells.len()
    }

    /// Marks the cursor at the current column (clamped to the last column).
    pub fn mark_cursor(&mut self) {
        if self.cursor.is_none() {
            self.cursor = Some(self.cells.len().min(self.width.saturating_sub(1)));
        }
    }

    /// Shows what's pushed from now on as selected, or not.
    pub fn set_selected(&mut self, on: bool) {
        self.selected = on;
    }

    /// Shows what's pushed from now on as in the search scope, or not.
    pub fn set_scoped(&mut self, on: bool) {
        self.scoped = on;
    }

    /// Shows what's pushed from now on as a match of the find box's, or not.
    pub fn set_found(&mut self, on: bool) {
        self.found = on;
    }

    /// Shows what's pushed from now on as replaced by the find box, or not.
    pub fn set_replaced(&mut self, on: bool) {
        self.replaced = on;
    }

    /// How a diff tints what's pushed from now on.
    pub fn set_tint(&mut self, tint: Option<Tint>) {
        self.tint = tint;
    }

    /// The kind of the text pushed from now on.
    pub fn set_kind(&mut self, kind: Option<Kind>) {
        self.kind = kind;
    }

    fn push_cell(&mut self, text: &str, style: Style, w: usize) {
        if self.full {
            return;
        }
        let style = match (self.selected, self.kind, style, self.tint) {
            (true, _, _, _) => Style::Selected,
            (false, k, Style::Text, _) if self.found => Style::Found(k),
            (false, k, Style::Text, _) if self.replaced => Style::Replaced(k),
            (false, k, Style::Text, _) if self.scoped => Style::SearchScope(k),
            (false, k, Style::Text, Some(t)) => Style::Diff(t, k),
            (false, Some(k), Style::Text, _) => Style::Kind(k),
            _ => style,
        };
        if self.cells.len() + w > self.width {
            // A wide character that doesn't fit: pad instead.
            while self.cells.len() < self.width {
                self.cells.push(Cell::Glyph(" ".into(), Style::Text));
            }
        } else {
            self.cells.push(Cell::Glyph(text.into(), style));
            for _ in 1..w {
                self.cells.push(Cell::Continuation);
            }
        }
        if self.cells.len() >= self.width {
            self.full = true;
        }
    }

    fn push_ascii(&mut self, s: &str, style: Style) {
        for c in s.chars() {
            let mut b = [0u8; 4];
            self.push_cell(c.encode_utf8(&mut b), style, 1);
        }
    }

    /// Adds one grapheme cluster. Takes [`columns`] columns.
    pub fn push_grapheme(&mut self, g: &str) {
        let mut chars = g.chars();
        let first = chars.next().unwrap_or(' ');
        let single = chars.next().is_none();
        match first {
            '\t' if single => {
                let next = ((self.col() + self.offset) / 8 + 1) * 8 - self.offset;
                while self.col() < next.min(self.width) && !self.full {
                    self.push_cell(" ", Style::Text, 1);
                }
            }
            '\x7f' => self.push_ascii("\\177", Style::Escape),
            c if (c as u32) < 0x20 => {
                self.push_ascii(&format!("^{}", char::from(c as u8 + 0x40)), Style::Escape)
            }
            c if needs_escape(c) => {
                self.push_ascii(&format!("<U+{:04X}>", c as u32), Style::Escape)
            }
            _ => {
                let w = g.width();
                if w == 0 {
                    self.push_ascii(&format!("<U+{:04X}>", first as u32), Style::Escape);
                } else {
                    self.push_cell(g, Style::Text, w);
                }
            }
        }
    }

    /// Finishes the row: a `$` in the last column if the line filled it.
    pub fn into_row(mut self) -> Row {
        if self.full && self.width > 0 {
            let last = self.width - 1;
            if matches!(self.cells[last], Cell::Continuation) && last > 0 {
                self.cells[last - 1] = Cell::Glyph(" ".into(), Style::Text);
            }
            self.cells[last] = Cell::Glyph("$".into(), Style::Truncated);
        }
        cells_to_row(&self.cells)
    }
}

/// How many screen columns the grapheme `g` takes when it starts at column
/// `col`, as [`LineLayout::push_grapheme`] shows it.
pub fn columns(g: &str, col: usize) -> usize {
    let mut chars = g.chars();
    let first = chars.next().unwrap_or(' ');
    let single = chars.next().is_none();
    match first {
        '\t' if single => 8 - col % 8,
        '\x7f' => 4,
        c if (c as u32) < 0x20 => 2,
        c if needs_escape(c) || g.width() == 0 => format!("<U+{:04X}>", c as u32).len(),
        _ => g.width(),
    }
}

/// An answer at a prompt as the message line shows it (new): a line break as
/// `<newline>`, where `^@` was typed as `<prompt>`, and other control
/// characters as in the text (`^G`).
pub(crate) fn spelled_out(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '\n' => out += "<newline>",
            crate::prompt::USERS_PART => out += "<prompt>",
            '\x7f' => out += "\\177",
            c if (c as u32) < 0x20 => {
                out.push('^');
                out.push((c as u8 | 0x40) as char);
            }
            c if needs_escape(c) => out += &format!("<U+{:04X}>", c as u32),
            c => out.push(c),
        }
    }
    out
}

/// Characters never sent to the terminal as themselves: C1 controls (some
/// terminals treat U+009B as the start of a control sequence) and invisible
/// formatting characters such as bidi overrides.
fn needs_escape(c: char) -> bool {
    matches!(c as u32,
        0x80..=0x9F
        | 0x200B..=0x200F
        | 0x2028..=0x202E
        | 0x2060..=0x2064
        | 0x2066..=0x2069
        | 0xFEFF
        | 0xFFF9..=0xFFFB)
}

/// Puts a piece `width` columns wide over a row, from `left`.
pub fn lay_over(row: &mut Row, left: usize, piece: &Row, width: usize) {
    // `Continuation` is drawn as nothing, so it does for a gap too.
    fn put(cells: &mut Vec<Cell>, spans: &[Span], left: usize) {
        for span in spans {
            let mut col = left + span.col as usize;
            for g in span.text.graphemes(true) {
                let end = col + g.width().max(1);
                if cells.len() < end {
                    cells.resize(end, Cell::Continuation);
                }
                cells[col] = Cell::Glyph(g.into(), span.style);
                cells[col + 1..end].fill(Cell::Continuation);
                col = end;
            }
        }
    }
    let mut cells = Vec::new();
    put(&mut cells, &row.spans, 0);
    let right = left + width;
    if cells.len() < right {
        cells.resize(right, Cell::Continuation);
    }
    // A wide character half under the piece goes.
    if let Some(i) = left.checked_sub(1)
        && matches!(&cells[i], Cell::Glyph(g, _) if g.width() > 1)
    {
        cells[i] = Cell::Continuation;
    }
    cells[left..right].fill(Cell::Continuation);
    put(&mut cells, &piece.spans, left);
    // The row's shade stays.
    let band = row.band;
    *row = cells_to_row(&cells);
    row.band = band;
}

/// Changes the style of the columns of a row from `from` up to `to`.
pub fn restyle(row: &mut Row, from: usize, to: usize, f: impl Fn(Style) -> Style) {
    let mut cells = Vec::new();
    for span in &row.spans {
        let mut col = span.col as usize;
        for g in span.text.graphemes(true) {
            let end = col + g.width().max(1);
            if cells.len() < end {
                cells.resize(end, Cell::Continuation);
            }
            let style = if (from..to).contains(&col) {
                f(span.style)
            } else {
                span.style
            };
            cells[col] = Cell::Glyph(g.into(), style);
            col = end;
        }
    }
    *row = cells_to_row(&cells);
}

fn cells_to_row(cells: &[Cell]) -> Row {
    let mut spans: Vec<Span> = Vec::new();
    for (col, cell) in cells.iter().enumerate() {
        let Cell::Glyph(text, style) = cell else {
            continue;
        };
        let ascii = text.is_ascii();
        match spans.last_mut() {
            Some(last)
                if ascii
                    && last.style == *style
                    && last.text.is_ascii()
                    && last.col as usize + last.text.len() == col =>
            {
                last.text.push_str(text);
            }
            _ => spans.push(Span {
                col: col as u16,
                text: text.clone(),
                style: *style,
            }),
        }
    }
    Row { spans, band: None }
}

/// A full-width row in one style, such as a mode line or message line.
/// New: the scroll marker behind the cell at `col` (marker.rs): its text
/// stays, of its kind; a selection, a match or a wide character there keeps
/// its own look.
pub(crate) fn mark_scroll(row: &mut Row, col: usize) {
    mark_cell(row, col, Style::ScrollMarker);
}

/// New: a diff's change mark behind the cell at `col` (marker.rs), as the
/// scroll marker is, which goes over it: its top half and its bottom. In
/// a blank cell whose halves differ, the two; else behind the text, one,
/// yellow if they're two kinds.
pub(crate) fn mark_change(row: &mut Row, col: usize, top: Option<Tint>, bottom: Option<Tint>) {
    let one = match (top, bottom) {
        (Some(t), Some(b)) if t != b => Tint::Changed,
        (Some(t), _) | (None, Some(t)) => t,
        (None, None) => return,
    };
    let blank = !(row.spans.iter()).any(|s| {
        let at = s.col as usize;
        let width = s.text.width();
        (at..at + width).contains(&col) && s.text.chars().nth(col - at).is_some_and(|c| c != ' ')
    });
    match blank && top != bottom {
        true => mark_cell(row, col, |_| Style::ChangeHalves(top, bottom)),
        false => mark_cell(row, col, |k| Style::ChangeMark(one, k)),
    }
}

/// The cell at `col` in `marked`'s style, of its text's kind.
fn mark_cell(row: &mut Row, col: usize, marked: impl Fn(Option<Kind>) -> Style) {
    let mut here = None;
    for span in &row.spans {
        let mut at = span.col as usize;
        for g in span.text.graphemes(true) {
            let w = g.width().max(1);
            if (at..at + w).contains(&col) {
                if w > 1 {
                    return;
                }
                here = Some((g.to_string(), span.style));
            }
            at += w;
        }
    }
    let (text, style) = here.unwrap_or_else(|| (" ".into(), Style::Text));
    let style = match style {
        Style::Text | Style::Truncated | Style::Escape | Style::SearchScope(None) => marked(None),
        Style::Kind(k) | Style::SearchScope(Some(k)) => marked(Some(k)),
        Style::Diff(_, k) | Style::ChangeMark(_, k) => marked(k),
        Style::ChangeHalves(..) => marked(None),
        _ => return,
    };
    let piece = Row {
        spans: vec![Span {
            col: 0,
            text,
            style,
        }],
        band: None,
    };
    lay_over(row, col, &piece, 1);
}

pub fn plain_row(text: &str, width: usize, style: Style, pad: bool) -> Row {
    row_of(&[(text, style)], width, pad.then_some(style))
}

/// A row of pieces in their own styles, cut off at `width`, and with the
/// rest of it filled with `pad`, if given.
pub fn row_of(parts: &[(&str, Style)], width: usize, pad: Option<Style>) -> Row {
    let mut cells = Vec::new();
    let graphemes = parts
        .iter()
        .flat_map(|(text, style)| text.graphemes(true).map(move |g| (g, *style)));
    for (g, style) in graphemes {
        let w = g.width().max(1);
        if cells.len() + w > width {
            break;
        }
        let shown = if g.chars().any(|c| (c as u32) < 0x20 || needs_escape(c)) {
            "?"
        } else {
            g
        };
        cells.push(Cell::Glyph(shown.into(), style));
        for _ in 1..w {
            cells.push(Cell::Continuation);
        }
    }
    if let Some(style) = pad {
        while cells.len() < width {
            cells.push(Cell::Glyph(" ".into(), style));
        }
    }
    cells_to_row(&cells)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(s: &str, width: usize) -> String {
        let mut l = LineLayout::new(width);
        for g in s.graphemes(true) {
            l.push_grapheme(g);
        }
        Frame {
            rows: vec![l.into_row()],
            ..Frame::default()
        }
        .to_text()
        .trim_end_matches('\n')
        .to_string()
    }

    #[test]
    fn tabs_controls_and_truncation() {
        assert_eq!(layout("a\tb", 20), "a       b");
        assert_eq!(layout("x\x01\x7f", 20), "x^A\\177");
        assert_eq!(layout("abcdefghij", 10), "abcdefghi$");
        assert_eq!(layout("abcdefghi", 10), "abcdefghi");
        assert_eq!(layout("\u{85}", 20), "<U+0085>");
    }

    #[test]
    fn wide_characters() {
        assert_eq!(layout("\u{4E2D}\u{6587}", 20), "\u{4E2D}\u{6587}");
        // A wide character crossing the edge is replaced by padding, then `$`.
        assert_eq!(layout("abc\u{4E2D}", 4), "abc$");
        let mut l = LineLayout::new(10);
        l.push_grapheme("\u{4E2D}");
        let row = l.into_row();
        assert_eq!(row.spans.len(), 1);
    }

    #[test]
    fn a_piece_goes_over_a_row() {
        let over = |under: &str, left: usize| {
            let mut row = plain_row(under, 20, Style::Text, false);
            lay_over(&mut row, left, &plain_row("[日]", 4, Style::Menu, true), 4);
            let frame = Frame {
                rows: vec![row],
                ..Frame::default()
            };
            frame.to_text().trim_end().to_string()
        };
        assert_eq!(over("abcdefgh", 2), "ab[日]gh");
        assert_eq!(over("ab", 4), "ab  [日]");
        assert_eq!(over("", 0), "[日]");
        // Wide characters half under either side go.
        assert_eq!(over("a日日日z", 2), "a [日] z");
    }
}
