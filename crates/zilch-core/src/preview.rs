//! Previews (new; the original's `INTERFACE.RAT` ran a formatter over a
//! buffer into another one, once): a read-only window showing a buffer laid
//! out for reading, kept up to date as the source changes.
//!
//! `xp` opens one in a pane to the right of the current one (new; below it
//! on a screen too narrow), for languages whose mapping
//! file says `%preview markdown`, and closes it again. Each source has its
//! own preview buffer, so any number can be open. While you work in the
//! source, its previews follow the cursor; Return in a preview goes to the
//! same place in the source.
//!
//! Laying one out takes the whole source, so it waits for a pause in the
//! changes ([`PAUSE`]): typing never waits for it. The cursor going into a
//! preview brings it up to date.
//!
//! It scrolls with its source: the line the cursor is on there is kept about
//! straight across from it ([`Editor::align_previews`]).
//!
//! Help and the buffer list are previews too, of Markdown Zilch makes, so
//! they fit the screen's width.

use crate::buffer::{Buffer, BufferId, PosId};
use crate::commands::{CommandError, CommandResult};
use crate::editor::Editor;
use crate::window::WindowId;
use std::rc::Rc;

/// How long after its source's last change a preview is laid out again, in
/// milliseconds.
pub const PAUSE: u64 = 150;

/// The pause after typing before a buffer's Markdown is parsed again, for
/// its preview or its highlighting: in a big file, where the parse takes
/// long, a longer one, as fast typing has gaps of over 150 ms between keys
/// (the user's, 2026-12-26).
pub(crate) fn pause_for(chars: usize) -> u64 {
    match chars > BIG {
        true => BIG_PAUSE,
        false => PAUSE,
    }
}

/// Characters past which a file waits [`BIG_PAUSE`], as no preview is made
/// of one: parsing 15 MB of Markdown takes about 0.2 s, 100 MB 1.4 s (the
/// user's, 2026-12-26, after trying a million).
const BIG: usize = MOST_PREVIEWED;
const BIG_PAUSE: u64 = 500;

/// The largest file a preview is made of: laying out 100 MB took the
/// Pixel's memory and the system with it (the user's, 2026-12-26).
const MOST_PREVIEWED: usize = 15_000_000;

/// What a preview shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    Buffer(BufferId),
    /// Markdown Zilch makes (help, the buffer list).
    Text(Rc<str>),
}

/// How a window showing a preview goes with its source: with the source's
/// panes in its own window (`Editor::follows`), whatever other windows show
/// either.
#[derive(Clone, Debug, Default)]
pub struct Following {
    /// The source's window it last followed, and the source's `edits` and
    /// cursor then.
    followed: Option<(WindowId, u64, usize)>,
    /// The same when it was last scrolled to go with it, and the source's
    /// top line and window's height.
    aligned: Option<(WindowId, u64, usize, usize, usize)>,
    /// Just opened from this window, to be scrolled to go with it.
    opened: Option<WindowId>,
    /// The window it was opened from: which it goes with if it's a window of
    /// its own.
    from: Option<WindowId>,
    /// The windows of the source it goes with, the source's `edits` and
    /// their top lines when they were last placed.
    tops: Vec<(WindowId, u64, usize)>,
    /// Its cursor and top line, as places in the source, which move with
    /// edits there, for when it's laid out again.
    places: Option<(BufferId, PosId, PosId)>,
    /// From a session, and not drawn since: it stays where it was, going
    /// with the source's window only once that moves.
    pub(crate) restored: bool,
    /// New: the source's `edits`, and its own cursor and top line, when it
    /// last led the source, or was moved to go with it (`lead_sources`).
    led: Option<(u64, usize, usize)>,
}

/// What makes a buffer a preview.
#[derive(Debug)]
pub struct Preview {
    source: Source,
    /// The source's `edits`, and the width, it was laid out for.
    built: Option<(u64, usize)>,
    /// For each character, where in the source it came from.
    map: Vec<usize>,
    /// The source's `edits` it's waiting to be laid out for, and when it
    /// will be, unless there are more.
    waiting: Option<(u64, u64)>,
    /// Another of its source's, for a window of a different width: gone once
    /// no window shows it.
    extra: bool,
    /// New: a diff of its source with its file, not a Markdown preview.
    diff: Option<Diff>,
    /// A diff's tints, behind its text's kinds.
    tints: Vec<(std::ops::Range<usize>, crate::screen::Tint)>,
    /// New: a diff's runs of changes, in it and in its source.
    hunks: Vec<crate::diff::Hunk>,
}

/// What a diff preview compares its buffer with (`diff.rs`).
#[derive(Clone, Debug)]
struct Diff {
    /// The text it compares with: the file as it is on disk, or another
    /// buffer as it was last laid out; None until it's been read.
    base: Option<Rc<str>>,
    with: With,
    /// New: side by side (`bdt`): the file as it was, beside the buffer,
    /// which shows what it puts in itself.
    split: bool,
    /// New: flipped (`bdw`, the user's, 2026-12-30): from the buffer to
    /// what it's compared with. Of all the diffs beside a window at once.
    flipped: bool,
    /// New (the user's, 2026-12-30): what it compares with is read only
    /// when it opens and at `bdr`, not when the buffer's saved or read
    /// again. The file it read, as it was then, to tell when it's changed
    /// on disk since: then it's `stale`, which its mode line says.
    stamp: Option<crate::requests::FileStamp>,
    stale: bool,
    /// With git's: the commit it read, and how many commits before HEAD
    /// that is now, None once it isn't among them, for its mode line.
    commit: Option<(String, Option<usize>)>,
}

/// New: what a diff compares its source with (`bds`, `bdf`, `bdg`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum With {
    /// Its own file, as it's saved.
    Own,
    /// Another file, as it is on disk: read when the diff opens, and again
    /// at `bdr` (not when its source is saved, the user's, 2026-12-30); as
    /// it is while a buffer has it.
    File(String),
    /// Another buffer, as it is, changes and all, laid out again as either
    /// changes.
    Buffer(BufferId),
    /// New: its own file as git has it, this many commits back from HEAD
    /// (`bdg`; the user's, 2026-12-29): read when the diff opens, and again
    /// at `bdr`, as many back as at first.
    Git(usize),
    /// New: its own file as it was just before a commit that changed it,
    /// picked from `bdg`'s menu of them, so the diff shows what that commit
    /// and those since changed (the user's, 2027-01-01): read when the diff
    /// opens, and again at `bdr`.
    From(Box<FromCommit>),
}

/// New: a commit a diff is from, and the one before it that changed the
/// file, whose copy of it is the file just before: none, where the file
/// began, all of it added.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FromCommit {
    pub of: crate::requests::GitLogEntry,
    pub before: Option<crate::requests::GitLogEntry>,
}

/// `bdg`'s menu's first entry, before the commits: HEAD, as a number of
/// commits back.
pub(crate) const UNCOMMITTED: &str = "HEAD: uncommitted changes";

/// New: a commit as a diff's mode line and `bdg`'s menu name it: its short
/// hash and its message's first line, cut to `most` columns.
pub(crate) fn commit_name(c: &crate::requests::GitLogEntry, most: usize) -> String {
    let short: String = c.commit.chars().take(7).collect();
    let said = format!("{short} {}", c.subject);
    match said.chars().count() > most {
        true => format!(
            "{}…",
            said.chars()
                .take(most.saturating_sub(1))
                .collect::<String>()
        ),
        false => said,
    }
}

/// How long a commit's name is on a diff's mode line.
const COMMIT_NAME: usize = 32;

/// New: the commit `back` commits before HEAD, as git names it.
pub(crate) fn git_revision(back: usize) -> String {
    match back {
        0 => "HEAD".into(),
        _ => format!("HEAD~{back}"),
    }
}

impl Preview {
    /// Whether it's a diff of its source with its file.
    pub fn is_diff(&self) -> bool {
        self.diff.is_some()
    }

    /// What a diff compares its source with.
    pub(crate) fn compared_with(&self) -> Option<&With> {
        self.diff.as_ref().map(|d| &d.with)
    }

    /// The buffer it shows, unless it shows text built in.
    pub fn source_buffer(&self) -> Option<BufferId> {
        match self.source {
            Source::Buffer(b) => Some(b),
            Source::Text(_) => None,
        }
    }

    /// It's of another buffer now, which took over the file of the one it
    /// was of (`ww`): laid out again.
    pub fn set_source_buffer(&mut self, b: BufferId) {
        if let Source::Buffer(s) = &mut self.source {
            *s = b;
            self.built = None;
        }
    }

    /// The first character that comes from `src` or after it in the source.
    fn pos_for(&self, src: usize) -> usize {
        self.map
            .iter()
            .position(|&s| s >= src)
            .unwrap_or(self.map.len())
    }

    /// Where the source's cursor at `cursor` is, on the line starting at
    /// `bol`: at its character, or if that isn't shown (the end of a line,
    /// or markup), after the last one before it on its line, so that what's
    /// just been typed is where it is; else as [`Self::pos_for`].
    fn pos_for_cursor(&self, bol: usize, cursor: usize) -> usize {
        let mut last: Option<(usize, usize)> = None;
        for (i, &s) in self.map.iter().enumerate() {
            if s == cursor {
                return i;
            }
            if (bol..cursor).contains(&s) && last.is_none_or(|(_, l)| s > l) {
                last = Some((i, s));
            }
        }
        last.map_or_else(|| self.pos_for(cursor), |(i, _)| i + 1)
    }

    /// Where the character at `pos` came from in the source.
    fn source_pos(&self, pos: usize) -> usize {
        self.map.get(pos).or(self.map.last()).copied().unwrap_or(0)
    }

    /// Where a cursor at `pos` in the preview, laid out as `shown`, goes in
    /// the source: at a line's end, just after the character before it,
    /// whatever the line break came from (it went a character short of the
    /// end of a line, the user's, 2026-12-28); on an empty line, the first
    /// empty line in the `source` between what's shown before and after
    /// it, else the end of what's before (it went to the last character
    /// before); else as [`Self::source_pos`].
    fn source_cursor(
        &self,
        shown: &crate::text::Text,
        source: &crate::text::Text,
        pos: usize,
    ) -> usize {
        // A diff, inline: on a line's mark, at its first character; on a line
        // taken out, all of it from the line break before the buffer's next,
        // at that next line's start (the user's, 2026-12-31: at a line's
        // start, it went to the end of the line before, so the file kept a
        // line short of its diff).
        let mut pos = pos;
        if self.diff.as_ref().is_some_and(|d| !d.split) {
            let first = (shown.bol(pos) + 2).min(shown.eol(pos));
            pos = pos.max(first);
            let end = shown.eol(pos);
            if end > first && self.map.get(first) == self.map.get(end) {
                let from = self.source_pos(first);
                return match source.char_at(from) {
                    Some('\n') => from + 1,
                    _ => from,
                };
            }
        }
        let break_at = |p: usize| shown.char_at(p).is_none_or(|c| c == '\n');
        if !break_at(pos) {
            return self.source_pos(pos);
        }
        let Some(before) = (0..pos).rev().find(|&p| !break_at(p)) else {
            return self.source_pos(pos);
        };
        let end = self.map.get(before).map_or(0, |&s| s + 1).min(source.len());
        if before + 1 == pos {
            return end;
        }
        // An empty line.
        let next = (pos..shown.len()).find(|&p| !break_at(p));
        let next = next.and_then(|p| self.map.get(p)).copied();
        let last = next.map_or(source.line_count(), |s| source.line_of(s));
        let empty = (source.line_of(end) + 1..last).find(|&l| {
            let start = source.line_start(l);
            source.eol(start) == start
        });
        empty.map_or(end, |l| source.line_start(l))
    }

    /// The same, and how far on it is in the preview from the first that came
    /// from there, as a heading's rule and blank lines come from the text
    /// before them.
    pub(crate) fn place(&self, pos: usize) -> (usize, usize) {
        let src = self.source_pos(pos);
        (src, pos.saturating_sub(self.pos_for(src)))
    }

    /// Where such a place is, however it's laid out now.
    pub(crate) fn pos_of_place(&self, (src, on): (usize, usize)) -> usize {
        let pos = self.pos_for(src);
        // Its end is after the last.
        let same = pos + on <= self.map.len() && self.source_pos(pos + on) == self.source_pos(pos);
        if same { pos + on } else { pos }
    }
}

impl Editor {
    /// The preview buffer of `source`, made if there isn't one.
    pub(crate) fn preview_buffer(&mut self, source: BufferId) -> BufferId {
        if let Some((id, _)) = self.buffers.iter().find(|(_, b)| {
            b.preview
                .as_ref()
                .is_some_and(|p| p.source == Source::Buffer(source) && !p.is_diff())
        }) {
            return id;
        }
        let name = self.unique_name(&format!("{} preview", self.buffers[source].name));
        self.new_preview(name, Source::Buffer(source))
    }

    /// New: the diff buffer of `source`, with `with`, side by side if
    /// `split`, flipped if `flipped`, made if there isn't one, which then
    /// reads the file to compare with.
    pub(crate) fn diff_buffer(
        &mut self,
        source: BufferId,
        with: With,
        split: bool,
        flipped: bool,
    ) -> BufferId {
        self.diff_buffer_new(source, with, split, flipped, false)
    }

    /// The same, or with `fresh` a new one even if there's one, as the
    /// Diff menu makes: one with the same already open may be stale, and
    /// the two are seen side by side (the user's, 2026-12-30).
    pub(crate) fn diff_buffer_new(
        &mut self,
        source: BufferId,
        with: With,
        split: bool,
        flipped: bool,
        fresh: bool,
    ) -> BufferId {
        if !fresh
            && let Some((id, _)) = self.buffers.iter().find(|(_, b)| {
                b.preview.as_ref().is_some_and(|p| {
                    p.source == Source::Buffer(source)
                        && p.diff.as_ref().is_some_and(|d| {
                            d.with == with && d.split == split && d.flipped == flipped
                        })
                })
            })
        {
            return id;
        }
        // `NAME diff`, or with another, `NAME diff OTHER`.
        let other = (with != With::Own).then(|| self.with_name(&with));
        let name = format!("{} diff", self.buffers[source].name);
        let name = match other {
            Some(other) => self.unique_name(&format!("{name} {other}")),
            None => self.unique_name(&name),
        };
        let d = self.new_diff(name, source, with);
        if split {
            self.set_side_by_side(d);
        }
        if let Some(diff) = (self.buffers[d].preview.as_mut()).and_then(|p| p.diff.as_mut()) {
            diff.flipped = flipped;
        }
        self.read_diff_base(d);
        d
    }

    /// What a diff is with, as its mode line names it: the other file's or
    /// buffer's name, git's commit, or `saved`, its own file.
    pub(crate) fn with_name(&self, with: &With) -> String {
        match with {
            With::Own => "saved".into(),
            With::File(path) => crate::windows::name_for_path(path).to_string(),
            &With::Buffer(o) => self
                .buffers
                .get(o)
                .map_or(String::new(), |o| o.name.clone()),
            &With::Git(back) => git_revision(back),
            With::From(from) => commit_name(&from.of, COMMIT_NAME),
        }
    }

    /// What a diff of `source` with file `path` compares with: the buffer
    /// that has it, read, if there is one; its own file if it's `source`'s.
    pub(crate) fn with_for(&self, source: BufferId, path: &str) -> With {
        let ready = |&o: &BufferId| self.buffers[o].load_state == crate::buffer::LoadState::Ready;
        match self.buffer_for_file(path) {
            Some(o) if o == source => With::Own,
            Some(o) if ready(&o) => With::Buffer(o),
            _ => With::File(path.to_string()),
        }
    }

    /// The edits preview `b` is laid out for once it's up to date: its
    /// source's, and for a diff with another buffer, that one's too (each
    /// only goes up, so their sum changes when either does).
    pub(crate) fn edits_for(&self, b: BufferId) -> Option<u64> {
        let p = self.buffers.get(b)?.preview.as_ref()?;
        let source = p.source_buffer()?;
        let mut edits = self.buffers.get(source)?.edits;
        if let Some(o) = (p.diff.as_ref()).and_then(|d| self.live_with(d, Some(source))) {
            edits += self.buffers[o].edits;
        }
        Some(edits)
    }

    /// A new diff buffer named `name`, of `source`, wrapping as it does.
    fn new_diff(&mut self, name: String, source: BufferId, with: With) -> BufferId {
        let d = self.new_preview(name, Source::Buffer(source));
        if let Some(p) = &mut self.buffers[d].preview {
            p.diff = Some(Diff {
                base: None,
                with,
                split: false,
                flipped: false,
                stamp: None,
                stale: false,
                commit: None,
            });
        }
        self.buffers[d].wrap = self.buffers[source].wrap;
        d
    }

    /// The tints window `w` shows from `from` to `until`: a diff's own, or
    /// for a buffer with a diff beside it side by side, what that diff
    /// says it puts in (each window its own diff's, the user's, 2026-12-29).
    pub(crate) fn tints_in(
        &self,
        w: WindowId,
        from: usize,
        until: usize,
    ) -> Vec<(std::ops::Range<usize>, crate::screen::Tint)> {
        let b = self.windows[w].buffer;
        let beside = (self.diff_window_for(w))
            .map(|d| self.windows[d].buffer)
            .filter(|&d| self.is_side_by_side(d));
        let tints = match (self.buffers[b].preview.as_ref(), beside) {
            (Some(p), _) => &p.tints,
            (None, Some(d)) => {
                let of_it = self.buffers[b].diff_tints.iter().find(|(x, _)| *x == d);
                match of_it {
                    Some((_, tints)) => tints,
                    None => return Vec::new(),
                }
            }
            (None, None) => return Vec::new(),
        };
        let first = tints.partition_point(|(r, _)| r.end <= from);
        (tints[first..].iter())
            .take_while(|(r, _)| r.start < until)
            .cloned()
            .collect()
    }

    /// New: the runs of changes of the diff in window `w`, or beside it,
    /// as ranges of `w`'s buffer, and whether they're tinted there (in the
    /// diff, or the file beside one side by side).
    pub(crate) fn hunks_in(&self, w: WindowId) -> Option<(crate::screen::Tints, bool)> {
        let d = self.windows[self.diff_window_for(w)?].buffer;
        let p = self.buffers[d].preview.as_ref()?;
        let own = self.windows[w].buffer == d;
        let hunks = p.hunks.iter().map(|h| match own {
            true => (h.diff.clone(), h.tint),
            false => (h.buffer.clone(), h.tint),
        });
        Some((hunks.collect(), own || self.is_side_by_side(d)))
    }

    /// The diff in window `here`, or beside it, following it: of several,
    /// the one last gone into or opened.
    pub(crate) fn diff_window_for(&self, here: WindowId) -> Option<WindowId> {
        if self.is_diff_window(here) {
            return Some(here);
        }
        let beside = |w: &WindowId| self.follows(*w, here) && self.is_diff_window(*w);
        let last = self
            .last_diff
            .filter(|w| self.windows.contains_key(*w) && beside(w));
        last.or_else(|| self.all_windows().into_iter().find(beside))
    }

    /// The diffs beside window `file`, in its panes or below it.
    pub(crate) fn diffs_beside(&self, file: WindowId) -> Vec<WindowId> {
        (self.all_windows().into_iter())
            .filter(|&w| self.is_diff_window(w) && self.follows(w, file))
            .collect()
    }

    /// The window of the file diff window `w` is beside.
    fn file_of_diff(&self, w: WindowId) -> Option<WindowId> {
        (self.all_windows().into_iter()).find(|&x| x != w && self.follows(w, x))
    }

    /// Makes the diffs beside window `file` inline: side by side is for a
    /// single diff (the user's, 2026-12-30: with several, the file's green
    /// would be one's only, and which one wasn't clear).
    pub(crate) fn diffs_inline(&mut self, file: WindowId) {
        for w in self.diffs_beside(file) {
            if !self.is_side_by_side(self.windows[w].buffer) {
                continue;
            }
            if self.windows_showing(self.windows[w].buffer).len() > 1 {
                self.own_preview(w);
            }
            let d = self.windows[w].buffer;
            if let Some(p) = self.buffers[d].preview.as_mut() {
                if let Some(diff) = p.diff.as_mut() {
                    diff.split = false;
                }
                p.built = None;
            }
        }
    }

    /// Of a session: where there are several diffs beside a window, inline.
    pub(crate) fn several_diffs_inline(&mut self) {
        for file in self.all_windows() {
            if self.windows.contains_key(file)
                && !self.is_diff_window(file)
                && self.diffs_beside(file).len() > 1
            {
                self.diffs_inline(file);
            }
        }
    }

    /// Whether diff buffer `d` is side by side.
    pub(crate) fn is_side_by_side(&self, d: BufferId) -> bool {
        let p = self.buffers[d].preview.as_ref();
        p.and_then(|p| p.diff.as_ref()).is_some_and(|d| d.split)
    }

    /// Whether diff buffer `d` is flipped (`bdw`).
    pub(crate) fn is_flipped(&self, d: BufferId) -> bool {
        let p = self.buffers[d].preview.as_ref();
        p.and_then(|p| p.diff.as_ref()).is_some_and(|d| d.flipped)
    }

    /// Whether preview `p` is a diff flipped.
    pub(crate) fn preview_flipped(p: &Preview) -> bool {
        p.diff.as_ref().is_some_and(|d| d.flipped)
    }

    /// Makes diff buffer `d` side by side.
    fn set_side_by_side(&mut self, d: BufferId) {
        let p = self.buffers[d].preview.as_mut();
        if let Some(diff) = p.and_then(|p| p.diff.as_mut()) {
            diff.split = true;
        }
    }

    /// Whether window `w` shows a diff.
    pub(crate) fn is_diff_window(&self, w: WindowId) -> bool {
        let b = &self.buffers[self.windows[w].buffer];
        b.preview.as_ref().is_some_and(|p| p.is_diff())
    }

    /// Reads the file diff buffer `d` compares its source with: its own,
    /// or another, or its own as git has it; not another buffer, which is
    /// as it is.
    fn read_diff_base(&mut self, d: BufferId) {
        let source = self.preview_source(d);
        let with = self.buffers[d]
            .preview
            .as_ref()
            .and_then(|p| p.diff.as_ref());
        let own = || source.and_then(|s| self.buffers[s].path.clone());
        // At a commit picked from the file's: by its name then.
        if let (Some(With::From(from)), Some(path)) = (with.map(|d| &d.with), own()) {
            let before = from.before.clone();
            let name = crate::windows::name_for_path(&path).to_string();
            let Some(c) = before else {
                // Before it began: nothing, all added.
                self.diff_base_read(d, &name, Ok(Vec::new()));
                return;
            };
            let id = self.new_request_id();
            let short: String = c.commit.chars().take(7).collect();
            self.requests.push(crate::requests::Request::ReadGitFileAt {
                id,
                path,
                commit: c.commit,
                in_repo: c.in_repo,
            });
            let path = format!("{name} at {short}");
            (self.pending).insert(id, crate::editor::Pending::DiffBase { diff: d, path });
            return;
        }
        let (path, back) = match with.map(|d| &d.with) {
            Some(With::Own) => (own(), None),
            Some(With::File(path)) => (Some(path.clone()), None),
            Some(&With::Git(back)) => (own(), Some(back)),
            _ => (None, None),
        };
        let Some(path) = path else {
            return;
        };
        let id = self.new_request_id();
        let path = match back {
            None => {
                self.requests.push(crate::requests::Request::ReadFile {
                    id,
                    path: path.clone(),
                });
                path
            }
            // What the messages call it: `a.txt at HEAD~2`.
            Some(back) => {
                let name = crate::windows::name_for_path(&path).to_string();
                self.requests.push(crate::requests::Request::ReadGitFile {
                    id,
                    path: path.clone(),
                    back,
                });
                // And which commit that is, to keep to.
                let asked = self.new_request_id();
                self.requests.push(crate::requests::Request::GitCommit {
                    id: asked,
                    path,
                    back,
                });
                (self.pending).insert(asked, crate::editor::Pending::DiffCommit { diff: d });
                format!("{name} at {}", git_revision(back))
            }
        };
        self.pending
            .insert(id, crate::editor::Pending::DiffBase { diff: d, path });
    }

    /// The diffs of `source`.
    fn diffs_of(&self, source: BufferId) -> Vec<BufferId> {
        (self.buffers.iter())
            .filter(|(_, b)| {
                (b.preview.as_ref())
                    .is_some_and(|p| p.is_diff() && p.source == Source::Buffer(source))
            })
            .map(|(id, _)| id)
            .collect()
    }

    /// `source` has been written, or read again: its diffs show it as it
    /// is, as always, but what they compare with stays as it was read (the
    /// user's, 2026-12-30: they read it again, so a save lost what had
    /// changed since the diff opened). One with its saved file is stale
    /// once that's changed; one with git's asks how far back its commit
    /// is now, for its mode line.
    pub(crate) fn source_on_disk(&mut self, source: BufferId) {
        let disk = self.buffers[source].disk;
        let path = self.buffers[source].path.clone();
        for d in self.diffs_of(source) {
            let Some(diff) = self.buffers[d]
                .preview
                .as_mut()
                .and_then(|p| p.diff.as_mut())
            else {
                continue;
            };
            match (&diff.with, &diff.commit, &path) {
                (With::Own, ..) if diff.base.is_some() => diff.stale = diff.stamp != disk,
                (With::Git(_), Some((commit, _)), Some(path)) => {
                    let commit = commit.clone();
                    let id = self.new_request_id();
                    self.requests.push(crate::requests::Request::GitBack {
                        id,
                        path: path.clone(),
                        commit: commit.clone(),
                    });
                    (self.pending).insert(id, crate::editor::Pending::DiffBack { diff: d, commit });
                }
                _ => {}
            }
        }
    }

    /// The diff `d`'s, with git's: the commit it read.
    pub(crate) fn diff_commit_read(
        &mut self,
        d: BufferId,
        result: Result<String, crate::requests::IoError>,
    ) {
        let Some(diff) = self.diff_mut(d) else {
            return;
        };
        if let (With::Git(back), Ok(commit)) = (&diff.with, result) {
            diff.commit = Some((commit, Some(*back)));
        }
    }

    /// How far back from HEAD the diff `d`'s commit `commit` is now.
    pub(crate) fn diff_back_read(
        &mut self,
        d: BufferId,
        commit: &str,
        result: Result<Option<usize>, crate::requests::IoError>,
    ) {
        let Some(diff) = self.diff_mut(d) else {
            return;
        };
        match (&mut diff.commit, result) {
            (Some((c, back)), Ok(now)) if c == commit => *back = now,
            _ => {}
        }
    }

    fn diff_mut(&mut self, d: BufferId) -> Option<&mut Diff> {
        self.buffers.get_mut(d)?.preview.as_mut()?.diff.as_mut()
    }

    /// The buffer whose text diff `diff` of `source` compares with as it
    /// is: another buffer's, or another file's while a buffer has it (the
    /// user's, 2026-12-30: edit both, watching the diff).
    fn live_with(&self, diff: &Diff, source: Option<BufferId>) -> Option<BufferId> {
        let ready = |o: &BufferId| self.buffers[*o].load_state == crate::buffer::LoadState::Ready;
        match &diff.with {
            &With::Buffer(o) => self.buffers.contains_key(o).then_some(o),
            With::File(path) => self
                .buffer_for_file(path)
                .filter(|o| Some(*o) != source && ready(o)),
            _ => None,
        }
    }

    /// Buffer `b` is closing: the diffs with it keep its text as it was,
    /// and compare with its file from now on, stale if that's not the same.
    pub(crate) fn diffs_lose(&mut self, b: BufferId) {
        let (path, disk, modified) = {
            let o = &self.buffers[b];
            (o.path.clone(), o.disk, o.is_modified())
        };
        let ids: Vec<BufferId> = self.buffers.keys().collect();
        for d in ids {
            let source = self.preview_source(d);
            let live = (self.buffers[d].preview.as_ref())
                .and_then(|p| p.diff.as_ref())
                .is_some_and(|diff| self.live_with(diff, source) == Some(b));
            if !live || Some(b) == source {
                continue;
            }
            let text: Rc<str> = Rc::from(self.buffers[b].text.to_string());
            let Some(diff) = self.diff_mut(d) else {
                continue;
            };
            diff.base = Some(text);
            if let Some(path) = &path {
                diff.with = With::File(path.clone());
            }
            diff.stamp = disk;
            diff.stale = modified || disk.is_none();
        }
    }

    /// The files of diffs with other files that no buffer has, to look at
    /// with the others.
    pub(crate) fn diff_files(&self) -> Vec<String> {
        (self.buffers.values())
            .filter_map(|b| b.preview.as_ref())
            .filter_map(|p| Some((p.diff.as_ref()?, p.source_buffer())))
            .filter(|(d, s)| d.stamp.is_some() && self.live_with(d, *s).is_none())
            .filter_map(|(d, _)| match &d.with {
                With::File(path) => Some(path.clone()),
                _ => None,
            })
            .collect()
    }

    /// The file `path` is as `stamp` says: the diffs with it that no buffer
    /// has are stale if it's changed since they read it.
    pub(crate) fn diff_file_checked(
        &mut self,
        path: &str,
        stamp: &Result<crate::requests::FileStamp, crate::requests::IoError>,
    ) {
        let ids: Vec<BufferId> = self.buffers.keys().collect();
        for d in ids {
            let source = self.preview_source(d);
            let Some(diff) = (self.buffers[d].preview.as_ref()).and_then(|p| p.diff.as_ref())
            else {
                continue;
            };
            let here = matches!(&diff.with, With::File(p) if p == path);
            if !here || diff.stamp.is_none() || self.live_with(diff, source).is_some() {
                continue;
            }
            let now = stamp.as_ref().ok().copied();
            if let Some(diff) = self.diff_mut(d)
                && diff.stamp != now
            {
                diff.stale = true;
            }
        }
    }

    /// What a diff's mode line says it's with: `saved`, the other file or
    /// buffer, or git's commit as far back from HEAD as it is now, or its
    /// short hash once it isn't, with where it was asked for if that's not
    /// the same; and `(stale)` once that's changed on disk.
    pub(crate) fn diff_name(&self, p: &Preview) -> String {
        let Some(diff) = &p.diff else {
            return String::new();
        };
        // Git's commit where it is now, and where it was asked for if
        // that's not the same (the user's, 2026-12-30): `HEAD~1 (was HEAD)`.
        let name = match (&diff.with, &diff.commit) {
            (&With::Git(asked), Some((_, Some(back)))) if *back == asked => git_revision(asked),
            (&With::Git(asked), Some((_, Some(back)))) => {
                format!("{} (was {})", git_revision(*back), git_revision(asked))
            }
            (&With::Git(asked), Some((commit, None))) => {
                let short: String = commit.chars().take(7).collect();
                format!("{short} (was {})", git_revision(asked))
            }
            (with, _) => self.with_name(with),
        };
        match diff.stale {
            true => format!("{name} (stale)"),
            false => name,
        }
    }

    /// The file a diff compares with has been read: laid out again. One
    /// that isn't there is empty, so it's all added.
    pub(crate) fn diff_base_read(
        &mut self,
        d: BufferId,
        path: &str,
        result: Result<Vec<u8>, crate::requests::IoError>,
    ) {
        // How the file was as it was read.
        let stamp = self.stamp;
        let Some(p) = self.buffers.get_mut(d).and_then(|b| b.preview.as_mut()) else {
            return;
        };
        let Some(diff) = &mut p.diff else {
            return;
        };
        let own = diff.with == With::Own;
        let base = match result {
            Ok(bytes) if bytes.len() > MOST_PREVIEWED => {
                Err(format!("{path} is too big to compare with: over 15 MB."))
            }
            Ok(bytes) => Ok(crate::encoding::decode(&bytes).0),
            // Its own file, not yet written: all of it is added.
            Err(e) if own && e.kind == crate::requests::IoErrorKind::NotFound => Ok(String::new()),
            Err(e) => Err(format!("Can't read {path} to compare with: {}", e.message)),
        };
        let base = match base {
            Ok(base) => base,
            // Another file that can't be read: the diff closes.
            Err(message) if !own => {
                for w in self.windows_showing(d) {
                    if self.windows.contains_key(w) {
                        let _ = close_preview(self, w);
                    }
                }
                self.message = message;
                return;
            }
            Err(message) => {
                self.message = message;
                String::new()
            }
        };
        diff.base = Some(Rc::from(base));
        diff.stamp = stamp;
        diff.stale = false;
        p.built = None;
        self.lay_out_previews(false);
    }

    /// The line of the text a preview of text was made from, from 0, that
    /// the line at `pos` came from: by its first character that isn't a
    /// table's spacing or rules, which come from nowhere in particular.
    pub(crate) fn preview_source_line(&self, pos: usize) -> Option<usize> {
        let buffer = self.current_buffer_ref();
        let p = buffer.preview.as_ref()?;
        let Source::Text(source) = &p.source else {
            return None;
        };
        let t = &buffer.text;
        let first = (t.bol(pos)..t.eol(pos)).find(|&i| {
            t.char_at(i)
                .is_some_and(|c| !c.is_whitespace() && !"│-".contains(c))
        })?;
        let before = source.chars().take(p.source_pos(first));
        Some(before.filter(|&c| c == '\n').count())
    }

    /// The start of the first line that came from line `line` of the text a
    /// preview of text was made from, or the top.
    pub(crate) fn preview_line_pos(&self, line: usize) -> usize {
        let t = self.text();
        (0..t.line_count())
            .map(|l| t.line_start(l))
            .find(|&start| self.preview_source_line(start) == Some(line))
            .unwrap_or(0)
    }

    /// A new preview buffer named `name` (the name isn't checked).
    pub(crate) fn new_preview(&mut self, name: String, source: Source) -> BufferId {
        let mut buffer = Buffer::new(name, None);
        buffer.read_only = true;
        buffer.preview = Some(Box::new(Preview {
            source,
            built: None,
            map: Vec::new(),
            waiting: None,
            extra: false,
            diff: None,
            tints: Vec::new(),
            hunks: Vec::new(),
        }));
        let b = self.add_buffer(buffer);
        // Laid out to the width already; a table too wide is cut off
        // rather than broken over rows.
        self.buffers[b].wrap = false;
        b
    }

    /// Gives a preview of text new text to show.
    pub(crate) fn set_preview_text(&mut self, b: BufferId, text: &str) {
        if let Some(p) = &mut self.buffers[b].preview {
            p.source = Source::Text(Rc::from(text));
            p.built = None;
        }
    }

    /// The engine for a code block's fence: a language named by its name
    /// (```` ```rust ````) or an extension (```` ```rs ````), in any case.
    fn engine_for_fence(&self, fence: &str) -> Option<Rc<dyn crate::highlight::Engine>> {
        if fence.is_empty() {
            return None;
        }
        let fence = fence.to_lowercase();
        self.languages
            .iter()
            .find(|l| l.name.to_lowercase() == fence || l.extensions.contains(&fence))
            .and_then(|l| l.highlighter.clone())
    }

    /// The windows on the screen showing buffer `b`.
    fn windows_showing(&self, b: BufferId) -> Vec<WindowId> {
        self.all_windows()
            .into_iter()
            .filter(|&w| self.windows[w].buffer == b)
            .collect()
    }

    /// Lays out again each preview on the screen whose source has changed
    /// (or the width), keeping its windows at the same places in the source;
    /// and while the cursor is in a source, moves its previews' cursors to
    /// the same place. After each event, before the windows are adjusted.
    /// For a change in the source, not until there's been none for
    /// [`PAUSE`].
    pub(crate) fn update_previews(&mut self) {
        self.lay_out_previews(true);
    }

    /// When a preview is waiting to be laid out.
    pub(crate) fn preview_wakeup(&self) -> Option<u64> {
        self.preview_due
    }

    pub(crate) fn preview_due(&mut self) {
        if self.preview_due.is_some_and(|due| due <= self.now) {
            self.update_previews();
        }
    }

    /// The current window's preview, if it's behind its source, is brought
    /// up to date: the cursor has gone into it, or it's there and something
    /// else changed the source. From its source, it goes to the cursor
    /// there first, as it would have without the wait.
    pub(crate) fn catch_up_preview(&mut self) {
        let b = self.buffer_id();
        let Some(source) = self.preview_source(b) else {
            return;
        };
        let built = self.buffers[b].preview.as_ref().and_then(|p| p.built);
        if built.is_none_or(|(edits, _)| Some(edits) == self.edits_for(b)) {
            return;
        }
        let current = self.current;
        if let Some((w, _)) = self.focus
            && self.windows.get(w).is_some_and(|w| w.buffer == source)
        {
            self.current = w;
        }
        self.lay_out_previews(false);
        self.current = current;
    }

    /// Previews of the same width can share a buffer (a window split in two,
    /// say); of another, each window has its own, laid out to its width.
    fn part_previews(&mut self) {
        let mut kept: Vec<(BufferId, usize)> = Vec::new();
        for w in self.all_windows() {
            let b = self.windows[w].buffer;
            if self.preview_source(b).is_none() || self.windows[w].width == 0 {
                continue;
            }
            let width = self.text_width(w);
            let of = match kept.iter().find(|&&(k, _)| k == b) {
                Some(&(_, width)) => width,
                None => {
                    // It stays with the window it was laid out for.
                    let built = self.buffers[b].preview.as_ref().and_then(|p| p.built);
                    let fits = |&w: &usize| built.is_some_and(|(_, laid_out)| laid_out == w);
                    let showing = self.windows_showing(b).into_iter();
                    let mut widths = showing
                        .filter(|&x| self.windows[x].width > 0)
                        .map(|x| self.text_width(x));
                    let of = widths.find(fits).unwrap_or(width);
                    kept.push((b, of));
                    of
                }
            };
            if width != of {
                self.own_preview(w);
            }
        }
        self.drop_extra_previews();
    }

    /// Drops the extra previews that no window on any page shows, but not
    /// ones written to a file, or being written.
    fn drop_extra_previews(&mut self) {
        let extra = |b: &Buffer| b.preview.as_ref().is_some_and(|p| p.extra) && b.path.is_none();
        let unused: Vec<BufferId> = self
            .buffers
            .iter()
            .filter(|(id, b)| extra(b) && self.windows.values().all(|w| w.buffer != *id))
            .map(|(id, _)| id)
            .collect();
        if self.pending.is_empty() {
            for b in unused {
                self.buffers.remove(b);
            }
        }
    }

    /// Gives window `w` a buffer of its own for its preview: a copy, at the
    /// same places.
    fn own_preview(&mut self, w: WindowId) {
        let b = self.windows[w].buffer;
        let Some(source) = self.preview_source(b) else {
            return;
        };
        self.end_selection(w);
        self.set_shrunk_from(w, &[]);
        // One no window shows any more, if there is one, of the same kind.
        let with = (self.buffers[b].preview.as_ref())
            .and_then(|p| p.diff.as_ref())
            .map(|d| d.with.clone());
        let unused = self.buffers.iter().find(|(id, x)| {
            let of_it = x.preview.as_ref().is_some_and(|p| {
                p.source_buffer() == Some(source)
                    && p.diff.as_ref().map(|d| &d.with) == with.as_ref()
            });
            of_it && self.windows.values().all(|w| w.buffer != *id)
        });
        let own = match unused.map(|(id, _)| id) {
            Some(id) => id,
            None => {
                let name = self.buffers[b].name.clone();
                let name = self.unique_name(&name);
                let own = match with {
                    Some(with) => self.new_diff(name, source, with),
                    None => self.new_preview(name, Source::Buffer(source)),
                };
                if let Some(p) = &mut self.buffers[own].preview {
                    p.extra = true;
                }
                own
            }
        };
        let from = &self.buffers[b];
        let text = from.text.to_string();
        let (format, styles) = (from.format, from.styles.clone());
        let (mode, previous_mode) = (from.mode, from.previous_mode);
        let p = from.preview.as_ref().expect("a preview");
        let (built, map, base) = (p.built, p.map.clone(), p.diff.clone());
        let (tints, hunks) = (p.tints.clone(), p.hunks.clone());
        let win = &self.windows[w];
        let (dot, top) = (from.pos(win.dot), from.pos(win.top));
        for id in [win.dot, win.top] {
            self.buffers[b].remove_position(id);
        }
        let to = &mut self.buffers[own];
        to.set_text(&text, format);
        (to.styles, to.mode, to.previous_mode) = (styles, mode, previous_mode);
        if let Some(p) = &mut to.preview {
            (p.built, p.map, p.waiting, p.diff) = (built, map, None, base);
            (p.tints, p.hunks) = (tints, hunks);
        }
        let (dot, top) = (to.new_position(dot), to.new_position(top));
        let win = &mut self.windows[w];
        (win.buffer, win.dot, win.top) = (own, dot, top);
        // A diff whose file to compare with isn't read yet reads it for
        // itself too: the read under way is the other's (the user's,
        // 2026-12-30: a session's second window of a diff stayed blank).
        let unread = (self.buffers[own].preview.as_ref())
            .and_then(|p| p.diff.as_ref())
            .is_some_and(|d| d.base.is_none());
        if unread {
            self.read_diff_base(own);
        }
        // It's the same view: nothing was left or entered.
        if let Some((x, f)) = &mut self.focus
            && *x == w
            && *f == b
        {
            *f = own;
        }
    }

    fn lay_out_previews(&mut self, wait: bool) {
        self.follow_wraps();
        self.part_previews();
        self.close_previews_too_big();
        self.preview_due = None;
        let mut shown: Vec<BufferId> = self
            .all_windows()
            .into_iter()
            .map(|w| self.windows[w].buffer)
            .filter(|&b| self.buffers[b].preview.is_some())
            .collect();
        shown.dedup();
        for b in shown {
            // All the windows showing it have the same, but for those
            // squashed.
            let showing = self.windows_showing(b).into_iter();
            let width = showing
                .filter(|&w| self.windows[w].width > 0)
                .map(|w| self.text_width(w))
                .min();
            let Some(width) = width else { continue };
            let Some(p) = &self.buffers[b].preview else {
                continue;
            };
            let (source, edits, text) = match &p.source {
                Source::Text(t) => (None, 0, t.clone()),
                &Source::Buffer(s) => match self.buffers.get(s) {
                    Some(src) if src.load_state == crate::buffer::LoadState::Ready => {
                        let edits = self.edits_for(b).unwrap_or(src.edits);
                        (Some(s), edits, Rc::from(""))
                    }
                    _ => continue,
                },
            };
            // Only the source has changed.
            let changed = p.built.is_some_and(|(e, w)| e != edits && w == width);
            if wait
                && changed
                && let Some(s) = source
            {
                let pause = pause_for(self.buffers[s].text.len());
                let due = match p.waiting {
                    Some((e, due)) if e == edits => due,
                    _ => self.now.saturating_add(pause),
                };
                if due > self.now {
                    self.preview_due = self.preview_due.into_iter().chain([due]).min();
                    if let Some(p) = &mut self.buffers[b].preview {
                        p.waiting = Some((edits, due));
                    }
                    continue;
                }
            }
            if p.built != Some((edits, width)) {
                let mut base_now = None;
                // Side by side, what the source puts in; inline, none.
                let mut put_in = None;
                let layout = if let Some(diff) = &p.diff {
                    // New: a diff, once its file's been read; another buffer
                    // as it is, or another file while a buffer has it, or
                    // as it was if it's gone.
                    if let Some(o) = self.live_with(diff, source) {
                        base_now = Some(Rc::from(self.buffers[o].text.to_string()));
                    }
                    let (Some(base), Some(s)) = (base_now.as_ref().or(diff.base.as_ref()), source)
                    else {
                        continue;
                    };
                    // Each side in its language's colours.
                    let src = &self.buffers[s];
                    let text = src.text.to_string();
                    let engine = self.languages[src.language].highlighter.clone();
                    let kinds =
                        |t: &str| engine.as_ref().map(|e| e.highlight(t)).unwrap_or_default();
                    let (base_kinds, kinds) = (kinds(base), kinds(&text));
                    let flip = diff.flipped;
                    match diff.split {
                        true => {
                            let (layout, tints) =
                                crate::diff::side_by_side(base, &text, &base_kinds, &kinds, flip);
                            put_in = Some((s, tints));
                            layout
                        }
                        false => {
                            put_in = Some((s, Vec::new()));
                            crate::diff::layout(base, &text, &base_kinds, &kinds, flip)
                        }
                    }
                } else {
                    // Parsed by the source's highlighter if it parses
                    // Markdown, so it takes its kinds from the same parse;
                    // else here.
                    let parsed = match source {
                        Some(s) => {
                            let src = &self.buffers[s];
                            src.highlighter
                                .as_ref()
                                .and_then(|h| h.borrow_mut().markdown(&src.text))
                                .unwrap_or_else(|| crate::markdown::parse(&src.text.to_string()))
                        }
                        None => crate::markdown::parse(&text),
                    };
                    let code = |language: &str, code: &str| {
                        self.engine_for_fence(language).map(|e| e.highlight(code))
                    };
                    crate::markdown::layout_parsed(&parsed, width, &code)
                };
                // On the other pages too.
                let windows: Vec<WindowId> = self
                    .windows
                    .iter()
                    .filter(|(_, w)| w.buffer == b)
                    .map(|(w, _)| w)
                    .collect();
                let p = self.buffers[b].preview.as_ref().expect("a preview");
                // The source changed since: where its edits moved them to.
                let moved = |w: WindowId| {
                    let (s, dot, top) = self.windows[w].following.places?;
                    let src = self
                        .buffers
                        .get(s)
                        .filter(|_| changed && Some(s) == source)?;
                    Some((src.pos(dot), src.pos(top)))
                };
                let buffer = &self.buffers[b];
                let places: Vec<[(usize, usize); 2]> = windows
                    .iter()
                    .map(|&w| {
                        let win = &self.windows[w];
                        let at = [win.dot, win.top].map(|x| buffer.pos(x));
                        let [(dot, dot_on), (top, top_on)] = at.map(|x| p.place(x));
                        let (dot, top) = moved(w).unwrap_or((dot, top));
                        [(dot, dot_on), (top, top_on)]
                    })
                    .collect();
                let buffer = &mut self.buffers[b];
                buffer.set_text(&layout.text, buffer.format);
                buffer.styles = layout.styles;
                let p = buffer.preview.as_mut().expect("a preview");
                p.map = layout.source;
                p.tints = layout.tints;
                p.hunks = layout.hunks;
                p.built = Some((edits, width));
                if let (Some(base), Some(d)) = (base_now, &mut p.diff) {
                    d.base = Some(base);
                }
                p.waiting = None;
                for (&w, places) in windows.iter().zip(places) {
                    let p = buffer.preview.as_ref().expect("a preview");
                    let [dot, top] = places.map(|at| p.pos_of_place(at));
                    let win = &self.windows[w];
                    buffer.set_pos(win.dot, dot);
                    buffer.set_pos(win.top, top);
                }
                // Side by side: what the source puts in, by this diff, tinted
                // in it; of diffs gone, no more.
                if let Some((s, tints)) = put_in {
                    let gone: Vec<BufferId> = (self.buffers[s].diff_tints.iter())
                        .map(|&(d, _)| d)
                        .filter(|&d| d == b || !self.buffers.contains_key(d))
                        .collect();
                    let all = &mut self.buffers[s].diff_tints;
                    all.retain(|(d, _)| !gone.contains(d));
                    if !tints.is_empty() {
                        all.push((b, tints));
                    }
                }
                // From a session: where its windows were.
                self.place_restored(b);
            }
            // Following the source's cursor.
            if source.is_none() {
                continue;
            }
            for w in self.windows_showing(b) {
                if self.follows(w, self.current) && !self.windows[w].following.restored {
                    self.follow(w, self.current);
                }
            }
        }
    }

    /// Whether the preview in window `w` goes with its source in window
    /// `from`: beside it, a pane of the same window. One that's a window of
    /// its own (on a narrow screen) goes with the one it was opened from, or
    /// if that's not known (a session), the one above it. No others.
    fn follows(&self, w: WindowId, from: WindowId) -> bool {
        let Some(source) = self.preview_source(self.windows[w].buffer) else {
            return false;
        };
        let on_source = |x: &WindowId| self.windows[*x].buffer == source;
        if !self.windows.contains_key(from) || !on_source(&from) {
            return false;
        }
        let panes = self.panes_of(w);
        if panes.iter().any(on_source) {
            return panes.contains(&from);
        }
        let opened_from = self.windows[w].following.from;
        if let Some(o) = opened_from.filter(|o| self.windows.contains_key(*o)) {
            return self.panes_of(o).contains(&from);
        }
        let above = self.index_of(self.row_of(w)).checked_sub(1);
        above.is_some_and(|i| self.panes_of(self.window_order[i]).contains(&from))
    }

    /// Moves the cursor of preview window `w` to where that of its source's
    /// window `from` is, if that's moved.
    fn follow(&mut self, w: WindowId, from: WindowId) {
        let text = &self.buffers[self.windows[from].buffer];
        let cursor = text.pos(self.windows[from].dot);
        let now = Some((from, text.edits, cursor));
        if self.windows[w].following.followed == now {
            return;
        }
        let (b, dot) = (self.windows[w].buffer, self.windows[w].dot);
        let bol = text.text.bol(cursor);
        if let Some(p) = &self.buffers[b].preview {
            let pos = p.pos_for_cursor(bol, cursor);
            self.buffers[b].set_pos(dot, pos);
            self.windows[w].following.followed = now;
        }
    }

    /// Window `w` stops showing its preview, if it has one.
    pub(crate) fn stop_following(&mut self, w: WindowId) {
        let following = std::mem::take(&mut self.windows[w].following);
        if let Some((s, dot, top)) = following.places
            && let Some(source) = self.buffers.get_mut(s)
        {
            source.remove_position(dot);
            source.remove_position(top);
        }
    }

    /// Keeps where preview window `w` is in its source.
    fn note_places(&mut self, w: WindowId, source: BufferId) {
        let win = &self.windows[w];
        let buffer = &self.buffers[win.buffer];
        let Some(p) = &buffer.preview else { return };
        let dot = p.source_pos(buffer.pos(win.dot));
        let top = p.source_pos(buffer.pos(win.top));
        let source_text = &mut self.buffers[source];
        match win.following.places {
            Some((s, d, t)) if s == source => {
                source_text.set_pos(d, dot);
                source_text.set_pos(t, top);
            }
            _ => {
                let places = (source_text.new_position(dot), source_text.new_position(top));
                self.windows[w].following.places = Some((source, places.0, places.1));
            }
        }
    }

    /// Scrolls the previews that go with the current window, once it's been
    /// placed, so that the cursor's line is straight across from it (as far
    /// down, if they're not the same height), exactly ([`Self::align_window`]).
    /// Only when the cursor or
    /// the source's window has moved: a preview scrolled by itself stays
    /// there until then. Also those of a source scrolled while another
    /// window's current, with the mouse's wheel.
    pub(crate) fn align_previews(&mut self) {
        for w in self.all_windows() {
            let b = self.windows[w].buffer;
            let Some(source) = self.preview_source(b) else {
                continue;
            };
            let Some(edits) = self.edits_for(b) else {
                continue;
            };
            let built = self.buffers[b].preview.as_ref().and_then(|p| p.built);
            if built.is_none_or(|(e, _)| e != edits) {
                continue;
            }
            let scrolled = self.scrolled_source(w, source);
            if std::mem::take(&mut self.windows[w].following.restored) {
                let beside = self.all_windows().into_iter().find(|&x| self.follows(w, x));
                if let Some(x) = beside {
                    let (win, text) = (&self.windows[x], &self.buffers[source]);
                    let (dot, top, height) = (text.pos(win.dot), text.pos(win.top), win.height);
                    let following = &mut self.windows[w].following;
                    following.followed = Some((x, edits, dot));
                    following.aligned = Some((x, edits, dot, top, height));
                }
            }
            let opened = self.windows[w].following.opened;
            let from = opened.unwrap_or(self.current);
            // Or the one it went with last, moved but not by an edit: led by
            // another of its diffs or previews (the user's, 2026-12-31: Diff
            // with HEAD stayed put as Diff with saved moved the file). Not
            // as it's edited in another window, where it holds its place.
            let last = (self.windows[w].following.aligned)
                .filter(|&(x, e, ..)| e == edits && self.windows.contains_key(x))
                .map(|(x, ..)| x)
                .filter(|&x| self.follows(w, x));
            let from = Some(from)
                .filter(|&f| self.follows(w, f))
                .or(scrolled)
                .or(last);
            if let Some(from) = from {
                let (win, text) = (&self.windows[from], &self.buffers[source]);
                let (dot, top, height) = (text.pos(win.dot), text.pos(win.top), win.height);
                let now = Some((from, edits, dot, top, height));
                if self.windows[w].following.aligned != now {
                    // The user's own cursor stays, if it can.
                    if w != self.current {
                        self.follow(w, from);
                    }
                    let row = self.rows_down(self.view(from), top, dot, height);
                    self.align_preview(w, dot, row.unwrap_or(0), height);
                    self.windows[w].following.aligned = now;
                    self.windows[w].following.opened = None;
                    // Moved to go with the source: not to lead it back.
                    let (win, buffer) = (&self.windows[w], &self.buffers[b]);
                    let own = (buffer.pos(win.dot), buffer.pos(win.top));
                    self.windows[w].following.led = Some((edits, own.0, own.1));
                }
            }
            self.note_places(w, source);
        }
    }

    /// New (the user's, 2026-12-28): each preview leads its source as the
    /// source leads it, whichever window is current. When its cursor
    /// moves, the source's window it goes with has its cursor at the same
    /// place, scrolled so that it's straight across from the preview's,
    /// exactly; when it only scrolls, the
    /// source's window scrolls to keep its cursor across from the
    /// preview's. Not where the source has just moved it, or the first time
    /// it's seen.
    pub(crate) fn lead_sources(&mut self) {
        for w in self.all_windows() {
            self.lead_source(w);
        }
    }

    fn lead_source(&mut self, w: WindowId) {
        let b = self.windows[w].buffer;
        let Some(source) = self.preview_source(b) else {
            return;
        };
        let Some(edits) = self.edits_for(b) else {
            return;
        };
        let built = self.buffers[b].preview.as_ref().and_then(|p| p.built);
        if built.is_none_or(|(e, _)| e != edits) {
            return;
        }
        let (dot, top, height) = {
            let (win, buffer) = (&self.windows[w], &self.buffers[b]);
            (buffer.pos(win.dot), buffer.pos(win.top), win.height)
        };
        let now = Some((edits, dot, top));
        let was = std::mem::replace(&mut self.windows[w].following.led, now);
        if was.is_none() || was == now {
            return;
        }
        // The one it followed last first.
        let followed = self.windows[w].following.followed;
        let mut with: Vec<WindowId> = (self.all_windows().into_iter())
            .filter(|&x| self.follows(w, x))
            .collect();
        with.sort_by_key(|&x| !followed.is_some_and(|(f, _, _)| f == x));
        let Some(&x) = with.first() else {
            return;
        };
        let Some(p) = self.buffers[b].preview.as_ref() else {
            return;
        };
        let text = &self.buffers[source];
        // Only scrolled: the source's cursor stays.
        let at_followed = was.is_some_and(|(e, d, _)| (e, d) == (edits, dot));
        let pos = match at_followed {
            true => text.pos(self.windows[x].dot),
            false => p.source_cursor(&self.buffers[b].text, &text.text, dot),
        };
        // Led by a diff, exactly, as the file leads it (the user's,
        // 2026-12-31: the file was let off by an eighth, as by a preview).
        let exact = p.is_diff();
        let row = self.rows_down(self.view(w), top, dot, height).unwrap_or(0);
        let d = self.windows[x].dot;
        self.buffers[source].set_pos(d, pos);
        self.align_window(x, pos, row, height, exact);
        // So the source doesn't lead it back, nor its scrolling scroll it.
        let (win, text) = (&self.windows[x], &self.buffers[source]);
        let (dot, top, height) = (text.pos(win.dot), text.pos(win.top), win.height);
        let following = &mut self.windows[w].following;
        if !at_followed {
            following.followed = Some((x, edits, dot));
        }
        following.aligned = Some((x, edits, dot, top, height));
        self.scrolled_source(w, source);
    }

    /// A source preview window `w` goes with that's been scrolled since this
    /// was last asked, not by an edit moving its text.
    fn scrolled_source(&mut self, w: WindowId, source: BufferId) -> Option<WindowId> {
        let text = &self.buffers[source];
        let tops: Vec<(WindowId, u64, usize)> = self
            .all_windows()
            .into_iter()
            .filter(|&x| self.follows(w, x))
            .map(|x| (x, text.edits, text.pos(self.windows[x].top)))
            .collect();
        let before = &self.windows[w].following.tops;
        let moved = |&&(x, edits, top): &&(WindowId, u64, usize)| {
            let was = before.iter().find(|b| (b.0, b.1) == (x, edits));
            was.is_some_and(|b| b.2 != top)
        };
        let scrolled = tops.iter().find(moved).map(|t| t.0);
        self.windows[w].following.tops = tops;
        scrolled
    }

    /// Scrolls preview window `w` so that what's at `cursor` in its source is
    /// about as far down it as `row` is in a window of `of` rows. Its own
    /// cursor stays in view.
    fn align_preview(&mut self, w: WindowId, cursor: usize, row: usize, of: usize) {
        let buffer = &self.buffers[self.windows[w].buffer];
        let Some((p, source)) = buffer
            .preview
            .as_ref()
            .zip(self.preview_source(self.windows[w].buffer))
        else {
            return;
        };
        let pos = p.pos_for_cursor(self.buffers[source].text.bol(cursor), cursor);
        let exact = p.is_diff();
        self.align_window(w, pos, row, of, exact);
    }

    /// Scrolls window `w` so that `pos` is about as far down it as `row` is
    /// in a window of `of` rows: `exact`ly for a diff and its file, either
    /// leading, else, for a Markdown preview and its file, give or take an
    /// eighth of it, so that, as its rows aren't its source's, it
    /// moves less: on 11 of 30 moves down a document of short parts in a
    /// test, against 20 (the user's, 2026-12-30; from 2026-12-29 exactly
    /// too, which jumped about too much).
    /// Near the start, it can scroll its own first lines off to be level.
    /// Its own cursor stays in view.
    fn align_window(&mut self, w: WindowId, pos: usize, row: usize, of: usize, exact: bool) {
        let (v, win) = (self.view(w), &self.windows[w]);
        if win.height == 0 || win.width == 0 || of == 0 {
            return;
        }
        let height = win.height;
        let row = row * height / of;
        let buffer = &self.buffers[win.buffer];
        let (dot, top) = (buffer.pos(win.dot), buffer.pos(win.top));
        let now = self.rows_down(v, top, pos, height);
        // A Markdown preview give or take an eighth of the window, as its
        // rows aren't its source's, so it doesn't jump at every line (the
        // user's, 2026-12-30, back as it was until 2026-12-29); a diff
        // exactly.
        let slack = if exact { 0 } else { height / 8 };
        if now.is_some_and(|n| n.abs_diff(row) <= slack) {
            return;
        }
        let mut top = self.row_at(v, pos).start;
        for _ in 0..row {
            match self.previous_row(v, top) {
                Some(p) => top = p,
                None => break,
            }
        }
        let mut seen = dot;
        if self.rows_down(v, top, dot, height).is_none() {
            // The first row, or the last if it's below that.
            seen = top;
            for _ in 1..if dot > top { height } else { 0 } {
                match self.next_row(v, seen) {
                    Some(n) => seen = n,
                    None => break,
                }
            }
        }
        let (b, t, d) = (win.buffer, win.top, win.dot);
        self.buffers[b].set_pos(t, top);
        self.buffers[b].set_pos(d, seen);
    }

    /// The buffer `b` is a preview of, if it's one and that's still there.
    pub(crate) fn preview_source(&self, b: BufferId) -> Option<BufferId> {
        self.buffers[b]
            .preview
            .as_ref()
            .and_then(|p| p.source_buffer())
            .filter(|&s| self.buffers.contains_key(s))
    }

    /// Diffs wrap as their files do (the user's, 2026-12-31: a diff copied
    /// its file's when it opened, and kept to it).
    pub(crate) fn follow_wraps(&mut self) {
        let diffs: Vec<(BufferId, BufferId)> = (self.buffers.iter())
            .filter_map(|(d, b)| {
                let p = b.preview.as_ref().filter(|p| p.is_diff())?;
                Some((d, p.source_buffer()?))
            })
            .collect();
        for (d, source) in diffs {
            if let Some(wrap) = self.buffers.get(source).map(|s| s.wrap) {
                self.buffers[d].wrap = wrap;
            }
        }
    }

    /// What previews and diffs from `b` are of: `b`, or if it's a diff or a
    /// preview, its file or buffer; none from help or the buffer list.
    pub(crate) fn source_of(&self, b: BufferId) -> Option<BufferId> {
        match self.buffers[b].preview {
            Some(_) => self.preview_source(b),
            None => Some(b),
        }
    }

    /// Whether the current buffer is a preview of a buffer.
    pub(crate) fn in_preview(&self) -> bool {
        self.current_buffer_ref()
            .preview
            .as_ref()
            .is_some_and(|p| p.source_buffer().is_some())
    }

    /// Return in a preview: the same place in the source, in a window on
    /// the screen showing it, else in this window.
    pub(crate) fn preview_to_source(&mut self) -> CommandResult {
        let b = self.buffer_id();
        let Some(p) = &self.buffers[b].preview else {
            return Ok(());
        };
        let Some(source) = p.source_buffer() else {
            return Ok(());
        };
        if !self.buffers.contains_key(source) {
            return Err(CommandError::msg("Its source is gone."));
        }
        // Not moved from where it followed the source to: exactly back.
        let text = &self.buffers[source];
        let followed = self.windows[self.current].following.followed;
        let back = followed.filter(|&(_, edits, cursor)| {
            edits == text.edits && p.pos_for_cursor(text.text.bol(cursor), cursor) == self.dot()
        });
        let shown = &self.buffers[b].text;
        let pos = back.map_or_else(
            || p.source_cursor(shown, &text.text, self.dot()),
            |(_, _, c)| c,
        );
        // New: the ones it goes with first, and of those the one it followed
        // last.
        let mut showing = self.windows_showing(source);
        showing.sort_by_key(|&w| {
            let last = followed.is_some_and(|(f, _, _)| f == w);
            (!self.follows(self.current, w), !last)
        });
        match showing.first() {
            // One it leads is already there (`lead_sources`).
            Some(&w) if self.follows(self.current, w) => {
                self.current = w;
                return Ok(());
            }
            Some(&w) => self.current = w,
            None => self.show_buffer(self.current, source),
        }
        self.set_dot(pos);
        Ok(())
    }
}

/// `bp`: opens a preview of the current buffer's file beside it and goes to
/// it, at the same place.
pub(crate) fn preview_command(e: &mut Editor) -> CommandResult {
    // Always of the file, from it or from one of its diffs or previews, and
    // another each time, just to the right of the pane it's asked for from;
    // `q` closes one (the user's, 2026-12-30: this closed it).
    let b = e.source_of(e.buffer_id()).ok_or_else(CommandError::bell)?;
    let language = &e.languages[e.buffers[b].language];
    if !language.preview {
        let name = language.name.clone();
        return Err(CommandError::msg(format!("{name} has no preview.")));
    }
    let buffer = &e.buffers[b];
    if buffer.text.len_bytes() > MOST_PREVIEWED {
        let name = buffer.name.clone();
        return Err(CommandError::msg(format!(
            "{name} is too big to preview: over 15 MB."
        )));
    }
    let after = to_source(e, b);
    let p = e.preview_buffer(b);
    open_from(e, p, after)
}

/// New: `diff_with_file` opens a new diff of the current buffer with its
/// file beside it, as `preview` opens a preview; from a diff or a preview,
/// of its file (`q` closes one; this did, the user's, 2026-12-30).
pub(crate) fn diff_command(e: &mut Editor) -> CommandResult {
    // From a diff or a preview, of its file (a preview's said it had none).
    let b = e.source_of(e.buffer_id()).ok_or_else(CommandError::bell)?;
    let buffer = &e.buffers[b];
    if buffer.path.is_none() {
        let name = buffer.name.clone();
        return Err(CommandError::msg(format!(
            "{name} has no file to compare with."
        )));
    }
    if buffer.text.len_bytes() > MOST_PREVIEWED {
        let name = buffer.name.clone();
        return Err(CommandError::msg(format!(
            "{name} is too big to compare: over 15 MB."
        )));
    }
    open_diff(e, b, With::Own)
}

/// New: `reread_diff` (`bdr`, the user's, 2026-12-30): the diff here, or
/// from a file, all the diffs beside it (the user's, the same day: it was
/// the last gone into), read what they compare with again, as it is now:
/// git's as many commits back as was first asked. Their only way to, but
/// for another buffer, which they always have as it is.
pub(crate) fn reread_diff(e: &mut Editor) -> CommandResult {
    let windows = match e.is_diff_window(e.current) {
        true => vec![e.current],
        false => e.diffs_beside(e.current),
    };
    if windows.is_empty() {
        let name = e.buffers[e.buffer_id()].name.clone();
        return Err(CommandError::msg(format!(
            "{name} has no diff open beside it: the Diff menu, bd, opens one."
        )));
    }
    let mut diffs: Vec<BufferId> = windows.iter().map(|&w| e.windows[w].buffer).collect();
    diffs.dedup();
    let (mut read, mut live) = (Vec::new(), Vec::new());
    for d in diffs {
        let source = e.preview_source(d);
        let Some(p) = e.buffers[d].preview.as_ref() else {
            continue;
        };
        let Some(diff) = &p.diff else {
            continue;
        };
        if e.live_with(diff, source).is_some() {
            live.push(e.diff_name(p));
            continue;
        }
        read.push(match &diff.with {
            With::Own => "the saved file".to_string(),
            With::File(path) => crate::windows::name_for_path(path).to_string(),
            &With::Git(back) => format!("git's, at {}", git_revision(back)),
            With::From(from) => format!("git's, from {}", commit_name(&from.of, 7)),
            With::Buffer(_) => e.diff_name(p),
        });
        e.read_diff_base(d);
    }
    let message = match (read.as_slice(), live.as_slice()) {
        ([], [name]) => format!("The diff is with {name} as it is: nothing to read."),
        ([], _) => "The diffs are with buffers as they are: nothing to read.".to_string(),
        ([what], []) => format!("Compared again with {what}, as it is now."),
        (read, []) => format!("Compared {} diffs again, as they are now.", read.len()),
        (read, live) => format!(
            "Compared {} again, as they are now; {} with buffers as they are.",
            read.len(),
            live.len()
        ),
    };
    e.set_message(&message);
    Ok(())
}

/// New: `toggle_diff_view` (`bdt`) shows the diff in this window, or the
/// one beside it, side by side or inline, as it isn't (the user's,
/// 2026-12-28).
pub(crate) fn toggle_diff_view(e: &mut Editor) -> CommandResult {
    let Some(w) = e.diff_window_for(e.current) else {
        let name = e.buffers[e.buffer_id()].name.clone();
        return Err(CommandError::msg(format!(
            "{name} has no diff open beside it: the Diff menu, bd, opens one."
        )));
    };
    // Side by side is for a single diff (the user's, 2026-12-30).
    let file = match e.is_diff_window(w) {
        true => e.file_of_diff(w),
        false => Some(e.current),
    };
    let several = file.map_or(0, |f| e.diffs_beside(f).len());
    if several > 1 && !e.is_side_by_side(e.windows[w].buffer) {
        return Err(CommandError::msg(format!(
            "Side by side is for a single diff: there are {several} here. q in one closes it."
        )));
    }
    // Shown in another window too: this one its own, so only it changes.
    if e.windows_showing(e.windows[w].buffer).len() > 1 {
        e.own_preview(w);
    }
    let d = e.windows[w].buffer;
    let Some(p) = e.buffers[d].preview.as_mut() else {
        return Err(CommandError::bell());
    };
    let Some(diff) = &mut p.diff else {
        return Err(CommandError::bell());
    };
    diff.split = !diff.split;
    // New diffs open as this one now is.
    e.diffs_side_by_side = diff.split;
    p.built = None;
    e.lay_out_previews(false);
    Ok(())
}

/// New: `swap_diffs` (`bdw`, the user's, 2026-12-30; flip_diffs till
/// 2026-12-31, Swap old and new in the menu): the diffs beside
/// this window, or the one this diff's beside, read the other way, from the
/// buffer to what it's compared with: the buffer's own lines red and the
/// other's green, side by side too, so the older reads left. All of them at
/// once, as some flipped and some not would confuse; other windows' as
/// they are (the user's, the same day: it was every window's). A new diff
/// beside them opens as they are; in a window with none, not flipped.
pub(crate) fn swap_diffs(e: &mut Editor) -> CommandResult {
    let file = match e.is_diff_window(e.current) {
        true => e.file_of_diff(e.current),
        false => Some(e.current),
    };
    let windows = file.map(|f| e.diffs_beside(f)).unwrap_or_default();
    if windows.is_empty() {
        let name = e.buffers[e.buffer_id()].name.clone();
        return Err(CommandError::msg(format!(
            "{name} has no diff open beside it: the Diff menu, bd, opens one."
        )));
    }
    let flipped = !windows.iter().all(|&w| e.is_flipped(e.windows[w].buffer));
    for w in windows {
        // Shown in another window too: this one its own, so only it changes.
        if e.windows_showing(e.windows[w].buffer).len() > 1 {
            e.own_preview(w);
        }
        let d = e.windows[w].buffer;
        if let Some(p) = e.buffers[d].preview.as_mut() {
            if let Some(diff) = p.diff.as_mut() {
                diff.flipped = flipped;
            }
            p.built = None;
        }
    }
    e.lay_out_previews(false);
    e.set_message(match flipped {
        true => "Diffs here swapped: this file the old, what it's compared with the new.",
        false => "Diffs here as they were: this file the new, what it's compared with the old.",
    });
    Ok(())
}

/// New: `next_change` (`bdn`) and `previous_change` (`bdp`): the cursor to
/// the start of the next or the previous run of changes of the diff here,
/// or beside this file, by lines (the user's, 2026-12-29). One that only
/// takes out is, in the file, at the line after it.
pub(crate) fn next_change(e: &mut Editor) -> CommandResult {
    go_to_change(e, true)
}

pub(crate) fn previous_change(e: &mut Editor) -> CommandResult {
    go_to_change(e, false)
}

fn go_to_change(e: &mut Editor, forward: bool) -> CommandResult {
    let Some((hunks, _)) = e.hunks_in(e.current) else {
        let name = e.buffers[e.buffer_id()].name.clone();
        return Err(CommandError::msg(format!(
            "{name} has no diff open beside it: the Diff menu, bd, opens one."
        )));
    };
    if hunks.is_empty() {
        return Err(CommandError::msg("No changes."));
    }
    let text = &e.buffers[e.buffer_id()].text;
    let line = |pos: usize| text.line_of(pos.min(text.len()));
    let here = line(e.dot());
    let mut starts = hunks.iter().map(|(r, _)| r.start.min(text.len()));
    let to = match forward {
        true => starts.find(|&s| line(s) > here),
        false => starts.rev().find(|&s| line(s) < here),
    };
    let Some(to) = to else {
        let which = if forward { "below" } else { "above" };
        return Err(CommandError::msg(format!("No more changes {which}.")));
    };
    let to = text.line_start(line(to));
    e.set_dot(to);
    Ok(())
}

/// New: `compare_with_file` asks for a file to compare the current buffer
/// with, in a diff beside it, as `diff_with_file` compares it with its own
/// (the user's, 2026-12-28). From a diff or a preview, of its buffer; not
/// of help.
pub(crate) fn compare_command(e: &mut Editor) -> CommandResult {
    let b = e.buffer_id();
    let source = match e.buffers[b].preview {
        Some(_) => e.preview_source(b).ok_or_else(CommandError::bell)?,
        None => b,
    };
    e.ask(
        "Compare with file: ",
        crate::prompt::Purpose::CompareWith(source),
    );
    Ok(())
}

/// The file to compare `source` with: a diff of them opens beside it, in
/// place of the one there, if there is one.
pub(crate) fn compare_answer(e: &mut Editor, source: BufferId, answer: &str) -> CommandResult {
    if answer.is_empty() {
        return Err(CommandError::msg("Aborted."));
    }
    if !e.buffers.contains_key(source) {
        return Err(CommandError::bell());
    }
    let with = e.with_for(source, answer);
    open_diff(e, source, with)
}

/// New: `compare_with_buffer` (`bdb`) asks for a buffer to compare the
/// current one with, as `compare_with_file` does for a file, so one with no
/// file can be compared with (the user's, 2026-12-30). From a diff or a
/// preview, of its buffer.
pub(crate) fn compare_buffer_command(e: &mut Editor) -> CommandResult {
    let b = e.buffer_id();
    let source = match e.buffers[b].preview {
        Some(_) => e.preview_source(b).ok_or_else(CommandError::bell)?,
        None => b,
    };
    e.ask(
        "Compare with buffer: ",
        crate::prompt::Purpose::CompareWithBuffer(source),
    );
    Ok(())
}

/// The buffer to compare `source` with: a diff of them, live as either
/// changes, opens beside it. Not itself, nor a preview, nor one not there.
pub(crate) fn compare_buffer_answer(
    e: &mut Editor,
    source: BufferId,
    answer: &str,
) -> CommandResult {
    if answer.is_empty() {
        return Err(CommandError::msg("Aborted."));
    }
    if !e.buffers.contains_key(source) {
        return Err(CommandError::bell());
    }
    let Some(other) = e.buffer_named(answer) else {
        return Err(CommandError::msg(format!("No buffer named {answer}.")));
    };
    if other == source {
        return Err(CommandError::msg(format!(
            "{answer} is the buffer to compare: another, to compare it with."
        )));
    }
    if e.buffers[other].preview.is_some() {
        return Err(CommandError::msg(format!(
            "{answer} is a preview: a buffer of text, to compare with."
        )));
    }
    open_diff(e, source, With::Buffer(other))
}

/// New: `diff_with_git` (`bdg`) asks which commit to compare the current
/// buffer with its file as git has it then, in a diff beside it, as
/// `diff_with_file` compares it with the saved one (the user's,
/// 2026-12-29). Where there are menus, one of the commits that changed the
/// file, once git has listed them (the user's, 2027-01-01), which what's
/// typed searches; or a number of commits back from HEAD. From a diff or a
/// preview, of its buffer.
pub(crate) fn git_command(e: &mut Editor) -> CommandResult {
    let b = e.buffer_id();
    let source = match e.buffers[b].preview {
        Some(_) => e.preview_source(b).ok_or_else(CommandError::bell)?,
        None => b,
    };
    if e.buffers[source].path.is_none() {
        let name = e.buffers[source].name.clone();
        return Err(CommandError::msg(format!(
            "{name} has no file to compare with."
        )));
    }
    e.ask(
        "Commit to compare with, or commits back [0]: ",
        crate::prompt::Purpose::DiffWithGit(source),
    );
    e.git_commits.clear();
    let id = e.new_request_id();
    let path = e.buffers[source].path.clone().unwrap_or_default();
    e.requests
        .push(crate::requests::Request::GitLog { id, path });
    (e.pending).insert(id, crate::editor::Pending::GitLog { source });
    Ok(())
}

/// The commits that changed `source`'s file: while `bdg`'s question is
/// still asked, where there are menus, a menu of them, the newest first
/// and selected, after HEAD for the changes not committed (the user's,
/// 2027-01-01: the newest commit's copy is HEAD's, so a diff with it shows
/// only those). With none, or no git, it's as it was: a number of commits
/// back.
pub(crate) fn git_log_read(
    e: &mut Editor,
    source: BufferId,
    result: Result<Vec<crate::requests::GitLogEntry>, crate::requests::IoError>,
) {
    let Ok(log) = result else {
        return;
    };
    let menus = (e.prompt.as_ref()).is_some_and(|p| e.bindings.settings(p.return_mode).menu);
    let asked = |p: &crate::prompt::Prompt| matches!(p.purpose, crate::prompt::Purpose::DiffWithGit(s) if s == source);
    if let Some(p) = e.prompt.as_mut().filter(|p| asked(p))
        && menus
        && !log.is_empty()
    {
        let commits = log.iter().map(|c| commit_name(c, usize::MAX));
        p.choices = std::iter::once(UNCOMMITTED.to_string())
            .chain(commits)
            .collect();
        (p.current, p.anywhere) = (1, true);
    }
    e.git_commits = log;
}

/// How many commits back from HEAD `typed` says: nothing is HEAD itself,
/// and `HEAD~2` or `~2` are as good as `2`; not a commit's hash, of seven
/// characters or more, even if all digits.
pub(crate) fn commits_back(typed: &str) -> Option<usize> {
    let typed = typed.trim();
    let digits = match typed.get(..4) {
        Some(head) if head.eq_ignore_ascii_case("HEAD") => &typed[4..],
        _ => typed,
    };
    let digits = digits.strip_prefix('~').unwrap_or(digits);
    match digits {
        "" => Some(0),
        _ if digits.len() >= 7 && digits.len() == typed.len() => None,
        _ => digits.parse().ok(),
    }
}

/// Which commit to compare `source` with: from one that changed its file,
/// by its hash, the file as it was just before it; or as many as the answer
/// says back from HEAD ([`commits_back`]).
pub(crate) fn git_answer(e: &mut Editor, source: BufferId, answer: &str) -> CommandResult {
    let typed = answer.trim();
    if !e.buffers.contains_key(source) || e.buffers[source].path.is_none() {
        return Err(CommandError::bell());
    }
    if typed == UNCOMMITTED {
        return open_diff(e, source, With::Git(0));
    }
    if let Some(back) = commits_back(typed) {
        return open_diff(e, source, With::Git(back));
    }
    let hash = typed
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_lowercase();
    let found = (e.git_commits.iter()).position(|c| hash.len() >= 4 && c.commit.starts_with(&hash));
    match found {
        Some(i) => {
            let from = FromCommit {
                of: e.git_commits[i].clone(),
                before: e.git_commits.get(i + 1).cloned(),
            };
            open_diff(e, source, With::From(Box::new(from)))
        }
        None => {
            let name = e.buffers[source].name.clone();
            Err(CommandError::msg(format!(
                "{typed} isn't a commit that changed {name}, nor a number of commits back."
            )))
        }
    }
}

/// Opens a new diff of `source` with `with` beside it, with any others
/// there, even one with the same, which may be stale (the user's,
/// 2026-12-30: it took the place of the one there, so a file had only one,
/// and `bdd`, as `bds` was, closed it); from a diff, beside the file it's of.
fn open_diff(e: &mut Editor, source: BufferId, with: With) -> CommandResult {
    let buffer = &e.buffers[source];
    if buffer.text.len_bytes() > MOST_PREVIEWED {
        let name = buffer.name.clone();
        return Err(CommandError::msg(format!(
            "{name} is too big to compare: over 15 MB."
        )));
    }
    if matches!(with, With::Own | With::Git(_) | With::From(_)) && e.buffers[source].path.is_none()
    {
        return Err(CommandError::bell());
    }
    let after = to_source(e, source);
    // Beside others, all inline: side by side is for a single diff (the
    // user's, 2026-12-30). New ones on their own still open as the last
    // `bdt` left one.
    let others = !e.diffs_beside(e.current).is_empty();
    if others {
        e.diffs_inline(e.current);
    }
    let split = e.diffs_side_by_side && !others;
    // Flipped as the others beside it are, else not (the user's, 2026-12-30).
    let flipped = (e.diffs_beside(e.current).iter()).any(|&w| e.is_flipped(e.windows[w].buffer));
    let d = e.diff_buffer_new(source, with, split, flipped, true);
    open_from(e, d, after)
}

/// From a diff or a preview of `source`, to the window it's beside, showing
/// `source`, or else `source` in its place: the pane asked from, if one of
/// that window's, for the new one to go just to the right of (the user's,
/// 2026-12-30: previews and diffs open to the right of the pane they're
/// asked for from). From one in a window of its own (a narrow screen), the
/// new one goes beside the file.
fn to_source(e: &mut Editor, source: BufferId) -> Option<WindowId> {
    let here = e.current;
    if e.windows[here].buffer == source {
        return None;
    }
    let mut all = e.all_windows().into_iter();
    match all.find(|&x| e.follows(here, x)) {
        Some(x) => {
            e.current = x;
            e.panes_of(x).contains(&here).then_some(here)
        }
        None => {
            e.show_buffer(here, source);
            None
        }
    }
}

/// Opens preview or diff `p` of the current window's buffer just to the
/// right of `after`, if given, else beside it.
fn open_from(e: &mut Editor, p: BufferId, after: Option<WindowId>) -> CommandResult {
    match after {
        Some(after) => open_after(e, p, after),
        None => open_beside(e, p),
    }
}

/// Shows preview buffer `p` of the current window's buffer beside it, and
/// goes to it.
fn open_beside(e: &mut Editor, p: BufferId) -> CommandResult {
    open_after(e, p, e.current)
}

/// Preview or diff `p` of the current window's buffer, in a pane just to
/// the right of `after`, the window or one of its panes.
fn open_after(e: &mut Editor, p: BufferId, after: WindowId) -> CommandResult {
    // New: in a pane just to the right of `after` (the source's, or a diff
    // or preview beside it), half its width; on a screen too narrow for
    // that, a window below. Then all the window's panes as wide, as `pq`
    // does, so more fit (the user's, 2026-12-30: a file has several diffs,
    // and a preview with them, the same).
    let source_window = e.current;
    let w = match e.split_pane(after) {
        Ok(w) => w,
        Err(_) => {
            let w = e
                .split_with_room()
                .map_err(|_| CommandError::msg("No room for a preview!"))?;
            // Only the new one there: the window below began as a copy of
            // this one's panes, the new one in the first only.
            for x in e.panes_of(w).into_iter().filter(|&x| x != w) {
                e.close_pane(x);
            }
            w
        }
    };
    e.show_one_buffer(w, p);
    e.current = source_window;
    // Built now, and placed at the cursor, while that's still in the source.
    e.windows[w].following.opened = Some(source_window);
    e.windows[w].following.from = Some(source_window);
    // All the window's panes alike, as `pq`, spare columns to the left.
    let panes = e.panes_of(source_window);
    if panes.contains(&w) {
        let n = panes.len();
        let each = panes.iter().map(|&x| e.windows[x].width).sum::<usize>();
        for (k, &x) in panes.iter().enumerate() {
            let win = &mut e.windows[x];
            win.width = each / n + usize::from(k < each % n);
            win.narrowed.clear();
        }
    }
    e.lay_out_previews(false);
    if let Some(message) = e.view_message(p, true) {
        e.set_message(&message);
    }
    e.current = w;
    Ok(())
}

impl Editor {
    /// Closes the previews of files grown past [`MOST_PREVIEWED`] since
    /// they were opened, before they're laid out again (the user's: a 14 MB
    /// file previewed, then doubled).
    fn close_previews_too_big(&mut self) {
        let too_big: Vec<(WindowId, String)> = self
            .all_windows()
            .into_iter()
            .filter_map(|w| {
                let p = self.buffers[self.windows[w].buffer].preview.as_ref()?;
                let source = self.buffers.get(p.source_buffer()?)?;
                (source.text.len_bytes() > MOST_PREVIEWED).then(|| (w, source.name.clone()))
            })
            .collect();
        for (w, name) in too_big {
            if self.windows.contains_key(w) && close_preview(self, w).is_ok() {
                self.set_message(&format!(
                    "{name} is too big to preview now: over 15 MB, so its preview closed."
                ));
            }
        }
    }
}

pub(crate) fn close_preview(e: &mut Editor, w: WindowId) -> CommandResult {
    if e.panes_of(w).len() > 1 {
        e.close_pane(w);
        Ok(())
    } else if e.window_order.len() > 1 {
        e.delete_window(w)
    } else {
        // The only window: it shows the source instead.
        let source = e.buffers[e.windows[w].buffer]
            .preview
            .as_ref()
            .and_then(|p| p.source_buffer())
            .filter(|&s| e.buffers.contains_key(s));
        match source {
            Some(s) => {
                e.show_buffer(w, s);
                Ok(())
            }
            None => Err(CommandError::msg("Can't delete window!")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_waits_longer_only_past_what_has_a_preview() {
        assert_eq!(pause_for(MOST_PREVIEWED), PAUSE);
        assert_eq!(pause_for(MOST_PREVIEWED + 1), BIG_PAUSE);
    }
}
