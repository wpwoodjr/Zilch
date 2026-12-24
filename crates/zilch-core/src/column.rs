//! Screen columns within a line (the original's `INDENT.RAT`), counting from
//! 0. Columns are what the screen shows: tabs stop every 8 columns, wide
//! characters take two, and control characters take the width of their
//! escapes.

use crate::screen::columns;
use crate::text::Text;
use unicode_segmentation::UnicodeSegmentation;

/// The graphemes of the line containing `pos`, each with its position and
/// starting column, up to the end of the line.
pub(crate) fn line_graphemes(t: &Text, pos: usize) -> impl Iterator<Item = (usize, usize, usize)> {
    let line = t.line_of(pos);
    let start = t.line_start(line);
    let s: String = t.line_chars(line, 0).collect();
    let mut out = Vec::new();
    let (mut p, mut col) = (start, 0);
    for g in s.graphemes(true) {
        let w = columns(g, col);
        out.push((p, col, w));
        p += g.chars().count();
        col += w;
    }
    out.into_iter()
}

/// The column of `pos` (the original's `current_column`, less one).
pub fn column_of(t: &Text, pos: usize) -> usize {
    let mut col = 0;
    for (p, c, w) in line_graphemes(t, pos) {
        if p >= pos {
            return c;
        }
        col = c + w;
    }
    col
}

/// The first position in the line containing `pos` at or past column `col`,
/// or the end of the line (the original's `goto_column`).
pub fn pos_at_column(t: &Text, pos: usize, col: usize) -> usize {
    for (p, c, _) in line_graphemes(t, pos) {
        if c >= col {
            return p;
        }
    }
    t.eol(pos)
}

/// The tabs and spaces that move from column `from` to column `to` (the
/// original's `tab_to_column`): a tab wherever one fits, then spaces.
pub fn fill(from: usize, to: usize) -> String {
    let mut s = String::new();
    let mut c = from;
    while c < to {
        let stop = c + 8 - c % 8;
        if stop <= to {
            s.push('\t');
            c = stop;
        } else {
            s.push(' ');
            c += 1;
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_with_tabs_and_wide_characters() {
        let t = Text::new("a\tb\u{4E2D}c\n");
        assert_eq!(column_of(&t, 0), 0);
        assert_eq!(column_of(&t, 1), 1);
        assert_eq!(column_of(&t, 2), 8);
        assert_eq!(column_of(&t, 4), 11);
        assert_eq!(column_of(&t, 5), 12);
        assert_eq!(pos_at_column(&t, 0, 5), 2);
        assert_eq!(pos_at_column(&t, 0, 10), 4);
        assert_eq!(pos_at_column(&t, 0, 99), 5);
    }

    #[test]
    fn fill_uses_tabs_then_spaces() {
        assert_eq!(fill(0, 10), "\t  ");
        assert_eq!(fill(3, 8), "\t");
        assert_eq!(fill(3, 5), "  ");
        assert_eq!(fill(5, 5), "");
    }
}
