//! Text storage: a rope with character-indexed positions (plan section 3.4).
//!
//! Only this module touches `ropey`, so the storage can change later (for
//! example to byte indices) without affecting the rest of the editor.
//! Positions run from 0 to `len()` inclusive; `len()` is the end of the text.

use ropey::str_utils::byte_to_char_idx;
use ropey::{Rope, RopeBuilder};
use std::ops::Range;
use unicode_segmentation::{GraphemeCursor, GraphemeIncomplete};

#[derive(Clone, Debug, Default)]
pub struct Text {
    rope: Rope,
}

impl Text {
    pub fn new(s: &str) -> Self {
        Text {
            rope: Rope::from_str(s),
        }
    }

    /// Length in characters.
    pub fn len(&self) -> usize {
        self.rope.len_chars()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn char_at(&self, pos: usize) -> Option<char> {
        (pos < self.len()).then(|| self.rope.char(pos))
    }

    /// Number of lines. Text ending in a newline has an empty last line.
    pub fn line_count(&self) -> usize {
        self.rope.len_lines()
    }

    /// The line containing `pos` (0-based).
    pub fn line_of(&self, pos: usize) -> usize {
        self.rope.char_to_line(pos.min(self.len()))
    }

    /// Position of the first character of `line`.
    pub fn line_start(&self, line: usize) -> usize {
        self.rope.line_to_char(line.min(self.line_count()))
    }

    /// Start of the line containing `pos` (the original's `find_bol`).
    pub fn bol(&self, pos: usize) -> usize {
        self.line_start(self.line_of(pos))
    }

    /// Position of the newline ending the line containing `pos`, or the end of
    /// the text on the last line (the original's `find_eol`).
    pub fn eol(&self, pos: usize) -> usize {
        let line = self.line_of(pos);
        if line + 1 < self.line_count() {
            self.line_start(line + 1) - 1
        } else {
            self.len()
        }
    }

    /// Characters of `line` without its newline, starting at character `from`
    /// within the line.
    pub fn line_chars(&self, line: usize, from: usize) -> impl Iterator<Item = char> + '_ {
        let start = self.line_start(line) + from;
        let end = self.eol(self.line_start(line)).max(start);
        self.rope.slice(start..end).chars()
    }

    pub fn slice_string(&self, range: Range<usize>) -> String {
        self.rope.slice(range).to_string()
    }

    pub fn insert(&mut self, pos: usize, s: &str) {
        self.rope.insert(pos, s);
    }

    pub fn remove(&mut self, range: Range<usize>) {
        self.rope.remove(range);
    }

    /// Replaces text in many places at once, in one pass. For each, in order:
    /// the characters to keep before it, how many to take out there, and
    /// what to put in their place.
    pub fn replace_places<'a>(&mut self, places: impl Iterator<Item = (usize, usize, &'a str)>) {
        let mut chunks = self.rope.chunks();
        let mut rest = "";
        // The next `n` characters, a piece at a time.
        let mut take = |mut n: usize, to: &mut dyn FnMut(&str)| {
            while n > 0 {
                if rest.is_empty() {
                    match chunks.next() {
                        Some(c) => rest = c,
                        None => return,
                    }
                    continue;
                }
                let (mut bytes, mut chars) = (rest.len(), 0);
                for (i, _) in rest.char_indices() {
                    if chars == n {
                        bytes = i;
                        break;
                    }
                    chars += 1;
                }
                let (piece, after) = rest.split_at(bytes);
                to(piece);
                rest = after;
                n -= chars;
            }
        };
        let mut new = RopeBuilder::new();
        for (keep, remove, insert) in places {
            take(keep, &mut |s| new.append(s));
            take(remove, &mut |_| {});
            new.append(insert);
        }
        take(usize::MAX, &mut |s| new.append(s));
        self.rope = new.finish();
    }

    /// The start of the grapheme cluster after the one at `pos`, so cursor
    /// movement never splits an accented letter or emoji.
    pub fn next_grapheme(&self, pos: usize) -> usize {
        let rope = &self.rope;
        if pos >= self.len() {
            return self.len();
        }
        let byte = rope.char_to_byte(pos);
        let (mut chunk, mut chunk_byte, mut chunk_char, _) = rope.chunk_at_byte(byte);
        let mut gc = GraphemeCursor::new(byte, rope.len_bytes(), true);
        loop {
            match gc.next_boundary(chunk, chunk_byte) {
                Ok(None) => return self.len(),
                Ok(Some(b)) => return chunk_char + byte_to_char_idx(chunk, b - chunk_byte),
                Err(GraphemeIncomplete::NextChunk) => {
                    chunk_byte += chunk.len();
                    (chunk, _, chunk_char, _) = rope.chunk_at_byte(chunk_byte);
                }
                Err(GraphemeIncomplete::PreContext(b)) => {
                    let ctx = rope.chunk_at_byte(b - 1).0;
                    gc.provide_context(ctx, b - ctx.len());
                }
                Err(_) => return pos + 1,
            }
        }
    }

    /// The start of the grapheme cluster before `pos`.
    pub fn prev_grapheme(&self, pos: usize) -> usize {
        let rope = &self.rope;
        let pos = pos.min(self.len());
        if pos == 0 {
            return 0;
        }
        let byte = rope.char_to_byte(pos);
        let (mut chunk, mut chunk_byte, mut chunk_char, _) = rope.chunk_at_byte(byte);
        let mut gc = GraphemeCursor::new(byte, rope.len_bytes(), true);
        loop {
            match gc.prev_boundary(chunk, chunk_byte) {
                Ok(None) => return 0,
                Ok(Some(b)) => return chunk_char + byte_to_char_idx(chunk, b - chunk_byte),
                Err(GraphemeIncomplete::PrevChunk) => {
                    (chunk, chunk_byte, chunk_char, _) = rope.chunk_at_byte(chunk_byte - 1);
                }
                Err(GraphemeIncomplete::PreContext(b)) => {
                    let ctx = rope.chunk_at_byte(b - 1).0;
                    gc.provide_context(ctx, b - ctx.len());
                }
                Err(_) => return pos - 1,
            }
        }
    }

    /// The first match of `pat` starting at or after `from`. `fold` maps
    /// each character of the text before comparing.
    pub fn find_forward(&self, pat: &[char], from: usize, fold: fn(char) -> char) -> Option<usize> {
        self.matches(pat, from, fold).next()
    }

    /// The matches of `pat` from `from` on that don't overlap, in order.
    pub fn matches<'a>(
        &'a self,
        pat: &'a [char],
        from: usize,
        fold: fn(char) -> char,
    ) -> impl Iterator<Item = usize> + 'a {
        let mut at = from.min(self.len());
        let mut chars = self.rope.chars_at(at);
        std::iter::from_fn(move || {
            let (&first, others) = pat.split_first()?;
            loop {
                let c = chars.next()?;
                let start = at;
                at += 1;
                if fold(c) != first {
                    continue;
                }
                let mut ahead = chars.clone();
                if others.iter().all(|&p| ahead.next().map(fold) == Some(p)) {
                    chars = ahead;
                    at += others.len();
                    return Some(start);
                }
            }
        })
    }

    /// The last match of `pat` starting at or before `last`.
    pub fn find_backward(
        &self,
        pat: &[char],
        last: usize,
        fold: fn(char) -> char,
    ) -> Option<usize> {
        let len = self.len();
        if pat.is_empty() || pat.len() > len {
            return None;
        }
        let last = last.min(len - pat.len());
        // Walking back once from the end of a match starting at `last`, as
        // `matches` walks forward: not seeking to each place again.
        let (&final_char, before) = pat.split_last()?;
        let mut end = last + pat.len();
        let mut chars = self.rope.chars_at(end).reversed();
        while end >= pat.len() {
            let c = chars.next()?;
            end -= 1;
            if fold(c) != final_char {
                continue;
            }
            let mut behind = chars.clone();
            if before
                .iter()
                .rev()
                .all(|&p| behind.next().map(fold) == Some(p))
            {
                return Some(end + 1 - pat.len());
            }
        }
        None
    }

    /// The text as string chunks, in order, for writing out.
    pub fn chunks(&self) -> impl Iterator<Item = &str> {
        self.rope.chunks()
    }
}

impl std::fmt::Display for Text {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for chunk in self.chunks() {
            f.write_str(chunk)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Searching backward finds what trying each place in turn would.
    #[test]
    fn find_backward_finds_the_last_match() {
        let lower = |c: char| c.to_ascii_lowercase();
        let texts = ["", "a", "aaa", "abcabc", "xAbaB\nab", "ééé é", "a\nb\na"];
        let pats = ["a", "aa", "ab", "ba", "abc", "é", "é é", "\na", "zz"];
        for text in texts {
            let t = Text::new(text);
            let chars: Vec<char> = text.chars().collect();
            for pat in pats {
                let pat: Vec<char> = pat.chars().collect();
                for last in 0..=chars.len() + 1 {
                    let want = (0..=last.min(chars.len()))
                        .rev()
                        .filter(|&s| s + pat.len() <= chars.len())
                        .find(|&s| (0..pat.len()).all(|i| lower(chars[s + i]) == pat[i]));
                    let got = t.find_backward(&pat, last, lower);
                    assert_eq!(got, want, "{text:?} {pat:?} {last}");
                }
            }
        }
    }

    #[test]
    fn lines_break_only_at_lf() {
        let t = Text::new("one\rstill one\u{85}\u{0C}\ntwo\n");
        assert_eq!(t.line_count(), 3);
        assert_eq!(t.line_of(5), 0);
    }

    #[test]
    fn bol_and_eol() {
        let t = Text::new("ab\ncd\n");
        assert_eq!((t.bol(4), t.eol(4)), (3, 5));
        assert_eq!((t.bol(0), t.eol(0)), (0, 2));
        // The empty last line after the final newline.
        assert_eq!((t.bol(6), t.eol(6)), (6, 6));
        let t = Text::new("no newline");
        assert_eq!(t.eol(3), 10);
    }

    #[test]
    fn graphemes() {
        // "e" + combining acute, then a flag (two regional indicators).
        let t = Text::new("ae\u{301}\u{1F1EC}\u{1F1E7}z");
        assert_eq!(t.next_grapheme(1), 3);
        assert_eq!(t.next_grapheme(3), 5);
        assert_eq!(t.prev_grapheme(5), 3);
        assert_eq!(t.prev_grapheme(3), 1);
        assert_eq!(t.next_grapheme(6), 6);
        assert_eq!(t.prev_grapheme(0), 0);
    }

    #[test]
    fn places_are_replaced_across_chunks() {
        // Long enough for many chunks, with characters of several lengths.
        let line = "añb 文c 🙂 d\n";
        let mut t = Text::new(&line.repeat(3000));
        let n = line.chars().count();
        let places = (0..3000).map(|i| (if i == 0 { 4 } else { n - 2 }, 2, "<>!"));
        t.replace_places(places);
        assert_eq!(t.to_string(), "añb <>! 🙂 d\n".repeat(3000));
        t.replace_places(std::iter::empty());
        assert_eq!(t.line_count(), 3001);
    }

    #[test]
    fn line_chars_skip_the_newline() {
        let t = Text::new("ab\ncd");
        assert_eq!(t.line_chars(0, 0).collect::<String>(), "ab");
        assert_eq!(t.line_chars(1, 1).collect::<String>(), "d");
    }
}
