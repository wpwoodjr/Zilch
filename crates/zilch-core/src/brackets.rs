//! New (the original had none): `goto_matching_bracket` goes from a bracket
//! to the one that matches it, or from inside brackets to the one that
//! closes them, as VS Code's Go to Bracket does; `select_to_matching_bracket`
//! selects the same way, both brackets included. The pairs are the
//! language's (`%brackets`, else `()[]{}`). Brackets in strings and comments,
//! as the language's highlighter sees them, are passed over; one in a string
//! or comment matches only within it.

use crate::commands::{CommandError, CommandResult};
use crate::editor::Editor;
use crate::screen::Kind;
use std::ops::Range;

/// Lines looked at together, with their kinds.
const BLOCK: usize = 256;

/// Which pair a character is in, and whether it opens it.
pub(crate) fn pair_of(pairs: &[(char, char)], c: char) -> Option<(usize, bool)> {
    pairs
        .iter()
        .enumerate()
        .find_map(|(i, &(open, close))| match c {
            _ if c == open => Some((i, true)),
            _ if c == close => Some((i, false)),
            _ => None,
        })
}

impl Editor {
    /// The parts of `range` that are strings or comments, in order.
    fn strings_and_comments(&self, range: Range<usize>) -> Vec<Range<usize>> {
        let buffer = &self.buffers[self.buffer_id()];
        let Some(h) = &buffer.highlighter else {
            return Vec::new();
        };
        let kinds = h.borrow_mut().kinds(&buffer.text, range);
        kinds
            .into_iter()
            .filter(|(_, k)| matches!(k, Kind::String | Kind::Comment))
            .map(|(r, _)| r)
            .collect()
    }

    /// The string or comment `pos` is in, if it's in one.
    pub(crate) fn string_or_comment_at(&self, pos: usize) -> Option<Range<usize>> {
        let all = self.strings_and_comments(pos..pos + 1);
        all.into_iter().find(|r| r.contains(&pos))
    }

    /// Calls `f` with each character from `from` (included) to the end, or
    /// back to the start, passing over strings and comments if `skip`,
    /// until it returns something.
    fn walk<R>(
        &self,
        from: usize,
        forward: bool,
        skip: bool,
        mut f: impl FnMut(usize, char) -> Option<R>,
    ) -> Option<R> {
        let text = self.text();
        let len = text.len();
        if from >= len {
            return None;
        }
        let mut line = text.line_of(from);
        loop {
            let range = if forward {
                let end = text.line_start(line + BLOCK).min(len);
                from.max(text.line_start(line))..end
            } else {
                let start = text.line_start(line.saturating_sub(BLOCK - 1));
                start..text.line_start(line + 1).min(from + 1)
            };
            let skips = match skip {
                true => self.strings_and_comments(range.clone()),
                false => Vec::new(),
            };
            let skipped = |pos: usize| {
                let i = skips.partition_point(|r| r.end <= pos);
                skips.get(i).is_some_and(|r| r.start <= pos)
            };
            let chars: Vec<char> = text.slice_string(range.clone()).chars().collect();
            let mut each = |i: usize| {
                let pos = range.start + i;
                match skipped(pos) {
                    true => None,
                    false => f(pos, chars[i]),
                }
            };
            let found = match forward {
                true => (0..chars.len()).find_map(&mut each),
                false => (0..chars.len()).rev().find_map(&mut each),
            };
            if found.is_some() {
                return found;
            }
            if forward {
                line += BLOCK;
                if text.line_start(line) >= len {
                    return None;
                }
            } else {
                if range.start == 0 {
                    return None;
                }
                line = text.line_of(range.start - 1);
            }
        }
    }

    /// The bracket that matches the one at `at`.
    pub(crate) fn match_of(&self, at: usize) -> Option<usize> {
        let pairs = &self.language().brackets;
        let (pair, opens) = pair_of(pairs, self.text().char_at(at)?)?;
        let (open, close) = pairs[pair];
        // In a string or comment, only within it; else passing over them.
        let within = self.string_or_comment_at(at);
        let skip = within.is_none();
        let mut depth = 0usize;
        // Some(None) stops: the string or comment ends.
        let mut step = |pos: usize, c: char| {
            if within.as_ref().is_some_and(|r| !r.contains(&pos)) {
                return Some(None);
            }
            if c == open || c == close {
                if (c == open) == opens {
                    depth += 1;
                } else if depth == 0 {
                    return Some(Some(pos));
                } else {
                    depth -= 1;
                }
            }
            None
        };
        let found = match opens {
            true => self.walk(at + 1, true, skip, &mut step),
            false => at
                .checked_sub(1)
                .and_then(|from| self.walk(from, false, skip, &mut step)),
        };
        found.flatten()
    }

    /// The bracket at the cursor, else the one just before it.
    fn bracket_at_cursor(&self) -> Option<usize> {
        let pairs = &self.language().brackets;
        let dot = self.dot();
        let is = |pos: usize| {
            self.text()
                .char_at(pos)
                .is_some_and(|c| pair_of(pairs, c).is_some())
        };
        match is(dot) {
            true => Some(dot),
            false => dot.checked_sub(1).filter(|&p| is(p)),
        }
    }

    /// The bracket that opens what the cursor is inside.
    fn enclosing_open(&self) -> Option<usize> {
        let pairs = self.language().brackets.clone();
        let mut closed = vec![0usize; pairs.len()];
        let from = self.dot().checked_sub(1)?;
        self.walk(from, false, true, |pos, c| {
            let (pair, opens) = pair_of(&pairs, c)?;
            match (opens, closed[pair]) {
                (true, 0) => Some(pos),
                (true, _) => {
                    closed[pair] -= 1;
                    None
                }
                (false, _) => {
                    closed[pair] += 1;
                    None
                }
            }
        })
    }

    /// The brackets in `range`, passing over strings and comments, with
    /// whether each opens.
    fn brackets_in(&self, range: Range<usize>) -> Vec<(usize, bool)> {
        let pairs = &self.language().brackets;
        let skips = self.strings_and_comments(range.clone());
        let text = self.text().slice_string(range.clone());
        let at = text.chars().enumerate().map(|(i, c)| (range.start + i, c));
        at.filter(|(pos, _)| !skips.iter().any(|r| r.contains(pos)))
            .filter_map(|(pos, c)| Some((pos, pair_of(pairs, c)?.1)))
            .collect()
    }

    /// The whole lines a block from `open` to `close` is on: back through
    /// a bracket its first line closes (a signature over several lines,
    /// `) -> R {`), on through one its last line opens (`} else {`).
    fn whole_lines(&self, open: usize, close: usize) -> (usize, usize) {
        let text = self.text();
        let mut start = open;
        let start = loop {
            let line = text.line_start(text.line_of(start));
            let closes = self.brackets_in(line..start).into_iter();
            let earlier = closes
                .filter(|&(_, opens)| !opens)
                .filter_map(|(pos, _)| self.match_of(pos))
                .filter(|&m| m < line)
                .min();
            match earlier {
                Some(m) => start = m,
                None => break line,
            }
        };
        let mut end = close;
        let end = loop {
            let after = text.line_start(text.line_of(end) + 1).min(text.len());
            let opens = self.brackets_in(end + 1..after).into_iter();
            let later = opens
                .filter(|&(_, opens)| opens)
                .filter_map(|(pos, _)| self.match_of(pos))
                .filter(|&m| m >= after)
                .max();
            match later {
                Some(m) => end = m,
                None => break after,
            }
        };
        (start, end)
    }

    /// The selection, if it's a bracket, its match and what's between.
    fn selected_block(&self) -> Option<(usize, usize)> {
        let (anchor, head) = self.selection_ends()?;
        let (start, end) = (anchor.min(head), anchor.max(head));
        let pairs = &self.language().brackets;
        let (_, opens) = pair_of(pairs, self.text().char_at(start)?)?;
        (opens && self.match_of(start) == Some(end - 1)).then_some((start, end - 1))
    }

    /// From the bracket at the cursor to its match, or from the bracket
    /// that opens what the cursor is in to the one that closes it.
    fn bracket_and_match(&self) -> Result<(usize, usize), CommandError> {
        if let Some(at) = self.bracket_at_cursor() {
            let m = self
                .match_of(at)
                .ok_or_else(|| CommandError::msg("Nothing matches this bracket."))?;
            return Ok((at, m));
        }
        let open = self
            .enclosing_open()
            .ok_or_else(|| CommandError::msg("Not inside brackets."))?;
        let close = self
            .match_of(open)
            .ok_or_else(|| CommandError::msg("Nothing closes these brackets."))?;
        Ok((open, close))
    }
}

/// `goto_matching_bracket`: to the bracket that matches the one at the
/// cursor (or just before it), or else to the bracket that closes what the
/// cursor is in.
/// With a selection, it takes in both brackets and the cursor is at the
/// end it went to: after Alt+], the other end (the user's idea).
pub(crate) fn goto_matching_bracket(e: &mut Editor) -> CommandResult {
    let (from, to) = e.bracket_and_match()?;
    match e.selection(e.current) {
        Some((start, end)) => {
            let low = start.min(from.min(to));
            let high = end.max(from.max(to) + 1);
            match to > from {
                true => e.select_ends(low, high),
                false => e.select_ends(high, low),
            }
        }
        None => e.set_dot(to),
    }
    Ok(())
}

/// `select_to_matching_bracket`: selects from the bracket to its match, or
/// the brackets the cursor is in and what's between them. With those
/// selected, the whole lines they're on. The cursor is at the start either
/// way (the user's choice).
pub(crate) fn select_to_matching_bracket(e: &mut Editor) -> CommandResult {
    // Again: the whole lines, to act on a whole function, say.
    let (start, end) = match e.selected_block() {
        Some((open, close)) => e.whole_lines(open, close),
        None => {
            let (from, to) = e.bracket_and_match()?;
            (from.min(to), from.max(to) + 1)
        }
    };
    e.select_ends(end, start);
    Ok(())
}
