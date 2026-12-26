//! Syntax highlighting (new; plan section 3.8): engines, behind one
//! interface so they can be tried and swapped.
//!
//! - An [`Engine`] gives the [`Kind`]s of a whole text. Every engine has
//!   this; previews use it for code blocks.
//! - A [`Highlighter`] is an engine at work on one buffer: it's told about
//!   each edit and asked for the kinds of what's on the screen. By default
//!   ([`Whole`]) it runs the engine over the whole text again after an
//!   edit, when it's next asked; an engine that can do less work after an
//!   edit supplies its own.
//!
//! A language's mapping file chooses its engine with `%highlighter NAME`.
//! Engines report the same kinds, and front ends choose how each looks, so
//! swapping engines changes only how well text is recognised.

use crate::screen::Kind;
use crate::text::Text;
use crate::undo::Edit;
use std::fmt::Debug;
use std::ops::Range;
use std::rc::Rc;

/// Sorted ranges of characters that don't overlap, each of one kind.
pub type Kinds = Vec<(Range<usize>, Kind)>;

/// Works out the kinds of a text.
pub trait Engine: Debug {
    /// The kinds of all of `text`, by character.
    fn highlight(&self, text: &str) -> Kinds;

    /// Its own highlighter for a buffer being edited, if it can do better
    /// than the whole text again after each edit ([`Whole`]).
    fn incremental(&self) -> Option<Box<dyn Highlighter>> {
        None
    }
}

/// An engine at work on one buffer.
pub trait Highlighter: Debug {
    /// The buffer changed: `edit` was made, and `text` is the result. Every
    /// change comes here (from `Buffer::apply_edit`), with the text it
    /// removed or added.
    fn edited(&mut self, text: &Text, edit: &Edit);

    /// The buffer's text was replaced, as when its file is read.
    fn replaced(&mut self, text: &Text);

    /// The kinds of the characters in `range` of `text` (ranges may run
    /// past it).
    fn kinds(&mut self, text: &Text, range: Range<usize>) -> Kinds;

    /// The buffer's text parsed as Markdown, if this highlighter parses
    /// it: a preview lays it out, and the highlighter takes its kinds from
    /// the same parse, so text not yet highlighted is parsed once for both.
    fn markdown(&mut self, _text: &Text) -> Option<crate::markdown::Parsed> {
        None
    }

    /// Whether its kinds are those from before edits, moved along by them,
    /// to be worked out again once typing pauses ([`Self::refresh`]).
    fn stale(&self) -> bool {
        false
    }

    /// Works out the kinds again, if they're stale.
    fn refresh(&mut self, _text: &Text) {}
}

/// Moves `kinds` along by `edit`: what's inserted inside a range, or at its
/// end, is of its kind, as typing goes on with what's before it; at the
/// start of one after a gap, of none.
pub fn shift_kinds(kinds: &mut Kinds, edit: &Edit) {
    // Each change: where it starts in the old text, the characters it
    // removed, and those it put in.
    let mut changes: Vec<(usize, usize, usize)> = Vec::new();
    match edit {
        Edit::Insert { at, text } => changes.push((*at, 0, text.chars().count())),
        Edit::Delete { at, text } => changes.push((*at, text.chars().count(), 0)),
        Edit::Replace { places, undo } => {
            let mut old_end = 0;
            for p in places.iter() {
                let (old, new) = if *undo {
                    (p.new, p.old)
                } else {
                    (p.old, p.new)
                };
                let start = old_end + p.gap;
                let removed = old.chars().count();
                changes.push((start, removed, new.chars().count()));
                old_end = start + removed;
            }
        }
    }
    let Some(&(first, ..)) = changes.first() else {
        return;
    };
    // Those before the first change stay as they are.
    let from = kinds.partition_point(|(r, _)| r.end < first);
    let tail = kinds.split_off(from);
    // Through the changes in order, as the places only go up.
    let (mut next, mut delta) = (0, 0isize);
    let mut map = |x: usize, start: bool| {
        while let Some(&(at, removed, added)) = changes.get(next) {
            if at < x && at + removed <= x {
                delta += added as isize - removed as isize;
                next += 1;
            } else {
                break;
            }
        }
        let shifted = |y: usize| (y as isize + delta) as usize;
        match changes.get(next) {
            // Where it starts: after what's put in, so it goes with the
            // range before.
            Some(&(at, _, added)) if at == x => shifted(at) + added,
            // Inside what was removed: after what's put in, for a start;
            // before it, for an end.
            Some(&(at, _, added)) if at < x => match start {
                true => shifted(at) + added,
                false => shifted(at),
            },
            _ => shifted(x),
        }
    };
    for (range, kind) in tail {
        let (start, end) = (map(range.start, true), map(range.end, false));
        if start < end {
            kinds.push((start..end, kind));
        }
    }
}

/// The engine named by `%highlighter NAME`.
pub fn engine_named(name: &str) -> Option<Rc<dyn Engine>> {
    match name {
        "markdown" => Some(Rc::new(crate::markdown::MarkdownEngine)),
        _ => None,
    }
}

/// A highlighter for a buffer, from its language's engine.
pub fn highlighter(engine: &Rc<dyn Engine>) -> Box<dyn Highlighter> {
    engine
        .incremental()
        .unwrap_or_else(|| Box::new(Whole::new(engine.clone())))
}

/// The default highlighter: the engine over the whole text, again after
/// each change, when next asked.
#[derive(Debug)]
pub struct Whole {
    engine: Rc<dyn Engine>,
    kinds: Option<Kinds>,
}

impl Whole {
    pub fn new(engine: Rc<dyn Engine>) -> Self {
        Whole {
            engine,
            kinds: None,
        }
    }
}

impl Highlighter for Whole {
    fn edited(&mut self, _text: &Text, _edit: &Edit) {
        self.kinds = None;
    }

    fn replaced(&mut self, _text: &Text) {
        self.kinds = None;
    }

    fn kinds(&mut self, text: &Text, range: Range<usize>) -> Kinds {
        let engine = &self.engine;
        let all = self
            .kinds
            .get_or_insert_with(|| engine.highlight(&text.to_string()));
        in_range(all, range)
    }
}

/// The kinds from `all` that fall in `range`.
pub fn in_range(all: &[(Range<usize>, Kind)], range: Range<usize>) -> Kinds {
    let first = all.partition_point(|(r, _)| r.end <= range.start);
    all[first..]
        .iter()
        .take_while(|(r, _)| r.start < range.end)
        .cloned()
        .collect()
}

/// Turns a kind for each character into sorted ranges.
pub fn ranges(per_char: &[Option<Kind>]) -> Kinds {
    let mut out: Kinds = Vec::new();
    for (i, k) in per_char.iter().enumerate() {
        let Some(k) = *k else {
            continue;
        };
        match out.last_mut() {
            Some((r, last)) if r.end == i && *last == k => r.end = i + 1,
            _ => out.push((i..i + 1, k)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::undo::{Place, Replacements};

    fn shifted(kinds: &[(Range<usize>, Kind)], edit: Edit) -> Kinds {
        let mut kinds = kinds.to_vec();
        shift_kinds(&mut kinds, &edit);
        kinds
    }

    // "ab cd ef": three ranges, with gaps between.
    const THREE: [(Range<usize>, Kind); 3] = [
        (0..2, Kind::Keyword),
        (3..5, Kind::String),
        (6..8, Kind::Comment),
    ];

    #[test]
    fn insertions_go_with_what_is_before_them() {
        let insert = |at, text: &str| Edit::Insert {
            at,
            text: text.into(),
        };
        // Inside a range, and at its end: it grows.
        assert_eq!(
            shifted(&THREE, insert(4, "xy")),
            [
                (0..2, Kind::Keyword),
                (3..7, Kind::String),
                (8..10, Kind::Comment)
            ]
        );
        assert_eq!(
            shifted(&THREE, insert(5, "x")),
            [
                (0..2, Kind::Keyword),
                (3..6, Kind::String),
                (7..9, Kind::Comment)
            ]
        );
        // At the start of one after a gap: of none.
        assert_eq!(
            shifted(&THREE, insert(3, "x")),
            [
                (0..2, Kind::Keyword),
                (4..6, Kind::String),
                (7..9, Kind::Comment)
            ]
        );
    }

    #[test]
    fn deletions_shrink_what_they_take_from() {
        let delete = |at, text: &str| Edit::Delete {
            at,
            text: text.into(),
        };
        // From the middle of one to the middle of the next.
        assert_eq!(
            shifted(&THREE, delete(1, "b c")),
            [
                (0..1, Kind::Keyword),
                (1..2, Kind::String),
                (3..5, Kind::Comment)
            ]
        );
        // A whole range goes.
        assert_eq!(
            shifted(&THREE, delete(2, " cd")),
            [(0..2, Kind::Keyword), (3..5, Kind::Comment)]
        );
    }

    #[test]
    fn replacements_in_many_places_and_undoing_them() {
        let mut places = Replacements::default();
        for (gap, old, new) in [(0, "ab", "x"), (4, "ef", "wxyz")] {
            places.push(Place { gap, old, new });
        }
        let places = Rc::new(places);
        let done = shifted(
            &THREE,
            Edit::Replace {
                places: places.clone(),
                undo: false,
            },
        );
        // "x cd wxyz": a range replaced whole goes until the kinds are
        // worked out again, as what's put in where one starts goes with
        // what's before it (none here); the one between moves along.
        assert_eq!(done, [(2..4, Kind::String)]);
        let undone = shifted(&done, Edit::Replace { places, undo: true });
        assert_eq!(undone, [(3..5, Kind::String)]);
    }
}
