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
//! Help and the buffer list are previews too, of Markdown Zilch makes, so
//! they fit the screen's width.

use crate::buffer::{Buffer, BufferId};
use crate::commands::{CommandError, CommandResult};
use crate::editor::Editor;
use crate::window::WindowId;
use std::rc::Rc;

/// How long after its source's last change a preview is laid out again, in
/// milliseconds.
pub const PAUSE: u64 = 150;

/// What a preview shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    Buffer(BufferId),
    /// Markdown Zilch makes (help, the buffer list).
    Text(Rc<str>),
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
    /// The source's `edits` and cursor when its previews last followed it.
    followed: Option<(u64, usize)>,
}

impl Preview {
    /// The buffer it shows, unless it shows text built in.
    pub fn source_buffer(&self) -> Option<BufferId> {
        match self.source {
            Source::Buffer(b) => Some(b),
            Source::Text(_) => None,
        }
    }

    /// The first character that comes from `src` or after it in the source.
    fn pos_for(&self, src: usize) -> usize {
        self.map
            .iter()
            .position(|&s| s >= src)
            .unwrap_or(self.map.len())
    }

    /// Where the character at `pos` came from in the source.
    fn source_pos(&self, pos: usize) -> usize {
        self.map.get(pos).or(self.map.last()).copied().unwrap_or(0)
    }
}

impl Editor {
    /// The preview buffer of `source`, made if there isn't one.
    pub(crate) fn preview_buffer(&mut self, source: BufferId) -> BufferId {
        if let Some((id, _)) = self.buffers.iter().find(|(_, b)| {
            b.preview
                .as_ref()
                .is_some_and(|p| p.source == Source::Buffer(source))
        }) {
            return id;
        }
        let name = self.unique_name(&format!("{} preview", self.buffers[source].name));
        self.new_preview(name, Source::Buffer(source))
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
            followed: None,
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
        if built.is_none_or(|(edits, _)| edits == self.buffers[source].edits) {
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

    fn lay_out_previews(&mut self, wait: bool) {
        self.preview_due = None;
        let mut shown: Vec<BufferId> = self
            .all_windows()
            .into_iter()
            .map(|w| self.windows[w].buffer)
            .filter(|&b| self.buffers[b].preview.is_some())
            .collect();
        shown.dedup();
        for b in shown {
            // Laid out for the narrowest window showing it (new: a pane).
            let width = self
                .windows_showing(b)
                .iter()
                .map(|&w| self.text_width(w))
                .min()
                .unwrap_or(self.width as usize);
            let Some(p) = &self.buffers[b].preview else {
                continue;
            };
            let (source, edits, text) = match &p.source {
                Source::Text(t) => (None, 0, t.clone()),
                &Source::Buffer(s) => match self.buffers.get(s) {
                    Some(src) if src.load_state == crate::buffer::LoadState::Ready => {
                        (Some(s), src.edits, Rc::from(""))
                    }
                    _ => continue,
                },
            };
            // Only the source has changed.
            let changed = p.built.is_some_and(|(e, w)| e != edits && w == width);
            if wait && changed && source.is_some() {
                let due = match p.waiting {
                    Some((e, due)) if e == edits => due,
                    _ => self.now.saturating_add(PAUSE),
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
                // Parsed by the source's highlighter if it parses Markdown,
                // so it takes its kinds from the same parse; else here.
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
                let layout = crate::markdown::layout_parsed(&parsed, width, &code);
                let windows = self.windows_showing(b);
                let buffer = &mut self.buffers[b];
                let p = buffer.preview.as_ref().expect("a preview");
                let places: Vec<(usize, usize)> = windows
                    .iter()
                    .map(|&w| {
                        let win = &self.windows[w];
                        (
                            p.source_pos(buffer.pos(win.dot)),
                            p.source_pos(buffer.pos(win.top)),
                        )
                    })
                    .collect();
                buffer.set_text(&layout.text, buffer.format);
                buffer.styles = layout.styles;
                let p = buffer.preview.as_mut().expect("a preview");
                p.map = layout.source;
                p.built = Some((edits, width));
                p.waiting = None;
                for (&w, (dot, top)) in windows.iter().zip(places) {
                    let p = buffer.preview.as_ref().expect("a preview");
                    let (dot, top) = (p.pos_for(dot), p.pos_for(top));
                    let win = &self.windows[w];
                    buffer.set_pos(win.dot, dot);
                    buffer.set_pos(win.top, top);
                }
                // From a session: where its windows were.
                self.place_restored(b);
            }
            // Following the source's cursor.
            if let Some(source) = source
                && self.windows[self.current].buffer == source
            {
                let cursor = self.buffers[source].pos(self.windows[self.current].dot);
                let buffer = &mut self.buffers[b];
                let p = buffer.preview.as_mut().expect("a preview");
                if p.followed != Some((edits, cursor)) {
                    p.followed = Some((edits, cursor));
                    let pos = p.pos_for(cursor);
                    for w in self.windows_showing(b) {
                        let dot = self.windows[w].dot;
                        self.buffers[b].set_pos(dot, pos);
                    }
                }
            }
        }
    }

    /// The buffer `b` is a preview of, if it's one and that's still there.
    pub(crate) fn preview_source(&self, b: BufferId) -> Option<BufferId> {
        self.buffers[b]
            .preview
            .as_ref()
            .and_then(|p| p.source_buffer())
            .filter(|&s| self.buffers.contains_key(s))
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
        let pos = p.source_pos(self.dot());
        // New: with panes, the source's beside the preview first, the one
        // it followed last.
        let followed = p.followed.map(|(_, cursor)| cursor);
        let here = self.panes_of(self.current);
        let mut showing = self.windows_showing(source);
        showing.sort_by_key(|&w| {
            let at = self.buffers[source].pos(self.windows[w].dot);
            (!here.contains(&w), Some(at) != followed)
        });
        match showing.first() {
            Some(&w) => self.current = w,
            None => self.current = self.show_buffer(self.current, source),
        }
        self.set_dot(pos);
        Ok(())
    }
}

/// `xp`: opens a preview of the current buffer below its window and goes to
/// it, at the same place; or closes it if it's open; in a preview, closes
/// that.
pub(crate) fn preview_command(e: &mut Editor) -> CommandResult {
    let b = e.buffer_id();
    if e.in_preview() {
        return close_preview(e, e.current);
    }
    let language = &e.languages[e.buffers[b].language];
    if !language.preview {
        let name = language.name.clone();
        return Err(CommandError::msg(format!("{name} has no preview.")));
    }
    let p = e.preview_buffer(b);
    if let Some(&w) = e.windows_showing(p).first() {
        return close_preview(e, w);
    }
    // New: in a pane to the right of the source's, half its width; on a
    // screen too narrow for that, a window below.
    let source_window = e.current;
    let w = match e.split_pane(source_window) {
        Ok(w) => w,
        Err(_) => e
            .split_with_room(false)
            .map_err(|_| CommandError::msg("No room for a preview!"))?,
    };
    e.show_one_buffer(w, p);
    e.current = source_window;
    // Built now, and placed at the cursor, while that's still in the source.
    if let Some(p) = &mut e.buffers[p].preview {
        p.followed = None;
    }
    e.lay_out_previews(false);
    if let Some(message) = e.view_message(p, true) {
        e.set_message(&message);
    }
    e.current = w;
    Ok(())
}

fn close_preview(e: &mut Editor, w: WindowId) -> CommandResult {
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
