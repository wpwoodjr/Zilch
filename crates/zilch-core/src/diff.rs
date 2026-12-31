//! New: a diff preview's layout (the user's, 2026-12-28). It shows a buffer
//! against its file on disk: every line of the buffer, with those the file
//! has that the buffer doesn't put back where they were, `- ` before each,
//! and `+ ` before each line the file doesn't have, `  ` before the rest,
//! as `diff -u` marks them, but the whole file rather than parts of it, so
//! it can go with its source as a preview does.
//!
//! A line changed but mostly alike shows once, `~ ` before it, with the
//! words taken out still in it, struck through, and those put in marked,
//! as `git diff --word-diff` shows them (the user's, the same day): where
//! lines are replaced by others, new lines are paired with old ones alike
//! ([`ALIKE`]), as many as can be and the nearest level, the others taken
//! out or put in.
//!
//! The text keeps its language's colours, from the buffer for its lines and
//! from the file for those taken out, and what's changed is tinted behind
//! them ([`Tint`]), as GitHub shows a diff; the marks have colours of their
//! own (the user's, the same day). Each side is highlighted by itself, so a
//! change that opens a comment can colour what follows differently.
//!
//! Side by side (`bdt`, the user's, the same day), as VS Code shows a diff:
//! the buffer itself, with what it adds tinted green ([`side_by_side`]
//! gives where), beside the file as it was, with what's taken out tinted
//! red, no marks, its lines level with the buffer's by following it, as a
//! preview does, not by blank rows.
//!
//! Flipped (`bdw`, the user's, 2026-12-30), for all diffs at once, it
//! reads from the buffer to the file: the buffer's own lines `- ` and red,
//! the file's `+ ` and green, the buffer's first in a run; words struck
//! through the buffer's; side by side, the buffer's tinted red and the
//! file's green, so the older reads left and the newer right.
//!
//! Each character knows where in the buffer it came from, as a Markdown
//! preview's does (`markdown::Layout`): a line of the buffer's from its own
//! characters; its two marks, a removed line and a removed word from the
//! character before, so that the cursor at a place in the buffer is on its
//! text in the diff, not on a mark or what was taken out.

use crate::highlight::Kinds;
use crate::markdown::Layout;
use crate::screen::{Kind, Tint};
use similar::{Algorithm, DiffOp, capture_diff_slices};
use std::ops::Range;

/// How much of two lines, by the characters of their words (not spaces),
/// must be the same for them to be one line changed, rather than one taken
/// out and another put in.
pub const ALIKE: f64 = 0.5;

/// Past this many pairs of lines in one run of changes, they aren't paired:
/// pairing compares each with each.
const MOST_PAIRS: usize = 10_000;

/// New: a run of changes between lines that are the same (the user's,
/// 2026-12-29, for the marks in the last column and going from one to the
/// next): where it is in the diff's text and in the buffer's, and whether
/// it puts lines in, takes them out or both. One that only takes out is
/// empty in the buffer, at the start of the line after it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hunk {
    pub diff: Range<usize>,
    pub buffer: Range<usize>,
    pub tint: Tint,
}

/// Lays out `text` against `base`, line by line, with the kinds of each
/// (by character, as a highlighting engine gives them).
pub fn layout(base: &str, text: &str, base_kinds: &Kinds, kinds: &Kinds, flip: bool) -> Layout {
    write(base, text, base_kinds, kinds, false, flip).0
}

/// Side by side: the old side, `base`, laid out as it was, what's taken out
/// of it tinted, each character from where in `text` it went; and where in
/// `text` what's put in is, to tint.
pub fn side_by_side(
    base: &str,
    text: &str,
    base_kinds: &Kinds,
    kinds: &Kinds,
    flip: bool,
) -> (Layout, Vec<(Range<usize>, Tint)>) {
    write(base, text, base_kinds, kinds, true, flip)
}

fn write(
    base: &str,
    text: &str,
    base_kinds: &Kinds,
    kinds: &Kinds,
    split: bool,
    flip: bool,
) -> (Layout, Vec<(Range<usize>, Tint)>) {
    let old = Side::of(base, base_kinds);
    let new = Side::of(text, kinds);
    let mut out = Writer {
        old: &old,
        new: &new,
        split,
        flip,
        text: String::new(),
        source: Vec::new(),
        kinds: Vec::new(),
        tints: Vec::new(),
        put_in: Vec::new(),
        hunks: Vec::new(),
    };
    // A run of lines taken out and put in, between those the same.
    let mut run: Option<(Range<usize>, Range<usize>)> = None;
    for op in capture_diff_slices(Algorithm::Myers, &old.lines, &new.lines) {
        let (o, n) = (op.old_range(), op.new_range());
        if let DiffOp::Equal { .. } = op {
            if let Some((o, n)) = run.take() {
                out.changes(o, n);
            }
            for (k, i) in o.zip(n) {
                out.same(k, i);
            }
            continue;
        }
        run = Some(match run.take() {
            Some((ro, rn)) => (ro.start..o.end, rn.start..n.end),
            None => (o, n),
        });
    }
    if let Some((o, n)) = run {
        out.changes(o, n);
    }
    out.finish()
}

/// One side of the diff: its lines, where each starts in characters (and
/// its end), and each character's kind.
struct Side<'a> {
    lines: Vec<&'a str>,
    starts: Vec<usize>,
    kinds: Vec<Option<Kind>>,
}

impl<'a> Side<'a> {
    fn of(text: &'a str, kinds: &Kinds) -> Self {
        let lines: Vec<&str> = text.split_inclusive('\n').collect();
        let mut starts = Vec::with_capacity(lines.len() + 1);
        let mut at = 0;
        for line in &lines {
            starts.push(at);
            at += line.chars().count();
        }
        starts.push(at);
        let mut each = vec![None; at];
        for (r, k) in kinds {
            for c in each.get_mut(r.clone()).into_iter().flatten() {
                *c = Some(*k);
            }
        }
        Side {
            lines,
            starts,
            kinds: each,
        }
    }

    fn kind(&self, pos: usize) -> Option<Kind> {
        self.kinds.get(pos).copied().flatten()
    }
}

/// A line's words, spaces and other characters, each its own piece.
fn pieces(line: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let class = |c: char| match c {
        c if c.is_alphanumeric() || c == '_' => 0,
        c if c.is_whitespace() => 1,
        _ => 2,
    };
    let mut chars = line.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let next = chars.peek().map(|&(_, n)| n);
        // Each character other than a word's or a space's on its own.
        if class(c) == 2 || next.is_none_or(|n| class(n) != class(c)) {
            let end = i + c.len_utf8();
            out.push(&line[start..end]);
            start = end;
        }
    }
    out
}

/// Whether two lines are one changed: enough of their words the same.
fn alike(a: &str, b: &str) -> bool {
    let (a, b) = (pieces(a.trim_end()), pieces(b.trim_end()));
    let size = |p: &&str| match p.trim().is_empty() {
        true => 0,
        false => p.chars().count(),
    };
    let total: usize = a.iter().chain(&b).map(size).sum();
    if total == 0 {
        return false;
    }
    let same: usize = capture_diff_slices(Algorithm::Myers, &a, &b)
        .iter()
        .filter_map(|op| match op {
            DiffOp::Equal { old_index, len, .. } => Some(
                a[*old_index..old_index + len]
                    .iter()
                    .map(size)
                    .sum::<usize>(),
            ),
            _ => None,
        })
        .sum();
    (2 * same) as f64 / total as f64 >= ALIKE
}

/// The layout as it's written: each character, where it's from in the
/// buffer, its kind and its tint.
struct Writer<'a> {
    old: &'a Side<'a>,
    new: &'a Side<'a>,
    /// Side by side: only the old side written, with no marks, and what's
    /// put in only noted (`put_in`).
    split: bool,
    /// From the buffer to the file: what each side has the other way about.
    flip: bool,
    text: String,
    source: Vec<usize>,
    kinds: Vec<Option<Kind>>,
    tints: Vec<Option<Tint>>,
    /// Side by side, where in the buffer what's put in is.
    put_in: Vec<(Range<usize>, Tint)>,
    hunks: Vec<Hunk>,
}

impl Writer<'_> {
    /// `t` as it is, or flipped, put in for taken out.
    fn tint(&self, t: Tint) -> Tint {
        match (self.flip, t) {
            (true, Tint::Added) => Tint::Removed,
            (true, Tint::Removed) => Tint::Added,
            _ => t,
        }
    }

    /// The mark, and its kind, for a line only the buffer has (`own`) or
    /// only the file.
    fn only(&self, own: bool) -> (&'static str, Kind) {
        match own != self.flip {
            true => ("+ ", Kind::Added),
            false => ("- ", Kind::Removed),
        }
    }

    fn push(&mut self, c: char, from: usize, kind: Option<Kind>, tint: Option<Tint>) {
        self.text.push(c);
        self.source.push(from);
        self.kinds.push(kind);
        self.tints.push(tint);
    }

    /// Side by side, `range` of the buffer is put in.
    fn note_put_in(&mut self, range: Range<usize>) {
        match self.put_in.last_mut() {
            _ if range.is_empty() => {}
            Some((r, _)) if r.end == range.start => r.end = range.end,
            _ => self.put_in.push((range, self.tint(Tint::Added))),
        }
    }

    /// The file's line `k`, the same as the buffer's line `i`.
    fn same(&mut self, k: usize, i: usize) {
        if !self.split {
            return self.line(i, "  ", None);
        }
        // The file's, from the buffer's.
        let line = self.old.lines[k];
        let chars = line.strip_suffix('\n').unwrap_or(line).chars();
        let (from, start) = (self.old.starts[k], self.new.starts[i]);
        let mut at = start;
        for (o, c) in (from..).zip(chars) {
            self.push(c, at, self.old.kind(o), None);
            at += 1;
        }
        self.push('\n', at, None, None);
    }

    /// The buffer's line `i`, which the file doesn't have.
    fn added(&mut self, i: usize) {
        match self.split {
            true => {
                let (line, start) = (self.new.lines[i], self.new.starts[i]);
                let n = line.strip_suffix('\n').unwrap_or(line).chars().count();
                self.note_put_in(start..start + n);
            }
            false => {
                let (mark, kind) = self.only(true);
                self.line(i, mark, Some(kind));
            }
        }
    }

    /// A line's mark, from the character before `start` in the buffer; none
    /// side by side.
    fn mark(&mut self, mark: &str, start: usize, kind: Option<Kind>) {
        if self.split {
            return;
        }
        for c in mark.chars() {
            self.push(c, start.saturating_sub(1), kind, None);
        }
    }

    /// The buffer's line `i`, marked: its characters from themselves, of
    /// their kinds, tinted as added if `added`.
    fn line(&mut self, i: usize, mark: &str, added: Option<Kind>) {
        let start = self.new.starts[i];
        self.mark(mark, start, added);
        let line = self.new.lines[i];
        let content = line.strip_suffix('\n').unwrap_or(line);
        let tint = added.map(|_| self.tint(Tint::Added));
        let mut at = start;
        for c in content.chars() {
            self.push(c, at, self.new.kind(at), tint);
            at += 1;
        }
        // Its line break, or for a last line without one, one from its end.
        self.push('\n', at, None, None);
    }

    /// The file's line `k`, which the buffer doesn't have, before the
    /// buffer's line `before`: all from the character before.
    fn removed(&mut self, k: usize, before: usize) {
        let from = self.new.starts[before].saturating_sub(1);
        let (mark, kind) = self.only(false);
        self.mark(mark, from + 1, Some(kind));
        let line = self.old.lines[k];
        let chars = line.strip_suffix('\n').unwrap_or(line).chars();
        let tint = self.tint(Tint::Removed);
        for (at, c) in (self.old.starts[k]..).zip(chars) {
            self.push(c, from, self.old.kind(at), Some(tint));
        }
        self.push('\n', from, None, None);
    }

    /// Side by side, the file's line `k`, taken out where the buffer's line
    /// `i` is put in: each character from the one beside it, so that the
    /// two sides stay level, line by line, as the cursor goes down them
    /// (they all came from before the first, so the file's side slid down
    /// as the cursor went, the user's, 2026-12-30).
    fn removed_beside(&mut self, k: usize, i: usize) {
        let (beside, start) = (self.new.lines[i], self.new.starts[i]);
        let end = start + beside.strip_suffix('\n').unwrap_or(beside).chars().count();
        let line = self.old.lines[k];
        let chars = line.strip_suffix('\n').unwrap_or(line).chars();
        let tint = self.tint(Tint::Removed);
        for ((at, c), from) in (self.old.starts[k]..).zip(chars).zip(start..) {
            self.push(c, from.min(end), self.old.kind(at), Some(tint));
        }
        self.push('\n', end, None, None);
    }

    /// A run of the file's lines `old` replaced by the buffer's `new`.
    fn changes(&mut self, old: Range<usize>, new: Range<usize>) {
        let (diff, buffer) = (self.source.len(), self.new.starts[new.start]);
        self.write_changes(old.clone(), new.clone());
        let tint = match (old.is_empty(), new.is_empty()) {
            (true, _) => self.tint(Tint::Added),
            (_, true) => self.tint(Tint::Removed),
            _ => Tint::Changed,
        };
        self.hunks.push(Hunk {
            diff: diff..self.source.len(),
            buffer: buffer..self.new.starts[new.end],
            tint,
        });
    }

    /// Writes them, as `changes` notes them.
    fn write_changes(&mut self, old: Range<usize>, new: Range<usize>) {
        let pairs = if old.len() * new.len() <= MOST_PAIRS {
            self.pairs(old.clone(), new.clone())
        } else {
            Vec::new()
        };
        // Before each, and after the last, those taken out, then those put
        // in.
        let (mut o, mut n) = (old.start, new.start);
        let ends = pairs.iter().map(|&(k, j)| (k, j, true));
        for (k, j, paired) in ends.chain([(old.end, new.end, false)]) {
            // Flipped, inline, the buffer's first, those taken out after
            // them, from the end of them.
            if self.flip && !self.split {
                for i in n..j {
                    self.added(i);
                }
                for line in o..k {
                    self.removed(line, j);
                }
                if paired {
                    self.changed(k, j);
                }
                (o, n) = (k + 1, j + 1);
                continue;
            }
            for (t, line) in (o..k).enumerate() {
                match n + t {
                    i if self.split && i < j => self.removed_beside(line, i),
                    // Those left over after the last put in, side by side.
                    _ if self.split => self.removed(line, j),
                    _ => self.removed(line, n),
                }
            }
            for i in n..j {
                self.added(i);
            }
            if paired {
                self.changed(k, j);
            }
            (o, n) = (k + 1, j + 1);
        }
    }

    /// The lines alike, old with new, in order: as many as can be, and of
    /// those, the pairs nearest level with each other, as far into the run
    /// on each side (the user's, 2026-12-30: each new line took the first
    /// old one alike, so in a list of lines much alike, `Ctrl+Alt+0` took
    /// `Ctrl+Alt+1`'s, the rest following it, out of line).
    fn pairs(&self, old: Range<usize>, new: Range<usize>) -> Vec<(usize, usize)> {
        let (m, n) = (old.len(), new.len());
        let like: Vec<Vec<bool>> = (old.clone())
            .map(|k| {
                let line = self.old.lines[k];
                (new.clone())
                    .map(|j| alike(line, self.new.lines[j]))
                    .collect()
            })
            .collect();
        // The best for what's left from (a, b): a pair counts most, less
        // how far it is from level.
        const PAIR: i64 = 1 << 32;
        let mut best = vec![vec![0i64; n + 1]; m + 1];
        for a in (0..m).rev() {
            for b in (0..n).rev() {
                let skip = best[a + 1][b].max(best[a][b + 1]);
                best[a][b] = match like[a][b] {
                    true => skip.max(PAIR - a.abs_diff(b) as i64 + best[a + 1][b + 1]),
                    false => skip,
                };
            }
        }
        let (mut a, mut b, mut pairs) = (0, 0, Vec::new());
        while a < m && b < n {
            if like[a][b] && best[a][b] == PAIR - a.abs_diff(b) as i64 + best[a + 1][b + 1] {
                pairs.push((old.start + a, new.start + b));
                (a, b) = (a + 1, b + 1);
            } else if best[a][b] == best[a + 1][b] {
                a += 1;
            } else {
                b += 1;
            }
        }
        pairs
    }

    /// The file's line `k` changed into the buffer's line `j`: the words
    /// taken out struck through where they were, those put in marked.
    fn changed(&mut self, k: usize, j: usize) {
        let start = self.new.starts[j];
        self.mark("~ ", start, Some(Kind::Changed));
        let strip = |l: &'_ str| l.strip_suffix('\n').unwrap_or(l).to_string();
        let (old, new) = (strip(self.old.lines[k]), strip(self.new.lines[j]));
        let (a, b) = (pieces(&old), pieces(&new));
        // Where each piece starts, in the file and in the buffer.
        let starts = |pieces: &[&str], from: usize| {
            let mut at = vec![from];
            for p in pieces {
                at.push(at[at.len() - 1] + p.chars().count());
            }
            at
        };
        let (old_at, new_at) = (starts(&a, self.old.starts[k]), starts(&b, start));
        for op in capture_diff_slices(Algorithm::Myers, &a, &b) {
            let (o, n) = (op.old_range(), op.new_range());
            let (taken, put) = match op {
                DiffOp::Equal { .. } => (false, false),
                DiffOp::Delete { .. } => (true, false),
                DiffOp::Insert { .. } => (false, true),
                DiffOp::Replace { .. } => (true, true),
            };
            // Flipped, inline: the buffer's words struck through, and the
            // file's after them, put in.
            let flipped = self.flip && !self.split;
            if taken && !flipped {
                // Taken out: from the character before; side by side, only
                // tinted, as nothing put in is beside it.
                let from = new_at[n.start].saturating_sub(1);
                let tint = if self.split {
                    self.tint(Tint::Removed)
                } else {
                    Tint::Deleted
                };
                let chars = a[o.clone()].iter().flat_map(|p| p.chars());
                for (at, c) in (old_at[o.start]..).zip(chars) {
                    self.push(c, from, self.old.kind(at), Some(tint));
                }
            }
            if self.split && put {
                self.note_put_in(new_at[n.start]..new_at[n.end]);
            } else if self.split && !taken {
                // The same: the file's, from the buffer's.
                let chars = a[o.clone()].iter().flat_map(|p| p.chars());
                let olds = old_at[o.start]..;
                for ((at, old), c) in (new_at[n.start]..).zip(olds).zip(chars) {
                    self.push(c, at, self.old.kind(old), None);
                }
            } else if !taken || put {
                let tint = put.then_some(if flipped { Tint::Deleted } else { Tint::Added });
                let chars = b[n.clone()].iter().flat_map(|p| p.chars());
                for (at, c) in (new_at[n.start]..).zip(chars) {
                    self.push(c, at, self.new.kind(at), tint);
                }
            }
            if taken && flipped {
                let from = new_at[n.end].saturating_sub(1);
                let chars = a[o.clone()].iter().flat_map(|p| p.chars());
                for (at, c) in (old_at[o.start]..).zip(chars) {
                    self.push(c, from, self.old.kind(at), Some(Tint::Added));
                }
            }
        }
        self.push('\n', new_at[b.len()], None, None);
    }

    fn finish(self) -> (Layout, Vec<(Range<usize>, Tint)>) {
        let layout = Layout {
            text: self.text,
            styles: runs(&self.kinds),
            source: self.source,
            tints: runs(&self.tints),
            hunks: self.hunks,
        };
        (layout, self.put_in)
    }
}

/// Each run of the same thing, as ranges of characters.
fn runs<T: Copy + PartialEq>(each: &[Option<T>]) -> Vec<(Range<usize>, T)> {
    let mut out: Vec<(Range<usize>, T)> = Vec::new();
    for (i, x) in each.iter().enumerate() {
        let Some(x) = *x else { continue };
        match out.last_mut() {
            Some((r, y)) if r.end == i && *y == x => r.end = i + 1,
            _ => out.push((i..i + 1, x)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// With no kinds.
    fn plain(base: &str, text: &str) -> Layout {
        layout(base, text, &Vec::new(), &Vec::new(), false)
    }

    /// Each run of `of`, with the text it's over.
    fn over<T: Copy>(l: &Layout, of: &[(Range<usize>, T)]) -> Vec<(String, T)> {
        (of.iter())
            .map(|(r, k)| (l.text.chars().skip(r.start).take(r.len()).collect(), *k))
            .collect()
    }

    #[test]
    fn marks_each_line_and_puts_back_those_taken_out() {
        let l = plain("one\ntwo\nthree\n", "one\n2\nthree\nfour\n");
        assert_eq!(l.text, "  one\n- two\n+ 2\n  three\n+ four\n");
        assert_eq!(
            over(&l, &l.styles),
            [
                ("- ".into(), Kind::Removed),
                ("+ ".into(), Kind::Added),
                ("+ ".into(), Kind::Added)
            ]
        );
        assert_eq!(
            over(&l, &l.tints),
            [
                ("two".into(), Tint::Removed),
                ("2".into(), Tint::Added),
                ("four".into(), Tint::Added)
            ]
        );
        // "2" is from the buffer's 5th character, its marks and "- two"
        // from the line break before it.
        let at = |s: &str| l.text.find(s).unwrap();
        assert_eq!(l.source[at("2\n")], 4);
        assert_eq!(l.source[at("+ 2")], 3);
        assert_eq!(l.source[at("- two")], 3);
        assert_eq!(l.source.len(), l.text.chars().count());
    }

    /// Flipped, from the buffer to the file: the buffer's lines `- ` and
    /// red, first in a run, the file's `+ ` and green, each character still
    /// from where it is in the buffer, in order; words the other way about
    /// too; side by side, the tints swapped (the user's, 2026-12-30).
    #[test]
    fn flipped_reads_from_the_buffer_to_the_file() {
        let l = layout(
            "one\ntwo\nthree\n",
            "one\n2\nthree\nfour\n",
            &Vec::new(),
            &Vec::new(),
            true,
        );
        assert_eq!(l.text, "  one\n- 2\n+ two\n  three\n- four\n");
        assert_eq!(
            over(&l, &l.tints),
            [
                ("2".into(), Tint::Removed),
                ("two".into(), Tint::Added),
                ("four".into(), Tint::Removed)
            ]
        );
        assert!(l.source.windows(2).all(|w| w[0] <= w[1]), "{:?}", l.source);
        let marks: Vec<Tint> = l.hunks.iter().map(|h| h.tint).collect();
        assert_eq!(marks, [Tint::Changed, Tint::Removed]);
        // A line changed: the buffer's words struck through, then the file's.
        let l = layout(
            "fn main old\n",
            "fn main new\n",
            &Vec::new(),
            &Vec::new(),
            true,
        );
        assert_eq!(l.text, "~ fn main newold\n");
        assert_eq!(
            over(&l, &l.tints),
            [("new".into(), Tint::Deleted), ("old".into(), Tint::Added)]
        );
        assert!(l.source.windows(2).all(|w| w[0] <= w[1]), "{:?}", l.source);
        // Side by side: the file's taken out green, the buffer's put in red.
        let (l, put_in) = side_by_side("one\ngone\n", "one\nnew\n", &Vec::new(), &Vec::new(), true);
        assert_eq!(over(&l, &l.tints), [("gone".into(), Tint::Added)]);
        assert_eq!(put_in, [(4..7, Tint::Removed)]);
    }

    #[test]
    fn a_line_mostly_alike_shows_once_with_its_changes() {
        let l = plain("let x = 45;\nend\n", "let x = 12;\nend\n");
        assert_eq!(l.text, "~ let x = 4512;\n  end\n");
        assert_eq!(over(&l, &l.styles), [("~ ".into(), Kind::Changed)]);
        assert_eq!(
            over(&l, &l.tints),
            [("45".into(), Tint::Deleted), ("12".into(), Tint::Added)]
        );
        // What's taken out is from the character before; what's put in,
        // from itself.
        let at = |s: &str| l.text.find(s).unwrap();
        assert_eq!(l.source[at("45")], 7);
        assert_eq!(l.source[at("12")], 8);
        assert_eq!(l.source[at(";")], 10);
        assert_eq!(l.source.len(), l.text.chars().count());
    }

    #[test]
    fn each_side_keeps_its_kinds() {
        // "fn" a keyword in both; "old" a string in the file, "new" a
        // number in the buffer.
        let base_kinds = vec![(0..2, Kind::Keyword), (8..11, Kind::String)];
        let kinds = vec![(0..2, Kind::Keyword), (8..11, Kind::Number)];
        let l = layout("fn main old\n", "fn main new\n", &base_kinds, &kinds, false);
        assert_eq!(l.text, "~ fn main oldnew\n");
        assert_eq!(
            over(&l, &l.styles),
            [
                ("~ ".into(), Kind::Changed),
                ("fn".into(), Kind::Keyword),
                ("old".into(), Kind::String),
                ("new".into(), Kind::Number)
            ]
        );
        let l = layout("fn main old\n", "", &base_kinds, &Vec::new(), false);
        assert_eq!(over(&l, &l.styles)[1], ("fn".into(), Kind::Keyword));
    }

    #[test]
    fn side_by_side_the_file_as_it_was_and_where_the_buffer_puts_in() {
        let (l, put_in) = side_by_side(
            "one\nlet x = 45;\ngone\nend\n",
            "one\nlet x = 12;\nend\nnew\n",
            &Vec::new(),
            &Vec::new(),
            false,
        );
        assert_eq!(l.text, "one\nlet x = 45;\ngone\nend\n");
        assert_eq!(
            over(&l, &l.tints),
            [("45".into(), Tint::Removed), ("gone".into(), Tint::Removed)]
        );
        // In the buffer: "12", and the line "new".
        let text = "one\nlet x = 12;\nend\nnew\n";
        let put: Vec<&str> = (put_in.iter()).map(|(r, _)| &text[r.clone()]).collect();
        assert_eq!(put, ["12", "new"]);
        // Each character from where it went in the buffer: the same from
        // themselves, those taken out from the character before.
        let at = |s: &str| l.text.find(s).unwrap();
        assert_eq!(l.source[at("let")], 4);
        assert_eq!(l.source[at(";")], 14);
        assert_eq!(l.source[at("45")], 11);
        assert_eq!(l.source[at("gone")], 15);
        assert_eq!(l.source[at("end")], 16);
        assert_eq!(l.source.len(), l.text.chars().count());
    }

    /// Side by side, lines taken out where others are put in, not alike:
    /// each from the line beside it, so the sides stay level line by line
    /// as the cursor goes down them, those left over from the end of the
    /// last (the user's, 2026-12-30: all from before the first, the file's
    /// side slid down as the cursor went).
    #[test]
    fn side_by_side_lines_replaced_stay_level() {
        let text = "same
ab
cdef
end
";
        let (l, _) = side_by_side(
            "same
wxyz
q
left over
end
",
            text,
            &Vec::new(),
            &Vec::new(),
            false,
        );
        let at = |s: &str| l.text.find(s).unwrap();
        let (ab, cdef) = (text.find("ab").unwrap(), text.find("cdef").unwrap());
        // "wxyz" beside "ab": its first two from it, the rest from its end.
        assert_eq!(l.source[at("wxyz")], ab);
        assert_eq!(l.source[at("wxyz") + 1], ab + 1);
        assert_eq!(l.source[at("wxyz") + 3], ab + 2);
        assert_eq!(l.source[at("q")], cdef);
        // Left over: from the end of the last put in, before "end".
        assert_eq!(l.source[at("left over")], cdef + 4);
        assert_eq!(l.source[at("end")], cdef + 5);
        // In order, for following the cursor.
        assert!(l.source.windows(2).all(|w| w[0] <= w[1]), "{:?}", l.source);
    }

    /// In a list of lines much alike, those alike pair level with each
    /// other, not each with the first alike left (the user's, 2026-12-30:
    /// `Ctrl+Alt+0`'s took `Ctrl+Alt+1`'s, all after it out of line).
    #[test]
    fn alike_lines_pair_level() {
        let old = "| Ctrl+Alt+1 | works |\n| Ctrl+Alt+2 | works |\n| Ctrl+Alt+0 | works |\n";
        let new = "| Ctrl+Alt+1 | arrives as Alt+1 | Char('1') with Alt |\n\
            | Ctrl+Alt+2 | arrives as Alt+2 | Char('2') with Alt |\n| Ctrl+Alt+0 | fails |\n";
        assert!(alike("| Ctrl+Alt+0 | fails |", "| Ctrl+Alt+1 | works |"));
        assert_eq!(
            plain(old, new).text,
            "- | Ctrl+Alt+1 | works |\n- | Ctrl+Alt+2 | works |\n\
             + | Ctrl+Alt+1 | arrives as Alt+1 | Char('1') with Alt |\n\
             + | Ctrl+Alt+2 | arrives as Alt+2 | Char('2') with Alt |\n\
             ~ | Ctrl+Alt+0 | worksfails |\n"
        );
    }

    #[test]
    fn lines_are_paired_with_the_first_alike_the_others_taken_out() {
        let l = plain(
            "gone entirely\nfn main() {\n",
            "fn main(args) {\nnew line here\n",
        );
        assert_eq!(
            l.text,
            "- gone entirely\n~ fn main(args) {\n+ new line here\n"
        );
        // Nothing alike: taken out and put in.
        assert_eq!(plain("abc\n", "xyz\n").text, "- abc\n+ xyz\n");
        assert!(alike("a b c d", "a b c e"));
        assert!(!alike("a b c d", "w x y d"));
    }

    #[test]
    fn a_last_line_without_a_line_break_and_an_empty_buffer() {
        let l = plain("a\n", "a\nb");
        assert_eq!(l.text, "  a\n+ b\n");
        assert_eq!(l.source.last(), Some(&3));
        assert_eq!(plain("gone\n", "").text, "- gone\n");
        assert_eq!(plain("", "").text, "");
    }
}
