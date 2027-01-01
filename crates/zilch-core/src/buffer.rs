//! Buffers: text plus every position that must move with edits (plan 3.3).

use crate::encoding::FileFormat;
use crate::highlight::Highlighter;
use crate::screen::Kind;
use crate::text::Text;
use crate::undo::{Edit, Replacements, UndoLog};
use slotmap::{SlotMap, new_key_type};
use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;

new_key_type! {
    pub struct BufferId;
    /// A position stored in a buffer: a mark, or a window's cursor or top line.
    pub struct PosId;
}

/// A change to a buffer's text. All edits go through [`Buffer::apply`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    Insert { at: usize, text: String },
    Delete { start: usize, end: usize },
}

/// Whether the buffer's file has been read yet (the original's
/// `bu_modified = 2`, "file not read yet").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadState {
    Ready,
    /// Not read until a window shows it (the original's `bu_modified` 2);
    /// `recover` reads its checkpoint first.
    Unread {
        recover: bool,
    },
    Reading,
    /// The file exists but couldn't be read. Writing is refused, so an empty
    /// buffer can never overwrite it.
    ReadFailed,
}

/// New: what's been noticed of its file changing outside Zilch, while the
/// buffer couldn't simply be read again (`outside.rs`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Outside {
    #[default]
    Same,
    /// It's changed since it was read or written: saving asks first.
    Changed,
    /// It's gone.
    Gone,
}

#[derive(Debug)]
pub struct Buffer {
    pub name: String,
    /// The file it was read from and is written to. Opaque: supplied by the
    /// front end.
    pub path: Option<String>,
    pub text: Text,
    pub format: FileFormat,
    pub load_state: LoadState,
    positions: SlotMap<PosId, usize>,
    /// Positions that go after text put in at them, as the ends of a
    /// template's fields (`mappings.rs`); the rest stay before it.
    after: std::collections::HashSet<PosId>,
    pub undo: UndoLog,
    /// Marks 1 and 2, which bound the region; unset until placed.
    pub marks: [Option<PosId>; 2],
    /// The saved location: cursor and top of window (`=`).
    pub saved_location: Option<(PosId, PosId)>,
    /// Typing makes letters upper case (`w^`; the original's `bu_case`).
    pub upper_case: bool,
    /// Its language, an index into the editor's languages; 0 is plain text.
    pub language: usize,
    /// Counts every change to the text, including undo and redo.
    pub edits: u64,
    pub checkpoint: CheckpointState,
    /// The cursor and top of window when no window showed the buffer last,
    /// for the next window to show it (the original's `bu_dot`, `bu_bow`).
    pub view: Option<(PosId, PosId)>,
    /// Order of creation, for the buffer list.
    pub serial: u64,
    /// From a restored session: marks and the rest, placed once the file
    /// has been read.
    pub restore: Option<Box<crate::session::SessionBuffer>>,
    /// The kinds of its text, for text Zilch makes (help, a preview):
    /// sorted ranges that don't overlap. Any edit clears them.
    pub styles: Vec<(Range<usize>, Kind)>,
    /// Edits are refused: the text is made by Zilch (a preview).
    pub read_only: bool,
    /// New: the log of a shell that's running, so never a change to save.
    pub shell: bool,
    /// New: its last line goes at the bottom of a window, not the middle, as
    /// in a terminal.
    pub like_terminal: bool,
    /// New: the key map it was left in (`None`: never shown since the
    /// bindings were loaded, so the map buffers start in).
    pub mode: Option<crate::bindings::Mode>,
    /// New: the map it was in before that one, for `exit=previous`.
    pub previous_mode: Option<crate::bindings::Mode>,
    /// Long lines go on over more rows (else they're cut off).
    pub wrap: bool,
    /// For a preview: its source, and how it maps to it.
    pub preview: Option<Box<crate::preview::Preview>>,
    /// Highlights its text, from its language's engine. In a `RefCell` so
    /// drawing, which only reads the editor, can fill its cache.
    pub highlighter: Option<RefCell<Box<dyn Highlighter>>>,
    /// New: how its file was when Zilch last read or wrote it, to notice it
    /// changing outside; none if it hasn't been, or it's no file.
    pub disk: Option<crate::requests::FileStamp>,
    pub outside: Outside,
    /// New: what each diff of it side by side (`bdt`), by its buffer, shows
    /// it puts in, to tint in the windows beside that diff: sorted ranges,
    /// moved by each edit as positions are, till the diff's laid out again.
    pub diff_tints: Vec<(BufferId, crate::screen::Tints)>,
    /// New: a hash of each line of its file as Zilch last read or wrote
    /// it, for its change marks (`changes.rs`); none if it hasn't been.
    pub saved_lines: Option<Rc<[u64]>>,
    /// Those of a save asked for, by its token, till it's done.
    pub saving_lines: Option<(u64, Rc<[u64]>)>,
    /// Its change marks, as at the edits they were worked out at.
    pub changes: Option<crate::changes::LineChanges>,
    /// A hash of each line of its text now, kept up to date by each edit,
    /// a line at a time, so a check doesn't hash it all again (100mb.md
    /// takes 130 ms); none till one's needed, and after text replaced in
    /// many places at once.
    pub now_lines: Option<Vec<u64>>,
}

/// Checkpoint bookkeeping (plan section 1, "Checkpoints").
#[derive(Clone, Copy, Debug, Default)]
pub struct CheckpointState {
    /// `edits` when the last checkpoint was written (or the file read or
    /// saved).
    pub edits: u64,
    /// When the next checkpoint is due, on the front end's clock.
    pub due: Option<u64>,
    /// Whether a checkpoint file exists.
    pub exists: bool,
}

impl Buffer {
    pub fn new(name: impl Into<String>, path: Option<String>) -> Self {
        Buffer {
            name: name.into(),
            path,
            text: Text::default(),
            format: FileFormat::default(),
            load_state: LoadState::Ready,
            positions: SlotMap::with_key(),
            after: Default::default(),
            undo: UndoLog::default(),
            marks: [None, None],
            saved_location: None,
            upper_case: false,
            language: 0,
            edits: 0,
            checkpoint: CheckpointState::default(),
            view: None,
            serial: 0,
            restore: None,
            styles: Vec::new(),
            read_only: false,
            shell: false,
            like_terminal: false,
            mode: None,
            previous_mode: None,
            disk: None,
            outside: Outside::Same,
            diff_tints: Vec::new(),
            saved_lines: None,
            saving_lines: None,
            changes: None,
            now_lines: None,
            wrap: false,
            preview: None,
            highlighter: None,
        }
    }

    pub fn len(&self) -> usize {
        self.text.len()
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn new_position(&mut self, pos: usize) -> PosId {
        let pos = pos.min(self.len());
        self.positions.insert(pos)
    }

    /// A position that goes after text put in at it.
    pub fn new_position_after(&mut self, pos: usize) -> PosId {
        let id = self.new_position(pos);
        self.after.insert(id);
        id
    }

    pub fn remove_position(&mut self, id: PosId) {
        self.positions.remove(id);
        self.after.remove(&id);
    }

    pub fn pos(&self, id: PosId) -> usize {
        self.positions.get(id).copied().unwrap_or(0)
    }

    /// Positions exactly at `pos`.
    pub fn positions_at(&self, pos: usize) -> Vec<PosId> {
        self.positions
            .iter()
            .filter(|(_, p)| **p == pos)
            .map(|(id, _)| id)
            .collect()
    }

    /// Places mark 1 or 2 (`which` is 0 or 1).
    pub fn set_mark(&mut self, which: usize, pos: usize) {
        match self.marks[which] {
            Some(id) => self.set_pos(id, pos),
            None => self.marks[which] = Some(self.new_position(pos)),
        }
    }

    pub fn mark(&self, which: usize) -> Option<usize> {
        self.marks[which].map(|id| self.pos(id))
    }

    pub fn clear_marks(&mut self) {
        for m in self.marks.iter_mut() {
            if let Some(id) = m.take() {
                self.positions.remove(id);
            }
        }
    }

    pub fn set_pos(&mut self, id: PosId, pos: usize) {
        let pos = pos.min(self.len());
        if let Some(p) = self.positions.get_mut(id) {
            *p = pos;
        }
    }

    /// Whether the text differs from the file (or, for a buffer with no file,
    /// from empty). Undoing back to the saved state makes it unmodified.
    pub fn is_modified(&self) -> bool {
        !self.shell && self.undo.is_modified()
    }

    /// Replaces the whole text, as when a file is read. Every position moves
    /// to the start; the undo history is cleared and the buffer becomes
    /// unmodified.
    pub fn set_text(&mut self, text: &str, format: FileFormat) {
        self.edits += 1;
        self.styles.clear();
        self.diff_tints.clear();
        self.checkpoint.edits = self.edits;
        self.checkpoint.due = None;
        self.text = Text::new(text);
        if let Some(h) = &mut self.highlighter {
            h.get_mut().replaced(&self.text);
        }
        self.format = format;
        self.undo = UndoLog::default();
        self.now_lines = None;
        for p in self.positions.values_mut() {
            *p = 0;
        }
    }

    /// New: its file's text, changed outside Zilch, read again: one change,
    /// which undo takes back, the buffer then being as saved. Every position
    /// stays on its line and column, as far as the new text goes, and one at
    /// the end stays at the end, as `tail -f` does.
    pub fn reload(&mut self, text: &str, format: FileFormat, marks: bool) {
        let end = self.len();
        let places = self.places();
        self.undo.seal(None);
        self.apply(&Change::Delete { start: 0, end }, 0);
        let text = text.to_string();
        self.apply(&Change::Insert { at: 0, text }, 0);
        self.undo.seal(None);
        self.undo.mark_reload();
        self.put_places(places);
        self.format = format;
        let token = self.undo.mark_save_point();
        self.undo.saved_at(token);
        self.note_saved(marks);
    }

    /// Its text is its file's: what its change marks compare with, if
    /// they're on (`marks`); else nothing's kept, till they're turned on.
    pub fn note_saved(&mut self, marks: bool) {
        self.saving_lines = None;
        self.changes = None;
        match marks {
            true => self.saved_lines = Some(self.line_hashes_now().into()),
            false => (self.saved_lines, self.now_lines) = (None, None),
        }
    }

    /// The hashes of its lines now, hashing them all if they aren't kept.
    pub fn line_hashes_now(&mut self) -> &[u64] {
        let text = &self.text;
        self.now_lines
            .get_or_insert_with(|| crate::changes::line_hashes(text))
    }

    /// Every position's line and column, `None` at the end, for putting them
    /// back after the text is replaced whole.
    fn places(&self) -> Vec<(PosId, Option<(usize, usize)>)> {
        let (t, end) = (&self.text, self.len());
        let place = |p: usize| (p < end).then(|| (t.line_of(p), p - t.bol(p)));
        self.positions
            .iter()
            .map(|(id, &p)| (id, place(p)))
            .collect()
    }

    /// Each position on its line and column again, as near as the text
    /// allows; one at the end stays at the end.
    fn put_places(&mut self, places: Vec<(PosId, Option<(usize, usize)>)>) {
        let t = &self.text;
        let last = t.line_count() - 1;
        for (id, place) in places {
            let pos = match place {
                Some((line, column)) => {
                    let start = t.line_start(line.min(last));
                    (start + column).min(t.eol(start))
                }
                None => t.len(),
            };
            self.positions[id] = pos;
        }
    }

    /// The single choke point for every change to the text: updates the text,
    /// every position, and the undo log. `cursor` is where the cursor was
    /// when the command began, for undo to return to.
    pub fn apply(&mut self, change: &Change, cursor: usize) {
        if let Some(edit) = self.edit_for(change) {
            self.apply_edit(&edit);
            self.undo.record(edit, cursor);
        }
    }

    /// Replaces text in many places as one change, as [`Buffer::apply`]
    /// would each in turn.
    pub fn replace_all(&mut self, places: Replacements, cursor: usize) {
        if places.count() > 0 {
            let edit = Edit::Replace {
                places: Rc::new(places),
                undo: false,
            };
            self.apply_edit(&edit);
            self.undo.record(edit, cursor);
        }
    }

    /// Undoes the last group of edits; returns where the cursor goes, or
    /// `None` to stay on its line and column, as after reading the file
    /// again, which undoing that does too.
    pub fn undo(&mut self) -> Option<Option<usize>> {
        let reload = self
            .undo
            .last_done()
            .is_some_and(|g| self.undo.is_reload(g));
        let places = reload.then(|| self.places());
        let group = self.undo.undo()?;
        for e in group.edits.iter().rev() {
            self.apply_edit(&e.inverse());
        }
        Some(match places {
            Some(places) => {
                self.put_places(places);
                None
            }
            None => Some(group.before.min(self.len())),
        })
    }

    /// Redoes the last undone group; returns where the cursor goes, or
    /// `None` to stay, the same way.
    pub fn redo(&mut self) -> Option<Option<usize>> {
        let reload = self
            .undo
            .last_undone()
            .is_some_and(|g| self.undo.is_reload(g));
        let places = reload.then(|| self.places());
        let group = self.undo.redo()?;
        for e in &group.edits {
            self.apply_edit(e);
        }
        Some(match places {
            Some(places) => {
                self.put_places(places);
                None
            }
            None => Some(group.after.min(self.len())),
        })
    }

    /// The edit a change makes, with the text it removes; `None` if it
    /// changes nothing.
    fn edit_for(&self, change: &Change) -> Option<Edit> {
        match *change {
            Change::Insert { at, ref text } => (!text.is_empty()).then(|| Edit::Insert {
                at: at.min(self.len()),
                text: text.clone(),
            }),
            Change::Delete { start, end } => {
                let end = end.min(self.len());
                let start = start.min(end);
                (start < end).then(|| Edit::Delete {
                    at: start,
                    text: self.text.slice_string(start..end),
                })
            }
        }
    }

    /// Adds text at the end without it being a change of the user's: undo
    /// leaves it alone (what it undoes is all before the end it was made
    /// at), and the buffer is as modified as it was.
    pub fn append_unrecorded(&mut self, text: &str) {
        self.apply_edit(&Edit::Insert {
            at: self.len(),
            text: text.to_string(),
        });
    }

    /// Replaces `start..tail` without it being a change of the user's, every
    /// position from `tail` on going along with the text after it, except
    /// those that `stay` where the new text goes. The undo history no longer
    /// fits the text after this.
    pub fn replace_before(&mut self, start: usize, tail: usize, new: &str, stay: &[PosId]) {
        let after: Vec<(PosId, usize)> = self
            .positions
            .iter()
            .filter(|&(id, &p)| p >= tail && !stay.contains(&id))
            .map(|(id, &p)| (id, p - tail))
            .collect();
        for edit in [
            self.edit_for(&Change::Delete { start, end: tail }),
            self.edit_for(&Change::Insert {
                at: start,
                text: new.to_string(),
            }),
        ]
        .into_iter()
        .flatten()
        {
            self.apply_edit(&edit);
        }
        let tail = start + new.chars().count();
        for (id, past) in after {
            self.set_pos(id, tail + past);
        }
    }

    fn apply_edit(&mut self, edit: &Edit) {
        self.edits += 1;
        self.styles.clear();
        // The lines it touches, for their hashes: those it replaces, and
        // how many it leaves in their place.
        let touched = match *edit {
            Edit::Insert { at, ref text } => {
                let line = self.text.line_of(at);
                Some((line..line + 1, 1 + text.matches('\n').count()))
            }
            Edit::Delete { at, ref text } => {
                let end = at + text.chars().count();
                Some((self.text.line_of(at)..self.text.line_of(end) + 1, 1))
            }
            Edit::Replace { .. } => None,
        };
        match *edit {
            Edit::Insert { at, ref text } => {
                let n = text.chars().count();
                self.text.insert(at, text);
                // Positions at the insertion point stay before the new text,
                // but those that go after it.
                for (id, p) in self.positions.iter_mut() {
                    if *p > at || (*p == at && self.after.contains(&id)) {
                        *p += n;
                    }
                }
                // A diff's tints too: what's typed inside one is in it.
                for (r, _) in self.diff_tints.iter_mut().flat_map(|(_, t)| t) {
                    for p in [&mut r.start, &mut r.end] {
                        if *p > at {
                            *p += n;
                        }
                    }
                }
            }
            Edit::Delete {
                at: start,
                ref text,
            } => {
                let end = start + text.chars().count();
                self.text.remove(start..end);
                let moved = |p: &mut usize| {
                    if *p >= end {
                        *p -= end - start;
                    } else if *p > start {
                        *p = start;
                    }
                };
                self.positions.values_mut().for_each(moved);
                for (_, tints) in &mut self.diff_tints {
                    for (r, _) in tints.iter_mut() {
                        moved(&mut r.start);
                        moved(&mut r.end);
                    }
                    tints.retain(|(r, _)| !r.is_empty());
                }
            }
            Edit::Replace { ref places, undo } => {
                let places = || {
                    places.iter().map(move |p| {
                        let (old, new) = if undo { (p.new, p.old) } else { (p.old, p.new) };
                        (p.gap, old.chars().count(), new)
                    })
                };
                self.text.replace_places(places());
                self.move_positions(places());
                // Till the diff's laid out again.
                self.diff_tints.clear();
            }
        }
        if let Some(h) = &mut self.highlighter {
            h.get_mut().edited(&self.text, edit);
        }
        match (touched, &mut self.now_lines) {
            (Some((old, n)), Some(lines)) => {
                let first = old.start;
                let new = (first..first + n).map(|l| crate::changes::line_hash(&self.text, l));
                lines.splice(old, new.collect::<Vec<_>>());
            }
            _ => self.now_lines = None,
        }
    }
}

impl Buffer {
    /// Moves the positions for text replaced in many places, to where
    /// replacing each in turn would: one in the old text, or at its end, goes
    /// to the start of the new.
    fn move_positions<'a>(&mut self, places: impl Iterator<Item = (usize, usize, &'a str)>) {
        let mut positions: Vec<&mut usize> = self.positions.values_mut().collect();
        positions.sort();
        let mut positions = positions.into_iter().peekable();
        // The end of the place before, in the old text and the new.
        let (mut old_end, mut new_end) = (0, 0);
        for (gap, old, new) in places {
            let (start, new_start) = (old_end + gap, new_end + gap);
            while let Some(p) = positions.next_if(|p| **p <= start) {
                *p = *p - old_end + new_end;
            }
            while positions.next_if(|p| **p <= start + old).is_some_and(|p| {
                *p = new_start;
                true
            }) {}
            old_end = start + old;
            new_end = new_start + new.chars().count();
        }
        for p in positions {
            *p = *p - old_end + new_end;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A diff's tints in the buffer move as positions do: typed inside one,
    /// or at its start, is in it (what's typed is put in), and one deleted
    /// goes.
    #[test]
    fn diff_tints_follow_edits() {
        use crate::screen::Tint::Added;
        let mut b = Buffer::new("t", None);
        b.set_text("ab cd ef", FileFormat::default());
        let d = BufferId::default();
        b.diff_tints = vec![(d, vec![(3..5, Added), (6..8, Added)])];
        let tints = |b: &Buffer| b.diff_tints[0].1.clone();
        let insert = |b: &mut Buffer, at: usize, text: &str| {
            let text = text.into();
            b.apply(&Change::Insert { at, text }, 0);
        };
        insert(&mut b, 3, "X");
        assert_eq!(tints(&b), [(3..6, Added), (7..9, Added)]);
        insert(&mut b, 5, "Y");
        assert_eq!(tints(&b), [(3..7, Added), (8..10, Added)]);
        b.apply(&Change::Delete { start: 7, end: 10 }, 0);
        assert_eq!(b.text.to_string(), "ab XcYd");
        assert_eq!(tints(&b), [(3..7, Added)]);
    }

    #[test]
    fn positions_follow_edits() {
        let mut b = Buffer::new("t", None);
        b.set_text("hello world", FileFormat::default());
        let before = b.new_position(2);
        let at = b.new_position(5);
        let after = b.new_position(8);
        b.apply(
            &Change::Insert {
                at: 5,
                text: ",".into(),
            },
            0,
        );
        assert_eq!(b.text.to_string(), "hello, world");
        assert_eq!((b.pos(before), b.pos(at), b.pos(after)), (2, 5, 9));
        assert!(b.is_modified());

        b.apply(&Change::Delete { start: 1, end: 7 }, 0);
        assert_eq!(b.text.to_string(), "hworld");
        assert_eq!((b.pos(before), b.pos(at), b.pos(after)), (1, 1, 3));
    }

    /// Replacing all at once leaves the text and every position as replacing
    /// each in turn does, and so does undoing it.
    #[test]
    fn replacing_all_is_as_each_in_turn() {
        use crate::undo::Place;
        let text = "aXXbXXXXc\nXXd";
        for new in ["", "y", "é", "long"] {
            let (mut all, mut each) = (Buffer::new("a", None), Buffer::new("e", None));
            let mut ids = Vec::new();
            for b in [&mut all, &mut each] {
                b.set_text(text, FileFormat::default());
                ids.push((0..=b.len()).map(|p| b.new_position(p)).collect::<Vec<_>>());
            }
            let mut places = Replacements::default();
            // `at` is the next place in the text as it's been changed so far.
            let (mut end, mut at) = (0, 0);
            for start in [1, 4, 6, 10] {
                let (gap, old) = (start - end, "XX");
                places.push(Place { gap, old, new });
                end = start + 2;
                at += gap;
                each.apply(
                    &Change::Delete {
                        start: at,
                        end: at + 2,
                    },
                    0,
                );
                let text = new.to_string();
                each.apply(&Change::Insert { at, text }, 0);
                at += new.chars().count();
            }
            all.replace_all(places, 0);
            let state = |b: &Buffer, ids: &[PosId]| {
                let at: Vec<_> = ids.iter().map(|&id| b.pos(id)).collect();
                (b.text.to_string(), at)
            };
            assert_eq!(state(&all, &ids[0]), state(&each, &ids[1]), "{new:?}");
            all.undo.seal(None);
            each.undo.seal(None);
            all.undo();
            each.undo();
            assert_eq!(all.text.to_string(), text);
            assert_eq!(state(&all, &ids[0]), state(&each, &ids[1]), "{new:?}");
            all.redo();
            each.redo();
            assert_eq!(state(&all, &ids[0]), state(&each, &ids[1]), "{new:?}");
        }
    }

    #[test]
    fn undo_and_redo_restore_text_and_positions() {
        let mut b = Buffer::new("t", None);
        b.set_text("hello world", FileFormat::default());
        let mark = b.new_position(8);
        b.apply(&Change::Delete { start: 0, end: 6 }, 3);
        b.apply(
            &Change::Insert {
                at: 0,
                text: "big ".into(),
            },
            3,
        );
        b.undo.seal(Some(4));
        assert_eq!(b.text.to_string(), "big world");
        assert_eq!(b.undo(), Some(Some(3)));
        assert_eq!(b.text.to_string(), "hello world");
        assert!(!b.is_modified());
        assert_eq!(b.redo(), Some(Some(4)));
        assert_eq!(b.text.to_string(), "big world");
        assert_eq!(b.pos(mark), 6);
    }

    /// Random edits in random groups; undoing everything gives back the
    /// original, and redoing everything gives back the result.
    #[test]
    fn undo_everything_after_random_edits() {
        let mut seed = 12345u64;
        let mut rand = |n: usize| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((seed >> 33) as usize) % n.max(1)
        };
        for _ in 0..50 {
            let original = "one\ntwo é\nthree\n";
            let mut b = Buffer::new("t", None);
            b.set_text(original, FileFormat::default());
            for _ in 0..1 + rand(30) {
                let len = b.len();
                if rand(3) == 0 && len > 0 {
                    let start = rand(len);
                    let end = start + 1 + rand((len - start).min(4));
                    b.apply(&Change::Delete { start, end }, start);
                } else {
                    let text = ["x", "yz", "\n", "é"][rand(4)];
                    b.apply(
                        &Change::Insert {
                            at: rand(len + 1),
                            text: text.into(),
                        },
                        0,
                    );
                }
                if rand(4) == 0 {
                    b.undo.seal(None);
                }
            }
            b.undo.seal(None);
            let result = b.text.to_string();
            while b.undo().is_some() {}
            assert_eq!(b.text.to_string(), original);
            assert!(!b.is_modified());
            while b.redo().is_some() {}
            assert_eq!(b.text.to_string(), result);
        }
    }
}
