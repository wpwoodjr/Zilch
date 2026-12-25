//! Undo and redo (plan section 3.5).
//!
//! Each buffer keeps a log of edit groups. A group is one command (with its
//! repeat count), one macro run, or one line typed in insert mode. Groups
//! record the edits themselves rather than snapshots of the text, plus the
//! cursor before and after.

use std::rc::Rc;

/// Texts replaced by others in many places at once ("change all"), in order.
/// Packed, as there can be tens of millions: two edits for each, with their
/// own strings, took nearly thirty times the file's size.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Replacements {
    /// For each place: the characters since the end of the one before, the
    /// lengths in bytes of the old text and the new, then both texts.
    packed: Vec<u8>,
    count: usize,
}

/// One of [`Replacements`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place<'a> {
    /// Characters between the end of the place before, or the start of the
    /// text, and this one.
    pub gap: usize,
    pub old: &'a str,
    pub new: &'a str,
}

impl Replacements {
    /// Adds a place, after the others.
    pub fn push(&mut self, place: Place) {
        for n in [place.gap, place.old.len(), place.new.len()] {
            let mut n = n;
            while n >= 0x80 {
                self.packed.push(n as u8 | 0x80);
                n >>= 7;
            }
            self.packed.push(n as u8);
        }
        self.packed.extend_from_slice(place.old.as_bytes());
        self.packed.extend_from_slice(place.new.as_bytes());
        self.count += 1;
    }

    pub fn count(&self) -> usize {
        self.count
    }

    pub fn iter(&self) -> impl Iterator<Item = Place<'_>> {
        let mut rest = &self.packed[..];
        std::iter::from_fn(move || {
            if rest.is_empty() {
                return None;
            }
            let [gap, old, new] = std::array::from_fn(|_| {
                let (mut n, mut shift) = (0, 0);
                while let Some((&b, after)) = rest.split_first() {
                    rest = after;
                    n |= usize::from(b & 0x7f) << shift;
                    shift += 7;
                    if b < 0x80 {
                        break;
                    }
                }
                n
            });
            let mut text = |len| {
                let (t, after) = rest.split_at(len);
                rest = after;
                std::str::from_utf8(t).expect("packed from a str")
            };
            let (old, new) = (text(old), text(new));
            Some(Place { gap, old, new })
        })
    }
}

/// One recorded change, with the text needed to reverse it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Edit {
    Insert {
        at: usize,
        text: String,
    },
    Delete {
        at: usize,
        text: String,
    },
    /// Shared, not copied, by what undoes it: `undo` puts the old texts back.
    Replace {
        places: Rc<Replacements>,
        undo: bool,
    },
}

impl Edit {
    /// Where the text first changes.
    pub fn at(&self) -> usize {
        match self {
            Edit::Insert { at, .. } | Edit::Delete { at, .. } => *at,
            Edit::Replace { places, .. } => places.iter().next().map_or(0, |p| p.gap),
        }
    }

    /// The edit that undoes this one.
    pub fn inverse(&self) -> Edit {
        match self {
            Edit::Insert { at, text } => Edit::Delete {
                at: *at,
                text: text.clone(),
            },
            Edit::Delete { at, text } => Edit::Insert {
                at: *at,
                text: text.clone(),
            },
            Edit::Replace { places, undo } => Edit::Replace {
                places: places.clone(),
                undo: !undo,
            },
        }
    }

    /// Adds `next` to this edit when the two are one run of typing or of
    /// deleting, so a typed line is a single edit rather than one per key.
    fn merge(&mut self, next: &Edit) -> bool {
        match (self, next) {
            (Edit::Insert { at, text }, Edit::Insert { at: a2, text: t2 })
                if *a2 == *at + text.chars().count() =>
            {
                text.push_str(t2);
                true
            }
            // Deleting backwards (Rubout).
            (Edit::Delete { at, text }, Edit::Delete { at: a2, text: t2 })
                if *a2 + t2.chars().count() == *at =>
            {
                text.insert_str(0, t2);
                *at = *a2;
                true
            }
            // Deleting forwards (Delete).
            (Edit::Delete { at, text }, Edit::Delete { at: a2, text: t2 }) if *a2 == *at => {
                text.push_str(t2);
                true
            }
            _ => false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Group {
    id: u64,
    pub edits: Vec<Edit>,
    /// The cursor before the first edit and after the last.
    pub before: usize,
    pub after: usize,
    /// A selection the group began by replacing or deleting (anchor, head),
    /// for undo to select again.
    pub selection: Option<(usize, usize)>,
    /// Commands before the one running that edited in it: a selection only
    /// the first replaced is where it was once the whole group is undone.
    earlier: usize,
    /// The selection its last command kept, for redo to select again.
    pub kept: Option<(usize, usize)>,
    /// The first match, if it's a query replace's: undo selects it, and redo
    /// what replaced it, so it's plain what changed.
    pub replaced: Option<(usize, usize)>,
}

impl Group {
    /// For a query replace's, what's in place of the first match when it's
    /// done.
    pub fn replacement(&self) -> Option<(usize, usize)> {
        let (start, _) = self.replaced?;
        let new = match &self.edits[..] {
            [Edit::Delete { .. }, Edit::Insert { at, text }, ..] if *at == start => text.as_str(),
            [Edit::Replace { places, .. }, ..] => places.iter().next()?.new,
            _ => "",
        };
        Some((start, start + new.chars().count()))
    }

    /// How many it replaced.
    pub fn replacements(&self) -> usize {
        let rest = self.edits.iter().map(|e| match e {
            Edit::Delete { .. } => 1,
            Edit::Replace { places, .. } => places.count(),
            Edit::Insert { .. } => 0,
        });
        self.replaced.map_or(0, |_| rest.sum())
    }
}

#[derive(Debug)]
pub struct UndoLog {
    done: Vec<Group>,
    undone: Vec<Group>,
    /// Whether the last group in `done` still accepts edits.
    open: bool,
    /// Whether an edit was recorded since the last command finished
    /// ([`Self::command_done`]).
    touched: bool,
    next_id: u64,
    /// The id of the last group in `done` when the file was last read or
    /// written (0 for none); `None` once that state can't be reached again.
    saved: Option<u64>,
    /// New: the group that read the file again when it changed on disk
    /// (`Buffer::reload`), till it's next written.
    reload: Option<u64>,
}

impl Default for UndoLog {
    fn default() -> Self {
        UndoLog {
            done: Vec::new(),
            undone: Vec::new(),
            open: false,
            touched: false,
            next_id: 1,
            saved: Some(0),
            reload: None,
        }
    }
}

impl UndoLog {
    /// Records an edit in the open group, opening one if needed. `cursor` is
    /// where the cursor was when the command began.
    pub fn record(&mut self, edit: Edit, cursor: usize) {
        if !self.undone.is_empty() {
            if self
                .saved
                .is_some_and(|s| self.undone.iter().any(|g| g.id == s))
            {
                self.saved = None;
            }
            self.undone.clear();
        }
        if !self.open {
            self.done.push(Group {
                id: self.next_id,
                edits: Vec::new(),
                before: cursor,
                after: cursor,
                selection: None,
                earlier: 0,
                kept: None,
                replaced: None,
            });
            self.next_id += 1;
            self.open = true;
        }
        self.touched = true;
        let group = self.done.last_mut().expect("open group");
        group.kept = None;
        group.after = match &edit {
            Edit::Insert { at, text } => at + text.chars().count(),
            Edit::Delete { .. } | Edit::Replace { .. } => edit.at(),
        };
        if let Some(last) = group.edits.last_mut()
            && last.merge(&edit)
        {
            return;
        }
        group.edits.push(edit);
    }

    /// Closes the open group. `cursor`, if given, is where the cursor ended,
    /// for redo to put it back: heeded only if the command sealing it made
    /// an edit, as the cursor may have moved since the last one.
    pub fn seal(&mut self, cursor: Option<usize>) {
        if self.open {
            self.open = false;
            if self.touched
                && let (Some(c), Some(g)) = (cursor, self.done.last_mut())
            {
                g.after = c;
            }
        }
    }

    /// A command finished: if it made an edit, `cursor` (if given) is where
    /// redoing the open group puts the cursor, unless a later command edits.
    pub fn command_done(&mut self, cursor: Option<usize>) {
        if std::mem::take(&mut self.touched)
            && self.open
            && let Some(g) = self.done.last_mut()
        {
            g.earlier += 1;
            if let Some(c) = cursor {
                g.after = c;
            }
        }
    }

    /// The open group began by replacing or deleting this selection
    /// (anchor, head).
    pub fn select_on_undo(&mut self, selection: (usize, usize)) {
        if self.open
            && let Some(g) = self.done.last_mut()
            && g.earlier == 0
        {
            g.selection = Some(selection);
        }
    }

    /// The command that made the open group's last edit kept this selection.
    pub fn select_on_redo(&mut self, selection: Option<(usize, usize)>) {
        if self.open
            && let Some(g) = self.done.last_mut()
        {
            g.kept = selection;
        }
    }

    /// The open group is a query replace's, and this was its first match.
    pub fn replaced(&mut self, first: (usize, usize)) {
        if self.open
            && let Some(g) = self.done.last_mut()
        {
            g.replaced = Some(first);
        }
    }

    /// The group last undone, and last done.
    pub fn last_undone(&self) -> Option<&Group> {
        self.undone.last()
    }

    pub fn last_done(&self) -> Option<&Group> {
        self.done.last()
    }

    /// Takes the last group for undoing.
    pub fn undo(&mut self) -> Option<Group> {
        self.open = false;
        let g = self.done.pop()?;
        self.undone.push(g.clone());
        Some(g)
    }

    /// Takes the last undone group for redoing.
    pub fn redo(&mut self) -> Option<Group> {
        self.open = false;
        let g = self.undone.pop()?;
        self.done.push(g.clone());
        Some(g)
    }

    /// Which group is last: it changes when an edit begins a new one.
    pub(crate) fn top(&self) -> u64 {
        self.done.last().map_or(0, |g| g.id)
    }

    /// Marks the current state as the one on disk, closing the open group so
    /// later typing counts as a change. Returns a token for [`Self::saved_at`]
    /// (a write finishes later).
    pub fn mark_save_point(&mut self) -> u64 {
        self.open = false;
        self.top()
    }

    /// The write that started at `token` has finished.
    pub fn saved_at(&mut self, token: u64) {
        self.saved = Some(token);
    }

    /// The text no longer matches any saved state (as after recovering a
    /// checkpoint).
    pub fn forget_save_point(&mut self) {
        self.saved = None;
    }

    pub fn is_modified(&self) -> bool {
        self.saved != Some(self.top())
    }

    /// The last group read the file again, from disk.
    pub fn mark_reload(&mut self) {
        self.reload = Some(self.top());
    }

    /// Whether group `g` is that reading again.
    pub fn is_reload(&self, g: &Group) -> bool {
        self.reload == Some(g.id)
    }

    /// Whether the text has been undone back past that, so it's older than
    /// the file on disk: undone, or undone and then edited.
    pub fn undone_reload(&self) -> bool {
        self.reload
            .is_some_and(|r| self.done.binary_search_by_key(&r, |g| g.id).is_err())
    }

    /// Written since, or to be written over all the same.
    pub fn forget_reload(&mut self) {
        self.reload = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ins(at: usize, t: &str) -> Edit {
        Edit::Insert { at, text: t.into() }
    }

    #[test]
    fn typing_merges_into_one_edit() {
        let mut u = UndoLog::default();
        u.record(ins(0, "a"), 0);
        u.record(ins(1, "b"), 0);
        u.record(
            Edit::Delete {
                at: 1,
                text: "b".into(),
            },
            0,
        );
        u.seal(None);
        let g = u.undo().unwrap();
        assert_eq!(g.edits.len(), 2);
        assert_eq!(g.edits[0], ins(0, "ab"));
        assert!(u.undo().is_none());
    }

    #[test]
    fn replacements_come_back_as_they_were() {
        let places = [(0, "a", ""), (300, "é", "É🙂"), (1 << 20, "", "new")];
        let mut r = Replacements::default();
        let long = "x".repeat(1000);
        for (gap, old, new) in places.into_iter().chain([(5, &*long, "y")]) {
            r.push(Place { gap, old, new });
        }
        assert_eq!(r.count(), 4);
        let back: Vec<_> = r.iter().map(|p| (p.gap, p.old, p.new)).collect();
        assert_eq!(back[..3], places);
        assert_eq!(back[3], (5, &*long, "y"));
    }

    #[test]
    fn save_point() {
        let mut u = UndoLog::default();
        assert!(!u.is_modified());
        u.record(ins(0, "a"), 0);
        assert!(u.is_modified());
        let t = u.mark_save_point();
        u.saved_at(t);
        assert!(!u.is_modified());
        // Typing after the save is a change, even though no command ended.
        u.record(ins(1, "b"), 0);
        assert!(u.is_modified());
        u.undo();
        assert!(!u.is_modified());
        u.undo();
        assert!(u.is_modified());
        u.redo();
        assert!(!u.is_modified());
        // A new edit discards the redo history, and with it the save point.
        u.undo();
        u.record(ins(0, "x"), 0);
        assert!(u.is_modified());
        u.undo();
        assert!(u.is_modified());
    }
}
