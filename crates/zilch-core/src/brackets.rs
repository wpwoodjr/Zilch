//! New (the original had none): `goto_opening_bracket` and
//! `goto_closing_bracket` go to the brackets around the cursor, further out
//! each time; from a bracket of the other kind, they select to its match,
//! and with a selection they widen it, to its whole lines, then the
//! brackets around. The pairs are the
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

    /// The bracket that opens (`forward` false) or closes what `from` is
    /// in, looking from it (included); each pair's counted apart.
    fn enclosing(&self, from: usize, forward: bool) -> Option<usize> {
        let pairs = self.language().brackets.clone();
        let mut nested = vec![0usize; pairs.len()];
        self.walk(from, forward, true, |pos, c| {
            let (pair, opens) = pair_of(&pairs, c)?;
            match (opens == forward, nested[pair]) {
                (true, _) => {
                    nested[pair] += 1;
                    None
                }
                (false, 0) => Some(pos),
                (false, _) => {
                    nested[pair] -= 1;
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

    /// What a selection from `start` to `end` widens to: a bracket
    /// block's whole lines, else the brackets around it, both included
    /// (one it starts on, if its match is in it or after).
    fn wider(&self, start: usize, end: usize) -> Result<(usize, usize), CommandError> {
        match self.selected_block() {
            Some((open, close)) => {
                let lines = self.whole_lines(open, close);
                if lines != (open, close + 1) {
                    return Ok(lines);
                }
            }
            None => {
                let opens = self.text().char_at(start);
                let opens = opens.and_then(|c| pair_of(&self.language().brackets, c));
                if opens.is_some_and(|(_, opens)| opens)
                    && let Some(close) = self.match_of(start).filter(|&m| m + 1 >= end)
                {
                    return Ok((start, close + 1));
                }
            }
        }
        let mut from = start;
        loop {
            let open = from
                .checked_sub(1)
                .and_then(|from| self.enclosing(from, false))
                .ok_or_else(|| CommandError::msg("Not inside brackets."))?;
            let close = self
                .match_of(open)
                .ok_or_else(|| CommandError::msg("Nothing closes these brackets."))?;
            if close + 1 >= end {
                return Ok((open, close + 1));
            }
            from = open;
        }
    }
}

/// `goto_opening_bracket`: to the bracket that opens what the cursor is in.
pub(crate) fn goto_opening_bracket(e: &mut Editor) -> CommandResult {
    to_bracket(e, false)
}

/// `goto_closing_bracket`: just past the bracket that closes what the
/// cursor is in.
pub(crate) fn goto_closing_bracket(e: &mut Editor) -> CommandResult {
    to_bracket(e, true)
}

/// To the bracket that opens what the cursor is in, or just past the one
/// that closes it if `forward`: outside them both ways, as a selected
/// block's ends are, so again goes further out (the user's, 2026-12-30).
/// From a bracket of the other kind on the side it goes (after the cursor
/// going forward, before it going back), it selects to its match, both
/// included. With a selection, toward the cursor's end it widens
/// (`wider`), and the other way goes to its other end. The cursor is at
/// the end it went to.
fn to_bracket(e: &mut Editor, forward: bool) -> CommandResult {
    let select = |e: &mut Editor, start: usize, end: usize| match forward {
        true => e.select_ends(start, end),
        false => e.select_ends(end, start),
    };
    if let Some((anchor, head)) = e.selection_ends() {
        let (start, end) = (anchor.min(head), anchor.max(head));
        let (start, end) = match (head == end) == forward {
            true => e.wider(start, end)?,
            false => (start, end),
        };
        select(e, start, end);
        return Ok(());
    }
    let dot = e.dot();
    // Looking from the character on the side it goes.
    let from = match forward {
        true => Some(dot),
        false => dot.checked_sub(1),
    };
    let next = from.and_then(|from| e.text().char_at(from));
    let next = next.and_then(|c| pair_of(&e.language().brackets, c));
    if let (Some(from), Some((_, opens))) = (from, next)
        && opens == forward
        && let Some(m) = e.match_of(from)
    {
        select(e, from.min(m), from.max(m) + 1);
        return Ok(());
    }
    let to = from
        .and_then(|from| e.enclosing(from, forward))
        .ok_or_else(|| CommandError::msg("Not inside brackets."))?;
    e.set_dot(to + usize::from(forward));
    Ok(())
}
