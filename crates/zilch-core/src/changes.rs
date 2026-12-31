//! New: change marks (the user's, 2026-12-31), as VS Code's gutter shows
//! them: where a file differs from what Zilch last read or wrote of it,
//! with no diff open. Its line numbers, when on, are tinted, green for a
//! line put in and yellow for one changed, and a red line under one's
//! number for lines taken out after it (on the first line's number, at
//! the top, red); and its scroll column has the marks a diff's has, for
//! the whole file. Side by side with a diff, the diff's marks are in the
//! column instead, and the numbers have none, as two comparisons in one
//! pane would confuse.
//!
//! What it was is kept as a hash of each line, 8 bytes a line, not the
//! text, and compared line by line after a pause in typing, the pause
//! highlighting waits (`preview::pause_for`): 13-19 ms for 14mb.md, under
//! 250 ms for 100mb.md with 30,000 lines changed, so with no cap on the
//! changes.
use crate::buffer::{BufferId, LoadState};
use crate::editor::Editor;
use crate::screen::{Tint, Tints};
use crate::text::Text;
use crate::window::WindowId;
use similar::{Algorithm, DiffOp, capture_diff_slices};
use std::ops::Range;

/// What's changed in a buffer, by lines, as it was at `edits`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LineChanges {
    pub edits: u64,
    /// Runs of lines put in or changed: sorted, apart.
    pub lines: Vec<(Range<usize>, Tint)>,
    /// The lines before which lines were taken out, from 0 to the number
    /// of lines (after the last): sorted.
    pub removed: Vec<usize>,
    /// Both, for the scroll column, as a diff's hunks: by lines, and by
    /// characters, for where lines wrap; a line taken out an empty range
    /// where it was. Worked out with the rest, so drawing doesn't (with
    /// 30,000 changes in 100mb.md, 14 ms a screen).
    pub by_lines: Tints,
    pub by_chars: Tints,
}

impl LineChanges {
    /// How line `line` is changed, if it is.
    pub fn tint_of(&self, line: usize) -> Option<Tint> {
        let i = self.lines.partition_point(|(r, _)| r.end <= line);
        let (r, t) = self.lines.get(i)?;
        r.contains(&line).then_some(*t)
    }

    /// Its line number's tint: its own, or red on the first line for
    /// lines taken out above it.
    pub fn number_tint(&self, line: usize) -> Option<Tint> {
        let above = line == 0 && self.removed.first() == Some(&0);
        self.tint_of(line).or(above.then_some(Tint::Removed))
    }

    /// Its hunks, by lines and by characters, in `text`.
    fn fill_hunks(&mut self, text: &Text) {
        let removed = self.removed.iter().map(|&l| (l..l, Tint::Removed));
        self.by_lines = self.lines.iter().cloned().chain(removed).collect();
        let at = |line: usize| text.line_start(line);
        self.by_chars = (self.by_lines.iter())
            .map(|(r, t)| (at(r.start)..at(r.end), *t))
            .collect();
    }

    /// Whether lines were taken out after line `line`.
    pub fn removed_below(&self, line: usize) -> bool {
        self.removed.binary_search(&(line + 1)).is_ok()
    }
}

const SEED: u64 = 0xcbf2_9ce4_8422_2325;
const PRIME: u64 = 0x0000_0100_0000_01b3;

/// A hash of each line of `text`, without its newline (FNV-1a, a byte at
/// a time, so the same whatever chunks the text is in).
pub fn line_hashes(text: &Text) -> Vec<u64> {
    let mut out = Vec::with_capacity(text.line_count());
    let mut h = SEED;
    for chunk in text.chunks() {
        for &b in chunk.as_bytes() {
            if b == b'\n' {
                out.push(h);
                h = SEED;
            } else {
                h = (h ^ u64::from(b)).wrapping_mul(PRIME);
            }
        }
    }
    out.push(h);
    out
}

/// The hash of line `line` of `text`, as [`line_hashes`] gives it.
pub fn line_hash(text: &Text, line: usize) -> u64 {
    let mut h = SEED;
    for chunk in text.line_chunks(line) {
        for &b in chunk.as_bytes() {
            if b == b'\n' {
                return h;
            }
            h = (h ^ u64::from(b)).wrapping_mul(PRIME);
        }
    }
    h
}

/// The lines of `now` changed from `saved`, by their hashes: those put in,
/// those changed (as many of a run replaced as it had), and where lines
/// were taken out (the rest of a run replaced).
pub fn compare(saved: &[u64], now: &[u64], edits: u64) -> LineChanges {
    let mut c = LineChanges {
        edits,
        ..Default::default()
    };
    for op in capture_diff_slices(Algorithm::Myers, saved, now) {
        match op {
            DiffOp::Equal { .. } => {}
            DiffOp::Insert {
                new_index, new_len, ..
            } => c.lines.push((new_index..new_index + new_len, Tint::Added)),
            DiffOp::Delete { new_index, .. } => c.removed.push(new_index),
            DiffOp::Replace {
                old_len,
                new_index,
                new_len,
                ..
            } => {
                let changed = old_len.min(new_len);
                c.lines
                    .push((new_index..new_index + changed, Tint::Changed));
                if new_len > changed {
                    let more = new_index + changed..new_index + new_len;
                    c.lines.push((more, Tint::Added));
                }
                if old_len > changed {
                    c.removed.push(new_index + new_len);
                }
            }
        }
    }
    c.removed.dedup();
    c
}

impl Editor {
    /// New: whether buffer `b` has a column of its own for its change
    /// marks, and a space after it: a file, not a preview or a shell's log, with the marks on and
    /// line numbers off, there whether it's changed or not, so its text
    /// doesn't move over at the first change (the user's, 2026-12-31).
    pub(crate) fn mark_column(&self, b: BufferId) -> bool {
        let buffer = &self.buffers[b];
        self.change_marks
            && !self.line_numbers
            && buffer.path.is_some()
            && buffer.preview.is_none()
            && !buffer.shell
    }

    /// Whether buffer `b` has change marks: a file read, not a preview or
    /// a shell's log, with them on.
    fn marks_changes(&self, b: BufferId) -> bool {
        let buffer = &self.buffers[b];
        self.change_marks
            && buffer.path.is_some()
            && buffer.preview.is_none()
            && !buffer.shell
            && buffer.load_state == LoadState::Ready
            && buffer.saved_lines.is_some()
    }

    /// The buffers changed since saved whose change marks are behind their
    /// text, in a window that would show them: in its line numbers or
    /// their column, or with its scroll marker.
    fn changes_behind(&self) -> Vec<BufferId> {
        let mut shown: Vec<BufferId> = (self.windows.iter())
            .filter(|&(w, _)| self.window_gutter(w) > 0 || self.scroll_marker(w).is_some())
            .map(|(_, win)| win.buffer)
            .collect();
        shown.sort();
        shown.dedup();
        shown.retain(|&b| {
            let buffer = &self.buffers[b];
            self.marks_changes(b)
                && buffer.is_modified()
                && buffer
                    .changes
                    .as_ref()
                    .is_none_or(|c| c.edits != buffer.edits)
        });
        shown
    }

    /// When change marks are next due: after typing's pause.
    pub(crate) fn changes_wakeup(&self) -> Option<u64> {
        (self.changes_behind().into_iter())
            .map(|b| self.last_input + crate::preview::pause_for(self.buffers[b].text.len()))
            .min()
    }

    /// Change marks worked out again where they're behind and typing has
    /// paused.
    pub(crate) fn changes_due(&mut self) {
        for b in self.changes_behind() {
            let buffer = &self.buffers[b];
            if self.last_input + crate::preview::pause_for(buffer.text.len()) > self.now {
                continue;
            }
            let saved = buffer.saved_lines.clone().expect("marks_changes");
            let buffer = &mut self.buffers[b];
            let edits = buffer.edits;
            let mut changes = compare(&saved, buffer.line_hashes_now(), edits);
            changes.fill_hunks(&buffer.text);
            buffer.changes = Some(changes);
        }
    }

    /// Change marks turned on: what each file read was saved as, from the
    /// buffer if it's as saved, else read from its file (the user's,
    /// 2026-12-31: none were kept while they were off); or off: all that's
    /// kept for them goes.
    pub(crate) fn changes_turned(&mut self, on: bool) {
        let files: Vec<BufferId> = (self.buffers.iter())
            .filter(|(_, b)| b.path.is_some() && b.preview.is_none() && !b.shell)
            .filter(|(_, b)| b.load_state == LoadState::Ready && b.saved_lines.is_none())
            .map(|(id, _)| id)
            .collect();
        for b in files {
            match (on, self.buffers[b].is_modified()) {
                (true, false) => self.buffers[b].note_saved(true),
                (true, true) => self.read_saved_lines(b),
                (false, _) => {}
            }
        }
        if !on {
            for b in self.buffers.values_mut() {
                b.note_saved(false);
            }
        }
    }

    /// Buffer `b`'s file read, for what its change marks compare with.
    pub(crate) fn read_saved_lines(&mut self, b: BufferId) {
        let Some(path) = self.buffers[b].path.clone() else {
            return;
        };
        let id = self.new_request_id();
        self.requests
            .push(crate::requests::Request::ReadFile { id, path });
        self.pending
            .insert(id, crate::editor::Pending::SavedLines(b));
    }

    /// Window `w`'s change marks, for its line numbers: none side by side
    /// with a diff, or while they're off.
    pub(crate) fn own_changes(&self, w: WindowId) -> Option<&LineChanges> {
        let b = self.windows[w].buffer;
        if !self.marks_changes(b) || !self.buffers[b].is_modified() {
            return None;
        }
        let beside = self.diff_window_for(w);
        if beside.is_some_and(|d| self.is_side_by_side(self.windows[d].buffer)) {
            return None;
        }
        self.buffers[b].changes.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hashes(s: &str) -> Vec<u64> {
        line_hashes(&Text::new(s))
    }

    #[test]
    fn lines_put_in_changed_and_taken_out() {
        let saved = hashes("a\nb\nc\nd\ne\n");
        // b changed, a line put in after c, e taken out.
        let now = hashes("a\nB\nc\nnew\nd\n");
        let c = compare(&saved, &now, 1);
        assert_eq!(c.tint_of(0), None);
        assert_eq!(c.tint_of(1), Some(Tint::Changed));
        assert_eq!(c.tint_of(3), Some(Tint::Added));
        assert_eq!(c.tint_of(4), None);
        assert!(c.removed_below(4) && !c.removed_below(3));
        // Taken out at the top: the first line's number.
        let c = compare(&saved, &hashes("b\nc\nd\ne\n"), 1);
        assert_eq!(c.number_tint(0), Some(Tint::Removed));
        assert_eq!(c.tint_of(0), None);
    }

    /// The hashes kept through edits, undo and redo are those of the text
    /// hashed again.
    #[test]
    fn hashes_kept_through_edits_are_the_texts() {
        use crate::buffer::{Buffer, Change};
        let mut b = Buffer::new("t", None);
        b.set_text("one\ntwo\nthree\n", Default::default());
        b.note_saved(true);
        let check = |b: &mut Buffer| {
            let fresh = line_hashes(&b.text);
            let text = b.text.to_string();
            assert_eq!(b.line_hashes_now(), fresh.as_slice(), "{text:?}");
            assert!(b.now_lines.is_some());
        };
        let edits = [
            Change::Insert {
                at: 2,
                text: "x".into(),
            },
            Change::Insert {
                at: 0,
                text: "a\nb\n".into(),
            },
            Change::Insert {
                at: 9,
                text: "\n".into(),
            },
            Change::Delete { start: 1, end: 5 },
            Change::Delete { start: 0, end: 3 },
            Change::Insert {
                at: 0,
                text: "end".into(),
            },
        ];
        for e in &edits {
            let end = b.len();
            let e = match e {
                Change::Insert { at, text } => Change::Insert {
                    at: (*at).min(end),
                    text: text.clone(),
                },
                Change::Delete { start, end: e } => Change::Delete {
                    start: (*start).min(end),
                    end: (*e).min(end),
                },
            };
            b.apply(&e, 0);
            check(&mut b);
        }
        // At the very end, and all of it.
        let end = b.len();
        b.apply(
            &Change::Insert {
                at: end,
                text: "z\n".into(),
            },
            0,
        );
        check(&mut b);
        b.undo.seal(None);
        while b.undo().is_some() {
            check(&mut b);
        }
        assert_eq!(b.text.to_string(), "one\ntwo\nthree\n");
        while b.redo().is_some() {
            check(&mut b);
        }
        let end = b.len();
        b.apply(&Change::Delete { start: 0, end }, 0);
        check(&mut b);
    }

    #[test]
    fn a_line_hashes_the_same_whatever_its_chunks() {
        let long = "x".repeat(5000) + "\n" + &"y".repeat(3000);
        let mut t = Text::new("");
        t.insert(0, &long);
        assert_eq!(line_hashes(&t), hashes(&long));
        assert_eq!(hashes("a\n").len(), 2);
    }
}
