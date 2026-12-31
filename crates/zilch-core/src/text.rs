//! Text storage: a rope with character-indexed positions (plan section 3.4).
//!
//! Only this module touches `ropey`, so the storage can change later (for
//! example to byte indices) without affecting the rest of the editor.
//! Positions run from 0 to `len()` inclusive; `len()` is the end of the text.

use regex_automata::Input;
use regex_automata::meta::Regex;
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

    /// Its size in UTF-8 bytes, as a file.
    pub fn len_bytes(&self) -> usize {
        self.rope.len_bytes()
    }

    /// The text whole, for searching with a regular expression, which
    /// needs one string: copied each time, about a millisecond per 10 MB,
    /// against a search's tens.
    pub fn haystack(&self) -> Haystack<'_> {
        Haystack {
            text: self,
            s: self.rope.to_string(),
            base: (0, 0),
        }
    }

    /// The text from `from` to `until` only, for a search of a little of a
    /// big text, such as what a window shows; places are still the text's.
    pub fn haystack_of(&self, from: usize, until: usize) -> Haystack<'_> {
        let (from, until) = (from.min(self.len()), until.min(self.len()));
        let from = from.min(until);
        Haystack {
            text: self,
            s: self.rope.slice(from..until).to_string(),
            base: (from, self.rope.char_to_byte(from)),
        }
    }

    /// Line `line` as string chunks, its newline too.
    pub fn line_chunks(&self, line: usize) -> impl Iterator<Item = &str> {
        self.rope.line(line).chunks()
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

/// The text as one string, to search (`Text::haystack`). Places are in
/// characters, as everywhere else; a match is its start and end.
pub struct Haystack<'a> {
    text: &'a Text,
    s: String,
    /// Where the string starts in the text, in characters and bytes.
    base: (usize, usize),
}

impl Haystack<'_> {
    fn byte(&self, c: usize) -> usize {
        let c = c
            .clamp(self.base.0, self.base.0 + self.s.len())
            .min(self.text.len());
        (self.text.rope.char_to_byte(c) - self.base.1).min(self.s.len())
    }

    fn char(&self, b: usize) -> usize {
        self.text.rope.byte_to_char(b + self.base.1)
    }

    fn input(&self, from: usize, until: usize) -> Input<'_> {
        Input::new(&self.s).range(from..until)
    }

    /// Past the character at byte `b`.
    fn after(&self, b: usize) -> usize {
        b + self.s[b..].chars().next().map_or(1, char::len_utf8)
    }

    /// The first match starting at or after `from` and ending by `until`.
    /// What's outside still counts for `^`, `$` and `\b`.
    pub fn find(&self, re: &Regex, from: usize, until: usize) -> Option<(usize, usize)> {
        let (a, b) = (self.byte(from), self.byte(until));
        if a > b {
            return None;
        }
        let m = re.search(&self.input(a, b))?;
        Some((self.char(m.start()), self.char(m.end())))
    }

    /// The match starting last, at or after `low` and ending by `high`:
    /// looked for in growing pieces back from `high`, so a near one is
    /// found at once even in a big file.
    pub fn find_last(&self, re: &Regex, low: usize, high: usize) -> Option<(usize, usize)> {
        let (low, high) = (self.byte(low), self.byte(high));
        if low > high {
            return None;
        }
        let mut size = 4096;
        loop {
            let mut from = high.saturating_sub(size).max(low);
            while !self.s.is_char_boundary(from) {
                from -= 1;
            }
            let mut best = None;
            let mut p = from;
            while p <= high {
                let Some(m) = re.search(&self.input(p, high)) else {
                    break;
                };
                best = Some(m);
                if m.start() >= high {
                    break;
                }
                p = self.after(m.start());
            }
            if let Some(m) = best {
                return Some((self.char(m.start()), self.char(m.end())));
            }
            if from == low {
                return None;
            }
            size *= 8;
        }
    }

    /// The matches from `from` to `until` that don't overlap, in order; an
    /// empty one isn't followed by another in the same place.
    pub fn find_all<'b>(
        &'b self,
        re: &'b Regex,
        from: usize,
        until: usize,
    ) -> impl Iterator<Item = (usize, usize)> + 'b {
        let (mut p, end) = (self.byte(from), self.byte(until));
        std::iter::from_fn(move || {
            if p > end {
                return None;
            }
            let m = re.search(&self.input(p, end))?;
            p = if m.is_empty() {
                self.after(m.end())
            } else {
                m.end()
            };
            Some((self.char(m.start()), self.char(m.end())))
        })
    }

    /// `template` with the groups of the match from `start` to `end` put
    /// in, as the regex crate does: `$1`, `${1}`, `${name}`, `$0` for the
    /// whole match and `$$` for a `$`.
    pub fn interpolate(&self, re: &Regex, start: usize, end: usize, template: &str) -> String {
        let input = self
            .input(self.byte(start), self.byte(end))
            .anchored(regex_automata::Anchored::Yes);
        let mut caps = re.create_captures();
        re.search_captures(&input, &mut caps);
        let mut out = String::new();
        caps.interpolate_string_into(&self.s, template, &mut out);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A case-insensitive search for `pat`, as plain searches are.
    fn plain(pat: &str) -> Regex {
        Regex::builder()
            .syntax(regex_automata::util::syntax::Config::new().case_insensitive(true))
            .build(&regex::escape(pat))
            .unwrap()
    }

    /// Searching finds what trying each place in turn would: forward, back,
    /// and all of them, between any two places.
    #[test]
    fn searches_find_what_trying_each_place_would() {
        let lower = |c: char| c.to_lowercase().next().unwrap();
        let texts = ["", "a", "aaa", "abcabc", "xAbaB\nab", "ééé é", "a\nb\na"];
        let pats = ["a", "aa", "ab", "ba", "abc", "é", "é é", "\na", "zz"];
        for text in texts {
            let t = Text::new(text);
            let hay = t.haystack();
            let chars: Vec<char> = text.chars().collect();
            let n = chars.len();
            for pat in pats {
                let re = plain(pat);
                let p: Vec<char> = pat.chars().collect();
                let at = |s: usize| {
                    s + p.len() <= n && (0..p.len()).all(|i| lower(chars[s + i]) == p[i])
                };
                for low in 0..=n {
                    for high in low..=n {
                        let fits = |s: &usize| s + p.len() <= high && at(*s);
                        let first = (low..=high).find(fits).map(|s| (s, s + p.len()));
                        assert_eq!(
                            hay.find(&re, low, high),
                            first,
                            "{text:?} {pat:?} {low} {high}"
                        );
                        let last = (low..=high).rev().find(fits).map(|s| (s, s + p.len()));
                        assert_eq!(
                            hay.find_last(&re, low, high),
                            last,
                            "{text:?} {pat:?} {low} {high}"
                        );
                    }
                }
                let mut all = Vec::new();
                let mut s = 0;
                while s <= n {
                    if at(s) {
                        all.push((s, s + p.len()));
                        s += p.len();
                    } else {
                        s += 1;
                    }
                }
                assert_eq!(
                    hay.find_all(&re, 0, n).collect::<Vec<_>>(),
                    all,
                    "{text:?} {pat:?}"
                );
                // A piece of the text finds what the whole does there.
                for from in 0..=n {
                    for until in from..=n {
                        let piece = t.haystack_of(from, until);
                        assert_eq!(
                            piece.find_all(&re, from, until).collect::<Vec<_>>(),
                            hay.find_all(&re, from, until).collect::<Vec<_>>(),
                            "{text:?} {pat:?} {from} {until}"
                        );
                    }
                }
            }
        }
    }

    /// `^` and `\b` see the text outside where a search looks.
    #[test]
    fn a_search_sees_around_it() {
        let t = Text::new("ab ab\nab");
        let hay = t.haystack();
        let multi = regex_automata::util::syntax::Config::new().multi_line(true);
        let line_start = Regex::builder().syntax(multi).build("^ab").unwrap();
        assert_eq!(hay.find(&line_start, 1, 8), Some((6, 8)));
        let word = Regex::new(r"\bb").unwrap();
        assert_eq!(hay.find(&word, 1, 8), None);
        // Empty matches, one at each place.
        let empty = Regex::builder().syntax(multi).build("^").unwrap();
        assert_eq!(
            hay.find_all(&empty, 0, 8).collect::<Vec<_>>(),
            [(0, 0), (6, 6)]
        );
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
    fn groups_go_into_a_template() {
        let t = Text::new("é, key=value; x=1");
        let re = Regex::new(r"(?<k>\w+)=(\w+)").unwrap();
        let hay = t.haystack();
        let all: Vec<_> = hay.find_all(&re, 0, t.len()).collect();
        assert_eq!(all, [(3, 12), (14, 17)]);
        let (s, e) = all[0];
        assert_eq!(
            hay.interpolate(&re, s, e, "$2:${k} $$ [$0]"),
            "value:key $ [key=value]"
        );
        let (s, e) = all[1];
        assert_eq!(hay.interpolate(&re, s, e, "${2}0"), "10");
    }

    #[test]
    fn line_chars_skip_the_newline() {
        let t = Text::new("ab\ncd");
        assert_eq!(t.line_chars(0, 0).collect::<String>(), "ab");
        assert_eq!(t.line_chars(1, 1).collect::<String>(), "d");
    }
}
