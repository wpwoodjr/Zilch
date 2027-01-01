//! Sessions (the original's `ed_save_session` and `ed_restore_session`,
//! `EDIT.RAT:219-370`): the pages and windows, what each shows and where,
//! each buffer's marks, saved location, case and indent, the search string,
//! the keyboard macros and the folder the list of files starts in. Saved as
//! JSON by the front end; the text of buffers isn't saved (checkpoints cover
//! unsaved changes).
//!
//! Places are a line and a column, both counted from 1, the column in
//! characters, so a session still lands close if a file has changed.

use crate::bindings::{parse_notation, to_notation};
use crate::buffer::{Buffer, BufferId, LoadState};
use crate::editor::{Editor, Input, Origin};
use crate::sizes::Squeeze;
use crate::text::Text;
use crate::window::WindowId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::rc::Rc;

pub const SESSION_VERSION: u32 = 1;

/// A line and a column, both from 1; the column counts characters.
pub type Place = [usize; 2];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Session {
    pub version: u32,
    /// The screen's rows when saved: windows keep their sizes only on a
    /// screen of the same size.
    pub rows: u16,
    pub current_page: i64,
    pub pages: Vec<SessionPage>,
    #[serde(default)]
    pub buffers: Vec<SessionBuffer>,
    #[serde(default)]
    pub search: String,
    /// New: the find box's answers to recall, oldest first, and the other
    /// questions' (the user's, 2026-12-31).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub find_history: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub answer_history: Vec<String>,
    /// Keyboard macros by number.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub macros: BTreeMap<u8, Vec<MacroPart>>,
    #[serde(default = "default_indent_step")]
    pub indent_step: usize,
    #[serde(default = "default_checkpoint_seconds")]
    pub checkpoint_seconds: u64,
    /// Line numbers shown (`wk`).
    #[serde(default = "yes")]
    pub line_numbers: bool,
    /// Changes since saved marked (`changes.rs`).
    #[serde(default = "yes")]
    pub change_marks: bool,
    /// The insert line shaded (`toggle_insert_line`).
    #[serde(default = "yes")]
    pub insert_line: bool,
    /// Every colour, if chosen (`toggle_true_colour`); else the terminal's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub true_colour: Option<bool>,
    /// The folder the list of files starts in.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub folder: String,
    /// The bindings options on (`%when NAME`: `ogz`, the original Zilch's
    /// keys); restored, they win over the command line's. None in a session
    /// saved before there were any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub binding_options: Option<Vec<String>>,
    /// New diffs side by side, as the last `bdt` left one.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub diffs_side_by_side: bool,
}

fn yes() -> bool {
    true
}

fn default_indent_step() -> usize {
    2
}

fn default_checkpoint_seconds() -> u64 {
    30
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// Part of a keyboard macro: keys in bindings-file notation, or pasted
/// text.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum MacroPart {
    Keys(String),
    Paste(String),
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SessionPage {
    pub number: i64,
    /// Which of the windows is current.
    pub current_window: usize,
    pub windows: Vec<SessionWindow>,
    /// New: the window fitted last on this page, if its button would put the
    /// sizes back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fitted: Option<SessionFit>,
}

/// A window that's been fitted (`wf`), and every window's height before.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SessionFit {
    pub window: usize,
    pub before: Vec<usize>,
    /// What the screen had taken from each before.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub screen_took: Vec<Vec<Squeeze>>,
}

/// The size a window or pane opens to if it's squashed: `size` if it isn't,
/// else `open`, as saved.
fn open_size(size: usize, open: usize) -> usize {
    if size > 0 { size } else { open.max(1) }
}

/// What a window or buffer entry is about: a file (its path, which a front
/// end may make relative to the session file), or a buffer without one.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Shows {
    File(String),
    Buffer(String),
    /// The preview of a file.
    Preview(String),
    /// New: the diff of a file's buffer with the file.
    Diff(String),
    /// New: the diff of a file's buffer with another file.
    Compare(String, String),
    /// New: the diff of a file's buffer with the file as git has it, this
    /// many commits back from HEAD.
    Git(String, usize),
    /// New: the diff of a file's buffer from a commit that changed it, with
    /// the file as it was just before (`bdg`'s menu, the user's,
    /// 2027-01-01): the file, the commit and its message's first line, and
    /// the commit before that changed the file and the file's path in the
    /// repository then, if there was one.
    From(String, String, String, Option<(String, String)>),
    /// New: a diff of a buffer with another where one or both has no file
    /// (`bdb`, the user's, 2026-12-30): each side a file or a buffer's name.
    Between(Side, Side),
}

/// New: a side of a diff in a session: a file, or a buffer with none.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    File(String),
    Buffer(String),
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SessionWindow {
    #[serde(flatten)]
    pub shows: Shows,
    pub height: usize,
    /// What the screen getting smaller took from its height (sessions saved
    /// before 2026-12-28 had `squeezed`, which also kept what mode lines took,
    /// and is ignored).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub screen_took: Vec<Squeeze>,
    /// If it's squashed, the height it opens to (`Window::last_height`).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub open_height: usize,
    /// Its `w#` size, if that's been set.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub smallest: usize,
    /// The same in sessions saved before windows could be squashed, where 1
    /// was also a window's without one.
    #[serde(default, skip_serializing)]
    pub min_height: usize,
    /// With panes, its leftmost pane's `#` width, if that's been set.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub smallest_width: usize,
    pub cursor: Place,
    /// The first line shown.
    pub top: usize,
    /// New: how many characters into that line, for a line that wraps
    /// (until 2026-12-28 a window came back at the start of its top line).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub top_column: usize,
    /// New: the columns it's scrolled sideways.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub sideways: usize,
    /// New: those shown before it shrank, the oldest first, to come back as
    /// it grows.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub earlier_tops: Vec<usize>,
    /// New: with panes, its own width, what the screen took from it, the
    /// others, and which of them was current.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub width: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub screen_took_columns: Vec<Squeeze>,
    /// With panes, if its leftmost is squashed, the width it opens to.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub open_width: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub panes: Vec<SessionPane>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub current_pane: usize,
    /// For a preview, the cursor and the top as places in its file: line and
    /// column, and how many characters on in the preview.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_source: Option<[[usize; 3]; 2]>,
    /// New: a diff shown side by side (`bdt`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub side_by_side: bool,
    /// New: a diff with old and new swapped (`bdw`; `flipped` till
    /// 2026-12-31).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub swapped: bool,
}

/// A window's pane after its leftmost.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SessionPane {
    #[serde(flatten)]
    pub shows: Shows,
    pub width: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub screen_took: Vec<Squeeze>,
    /// If it's squashed, the width it opens to.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub open_width: usize,
    /// Its `#` width, if that's been set.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub smallest: usize,
    pub cursor: Place,
    pub top: usize,
    /// New: how many characters into that line, for a line that wraps
    /// (until 2026-12-28 a window came back at the start of its top line).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub top_column: usize,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub sideways: usize,
    /// For a preview, the cursor and the top as places in its file: line and
    /// column, and how many characters on in the preview.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_source: Option<[[usize; 3]; 2]>,
    /// New: a diff shown side by side (`bdt`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub side_by_side: bool,
    /// New: a diff with old and new swapped (`bdw`; `flipped` till
    /// 2026-12-31).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub swapped: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SessionBuffer {
    #[serde(flatten)]
    pub shows: Shows,
    #[serde(default)]
    pub marks: [Option<Place>; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saved_location: Option<SavedLocation>,
    #[serde(default)]
    pub upper_case: bool,
    /// Its language (`wm`), by name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Long lines wrap (`wu`), if not as its language says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrap: Option<bool>,
    /// New: a file in readonly mode (`xv`), restored in it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub readonly: bool,
    /// New: a file never read, opened with `--readonly`: whether it's
    /// readonly is decided when it's read, by whether it exists.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub readonly_if_exists: bool,
    /// The map it came from, by name, for leaving readonly mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_map: Option<String>,
    /// New: the map it was in, by name, if one a buffer can be in that
    /// writes (control, insert), restored in it (the user's, 2026-12-27);
    /// readonly is `readonly` above.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map: Option<String>,
    /// New: a diff shown side by side (`bdt`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub side_by_side: bool,
    /// New: a diff with old and new swapped (`bdw`; `flipped` till
    /// 2026-12-31).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub swapped: bool,
}

/// The `=` location: the cursor and the top line of its window.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct SavedLocation {
    pub cursor: Place,
    pub top: usize,
}

/// A restored window's places, waiting for its file to be read.
#[derive(Clone, Debug, PartialEq)]
pub struct WindowPlaces {
    pub cursor: Place,
    pub top: usize,
    pub top_column: usize,
    pub earlier_tops: Vec<usize>,
    /// For a preview ([`SessionWindow::in_source`]).
    pub in_source: Option<[[usize; 3]; 2]>,
}

fn place_of(t: &Text, pos: usize) -> Place {
    let line = t.line_of(pos);
    [line + 1, pos - t.line_start(line) + 1]
}

fn pos_of(t: &Text, [line, col]: Place) -> usize {
    let line = line.saturating_sub(1).min(t.line_count().saturating_sub(1));
    let start = t.line_start(line);
    start + col.saturating_sub(1).min(t.eol(start) - start)
}

fn line_start_of(t: &Text, line: usize) -> usize {
    t.line_start(line.saturating_sub(1).min(t.line_count().saturating_sub(1)))
}

impl Editor {
    /// The session to save, or `None` if no window shows a file, or a
    /// preview of one (so a session is never replaced by an empty one).
    pub fn session(&self) -> Option<Session> {
        let here = match &self.special {
            Some(s) => (s.order().to_vec(), s.current_window()),
            None => (self.window_order.clone(), self.current),
        };
        let mut pages: Vec<(i64, Vec<WindowId>, WindowId)> = self
            .pages
            .iter()
            .map(|(&n, p)| (n, p.windows.clone(), p.current))
            .collect();
        pages.push((self.page, here.0, here.1));
        // Standard input won't be there again, nor a preview of it.
        for (_, ws, _) in &mut pages {
            ws.retain(|&w| {
                let b = self.windows[w].buffer;
                !self.is_input(self.preview_source(b).unwrap_or(b))
            });
        }
        pages.retain(|(n, ws, _)| *n >= 0 && !ws.is_empty());
        pages.sort_by_key(|p| p.0);
        let shows_file = pages
            .iter()
            .flat_map(|p| &p.1)
            .flat_map(|&w| self.panes_of(w))
            .any(|w| {
                let b = self.windows[w].buffer;
                let b = self.preview_source(b).unwrap_or(b);
                self.buffers[b].path.is_some()
            });
        if !shows_file {
            return None;
        }
        let mut seen: Vec<BufferId> = Vec::new();
        let mut out_pages = Vec::new();
        for (number, windows, current) in &pages {
            let mut ws = Vec::new();
            for &w in windows {
                let win = &self.windows[w];
                let b = &self.buffers[win.buffer];
                // A preview's file too, which may have no window of its own.
                for pane in self.panes_of(w) {
                    let pb = self.windows[pane].buffer;
                    for id in [Some(pb), self.preview_source(pb)] {
                        if let Some(id) = id.filter(|id| !seen.contains(id)) {
                            seen.push(id);
                        }
                    }
                }
                let places = self.places(w);
                let panes = self.panes_of(w);
                let pane_squeezes = |p: WindowId| self.windows[p].narrowed.clone();
                let open_width = |p: WindowId| {
                    let win = &self.windows[p];
                    if win.width == 0 { win.last_width } else { 0 }
                };
                let with_panes = panes.len() > 1;
                let current_pane = match win.last_pane {
                    Some(p) if with_panes => panes.iter().position(|&x| x == p).unwrap_or(0),
                    _ => 0,
                };
                let current_pane = match panes.iter().position(|&x| x == *current) {
                    Some(i) => i,
                    None => current_pane,
                };
                let others = panes[1..].iter().map(|&p| {
                    let pp = self.places(p);
                    SessionPane {
                        shows: shows(self, &self.buffers[self.windows[p].buffer]),
                        width: self.windows[p].width,
                        screen_took: pane_squeezes(p),
                        open_width: open_width(p),
                        smallest: self.windows[p].min_width,
                        cursor: pp.cursor,
                        top: pp.top,
                        top_column: pp.top_column,
                        sideways: self.windows[p].hscroll,
                        in_source: pp.in_source,
                        side_by_side: self.is_side_by_side(self.windows[p].buffer),
                        swapped: self.is_flipped(self.windows[p].buffer),
                    }
                });
                ws.push(SessionWindow {
                    shows: shows(self, b),
                    height: win.height,
                    screen_took: win.squeezed.clone(),
                    open_height: if win.height == 0 { win.last_height } else { 0 },
                    smallest: win.min_height,
                    min_height: 0,
                    smallest_width: if with_panes { win.min_width } else { 0 },
                    cursor: places.cursor,
                    top: places.top,
                    top_column: places.top_column,
                    sideways: win.hscroll,
                    earlier_tops: places.earlier_tops,
                    in_source: places.in_source,
                    side_by_side: self.is_side_by_side(win.buffer),
                    swapped: self.is_flipped(win.buffer),
                    width: if with_panes { win.width } else { 0 },
                    screen_took_columns: if with_panes {
                        pane_squeezes(w)
                    } else {
                        Vec::new()
                    },
                    open_width: if with_panes { open_width(w) } else { 0 },
                    panes: others.collect(),
                    current_pane,
                });
            }
            out_pages.push(SessionPage {
                number: *number,
                current_window: windows
                    .iter()
                    .position(|&w| self.panes_of(w).contains(current))
                    .unwrap_or(0),
                windows: ws,
                fitted: self.session_fit(*number, windows),
            });
        }
        let buffers = seen
            .iter()
            .map(|&id| {
                let b = &self.buffers[id];
                if let Some(r) = &b.restore {
                    return (**r).clone();
                }
                let t = &b.text;
                let readonly = !b.read_only && self.in_nowrite_map(id);
                SessionBuffer {
                    shows: shows(self, b),
                    marks: [0, 1].map(|i| b.mark(i).map(|p| place_of(t, p))),
                    saved_location: b.saved_location.map(|(d, top)| SavedLocation {
                        cursor: place_of(t, b.pos(d)),
                        top: t.line_of(b.pos(top)) + 1,
                    }),
                    upper_case: b.upper_case,
                    language: Some(self.languages[b.language].name.clone()),
                    wrap: (b.wrap != self.languages[b.language].wrap).then_some(b.wrap),
                    readonly,
                    readonly_if_exists: self.readonly_if_exists(id),
                    previous_map: readonly
                        .then(|| self.previous_map_of(id))
                        .flatten()
                        .map(|m| self.bindings.settings(m).name),
                    map: Some(self.map_of(id))
                        .filter(|&m| !m.is_fixed() && !self.bindings.settings(m).nowrite)
                        .map(|m| self.bindings.settings(m).name),
                    side_by_side: self.is_side_by_side(id),
                    swapped: self.is_flipped(id),
                }
            })
            .collect();
        let macros = self
            .keyboard_macros
            .iter()
            .enumerate()
            .filter_map(|(i, m)| m.as_ref().map(|body| (i as u8, macro_parts(body))))
            .collect();
        Some(Session {
            version: SESSION_VERSION,
            rows: self.height,
            current_page: if self.page >= 0 {
                self.page
            } else {
                out_pages[0].number
            },
            pages: out_pages,
            buffers,
            search: self.search.clone(),
            find_history: self.search_recall.entries().to_vec(),
            answer_history: self.recall.entries().to_vec(),
            macros,
            indent_step: self.indent_step,
            checkpoint_seconds: self.checkpoint_interval / 1000,
            line_numbers: self.line_numbers,
            change_marks: self.change_marks,
            insert_line: self.insert_line,
            true_colour: self.true_colour_chosen,
            folder: self.last_folder.clone(),
            binding_options: Some(self.binding_options().to_vec()),
            diffs_side_by_side: self.diffs_side_by_side,
        })
    }

    /// Restores a session into a new editor, in place of its empty buffer
    /// (`zilch` with no files). Files are read as their pages are shown,
    /// from their checkpoints if `recover`.
    pub fn restore_session(&mut self, session: &Session, recover: bool) {
        self.search_recall = crate::prompt::Recall::from_entries(&session.find_history);
        self.recall = crate::prompt::Recall::from_entries(&session.answer_history);
        if !session.search.is_empty() {
            let _ = self.set_search(&session.search);
            // New: and it's there to recall, last, as in a session saved
            // before the histories were (the user's, 2026-12-31).
            self.search_recall.add(&session.search);
        }
        for (&n, parts) in &session.macros {
            if let Some(slot) = self.keyboard_macros.get_mut(n as usize) {
                *slot = Some(macro_body(parts));
            }
        }
        self.indent_step = session.indent_step.max(1);
        self.checkpoint_interval = session.checkpoint_seconds.max(1) * 1000;
        self.line_numbers = session.line_numbers;
        self.change_marks = session.change_marks;
        self.insert_line = session.insert_line;
        self.true_colour_chosen = session.true_colour;
        self.diffs_side_by_side = session.diffs_side_by_side;
        self.last_folder = session.folder.clone();
        if let Some(options) = &session.binding_options {
            self.set_binding_options(options.clone());
        }
        let mut pages: Vec<&SessionPage> = session
            .pages
            .iter()
            .filter(|p| !p.windows.is_empty())
            .collect();
        pages.sort_by_key(|p| p.number);
        if pages.is_empty() {
            return;
        }
        let start = self.windows[self.current].buffer;
        let same_screen = session.rows == self.height;
        for (k, page) in pages.iter().enumerate() {
            let mut ws = Vec::new();
            for sw in &page.windows {
                let b = self.session_buffer(&sw.shows, (sw.side_by_side, sw.swapped), recover);
                let w = self.new_window(b, sw.height);
                let win = &mut self.windows[w];
                win.min_height = match sw.min_height {
                    0 | 1 => sw.smallest,
                    old => old,
                };
                (win.hscroll, win.slide) = (sw.sideways, sw.sideways);
                win.restore = Some(WindowPlaces {
                    cursor: sw.cursor,
                    top: sw.top,
                    top_column: sw.top_column,
                    earlier_tops: sw.earlier_tops.clone(),
                    in_source: sw.in_source,
                });
                self.restore_panes(w, sw, recover);
                ws.push(w);
            }
            if k == 0 {
                for w in self.window_order.clone() {
                    self.remove_window(w);
                }
            } else {
                self.store_page();
            }
            self.page = page.number;
            let lead = ws[page.current_window.min(ws.len() - 1)];
            self.current = self.windows[lead].last_pane.unwrap_or(lead);
            self.back_in_current_window();
            self.window_order = ws;
            for (sw, w) in page.windows.iter().zip(self.window_order.clone()) {
                let last = sw.screen_took.iter().map(|s| s.when).max();
                self.squeezes = self.squeezes.max(last.unwrap_or(0));
                let win = &mut self.windows[w];
                win.squeezed.clone_from(&sw.screen_took);
                win.last_height = open_size(sw.height, sw.open_height);
            }
            if same_screen {
                if let Some(fit) = &page.fitted {
                    self.restore_fit(fit);
                }
                self.fit_windows();
            } else {
                self.fit_to_new_screen(session.rows);
            }
        }
        let current = if pages.iter().any(|p| p.number == session.current_page) {
            session.current_page
        } else {
            pages[0].number
        };
        self.show_page(current);
        for sb in &session.buffers {
            let found = match &sb.shows {
                Shows::File(p) => self.buffer_for_file(p),
                Shows::Buffer(n) => self.buffer_named(n),
                Shows::Preview(p) => self.buffer_for_file(p).map(|s| self.preview_buffer(s)),
                Shows::Diff(p) => (self.buffer_for_file(p)).map(|s| {
                    self.diff_buffer(s, crate::preview::With::Own, sb.side_by_side, sb.swapped)
                }),
                Shows::Compare(p, other) => self.buffer_for_file(p).map(|s| {
                    let with = self.with_for(s, other);
                    self.diff_buffer(s, with, sb.side_by_side, sb.swapped)
                }),
                &Shows::Git(ref p, back) => self.buffer_for_file(p).map(|s| {
                    self.diff_buffer(
                        s,
                        crate::preview::With::Git(back),
                        sb.side_by_side,
                        sb.swapped,
                    )
                }),
                Shows::From(p, ..) => self.buffer_for_file(p).map(|s| {
                    let with = from_with(&sb.shows);
                    self.diff_buffer(s, with, sb.side_by_side, sb.swapped)
                }),
                Shows::Between(source, other) => {
                    let found = |e: &Self, side: &Side| match side {
                        Side::File(p) => e.buffer_for_file(p),
                        Side::Buffer(n) => e.buffer_named(n),
                    };
                    match (found(self, source), other) {
                        (Some(s), Side::File(p)) => {
                            let with = self.with_for(s, p);
                            Some(self.diff_buffer(s, with, sb.side_by_side, sb.swapped))
                        }
                        (Some(s), Side::Buffer(_)) => found(self, other).map(|o| {
                            self.diff_buffer(
                                s,
                                crate::preview::With::Buffer(o),
                                sb.side_by_side,
                                sb.swapped,
                            )
                        }),
                        (None, _) => None,
                    }
                }
            };
            if let Some(b) = found {
                self.buffers[b].restore = Some(Box::new(sb.clone()));
            }
        }
        // Buffers without files are ready now, but for previews, which have
        // no text until they're laid out.
        let ready: Vec<BufferId> = self
            .buffers
            .iter()
            .filter(|(id, b)| {
                b.load_state == LoadState::Ready && self.preview_source(*id).is_none()
            })
            .map(|(id, _)| id)
            .collect();
        for b in ready {
            self.place_restored(b);
        }
        let shown = self.windows.values().any(|w| w.buffer == start);
        let b = &self.buffers[start];
        if !shown && b.path.is_none() && b.is_empty() && !b.is_modified() {
            self.buffers.remove(start);
        }
        // One saved before side by side was for a single diff.
        self.several_diffs_inline();
        // In the current buffer's map from the start: a preview's shows as
        // readonly before a key is pressed.
        self.start_in_its_map();
        self.read_shown_files();
    }

    /// Where a window's cursor and top line are, for the session.
    fn places(&self, w: WindowId) -> WindowPlaces {
        let win = &self.windows[w];
        let b = &self.buffers[win.buffer];
        let line = |p| b.text.line_of(b.pos(p)) + 1;
        match &win.restore {
            // Restored, and not shown since.
            Some(r) => r.clone(),
            None => WindowPlaces {
                cursor: place_of(&b.text, b.pos(win.dot)),
                top: line(win.top),
                top_column: {
                    let top = b.pos(win.top);
                    top - b.text.bol(top)
                },
                earlier_tops: match win.shrunk_from.split_last() {
                    // Not if it's been scrolled since.
                    Some((&last, tops)) if b.pos(last) == b.pos(win.top) => {
                        tops.iter().map(|&t| line(t)).collect()
                    }
                    _ => Vec::new(),
                },
                in_source: b.preview.as_ref().and_then(|p| {
                    let text = &self.buffers.get(p.source_buffer()?)?.text;
                    Some([win.dot, win.top].map(|x| {
                        let (pos, on) = p.place(b.pos(x));
                        let [line, col] = place_of(text, pos.min(text.len()));
                        [line, col, on]
                    }))
                }),
            },
        }
    }

    /// New: a restored window's panes after its leftmost.
    fn restore_panes(&mut self, w: WindowId, sw: &SessionWindow, recover: bool) {
        if sw.panes.is_empty() {
            return;
        }
        let mut panes = Vec::new();
        for sp in &sw.panes {
            let b = self.session_buffer(&sp.shows, (sp.side_by_side, sp.swapped), recover);
            let p = self.new_window(b, self.windows[w].height);
            let win = &mut self.windows[p];
            win.width = sp.width;
            win.min_width = sp.smallest;
            (win.hscroll, win.slide) = (sp.sideways, sp.sideways);
            win.restore = Some(WindowPlaces {
                cursor: sp.cursor,
                top: sp.top,
                top_column: sp.top_column,
                earlier_tops: Vec::new(),
                in_source: sp.in_source,
            });
            panes.push(p);
        }
        let all: Vec<WindowId> = std::iter::once(w).chain(panes.iter().copied()).collect();
        self.windows[w].width = sw.width;
        self.windows[w].min_width = sw.smallest_width;
        self.windows[w].narrowed.clone_from(&sw.screen_took_columns);
        self.windows[w].last_width = open_size(sw.width, sw.open_width);
        for (sp, &p) in sw.panes.iter().zip(&panes) {
            self.windows[p].narrowed.clone_from(&sp.screen_took);
            self.windows[p].last_width = open_size(sp.width, sp.open_width);
        }
        let latest = all
            .iter()
            .flat_map(|&p| &self.windows[p].narrowed)
            .map(|s| s.when)
            .max();
        self.squeezes = self.squeezes.max(latest.unwrap_or(0));
        self.windows[w].last_pane = all.get(sw.current_pane).copied();
        self.windows[w].panes = panes;
    }

    /// The buffer for a window's entry: a diff side by side if `split`.
    fn session_buffer(&mut self, shows: &Shows, view: (bool, bool), recover: bool) -> BufferId {
        let (split, flipped) = view;
        match shows {
            Shows::File(p) => self.file_buffer(p, recover),
            Shows::Preview(p) => {
                let source = self.file_buffer(p, recover);
                self.preview_buffer(source)
            }
            Shows::Diff(p) => {
                let source = self.file_buffer(p, recover);
                self.diff_buffer(source, crate::preview::With::Own, split, flipped)
            }
            &Shows::Git(ref p, back) => {
                let source = self.file_buffer(p, recover);
                self.diff_buffer(source, crate::preview::With::Git(back), split, flipped)
            }
            Shows::Compare(p, other) => {
                let source = self.file_buffer(p, recover);
                let with = self.with_for(source, other);
                self.diff_buffer(source, with, split, flipped)
            }
            Shows::From(p, ..) => {
                let source = self.file_buffer(p, recover);
                self.diff_buffer(source, from_with(shows), split, flipped)
            }
            Shows::Buffer(n) => self.named_or_new(n),
            Shows::Between(source, other) => {
                let source = match source {
                    Side::File(p) => self.file_buffer(p, recover),
                    Side::Buffer(n) => self.named_or_new(n),
                };
                let with = match other {
                    Side::File(p) => self.with_for(source, p),
                    Side::Buffer(n) => crate::preview::With::Buffer(self.named_or_new(n)),
                };
                self.diff_buffer(source, with, split, flipped)
            }
        }
    }

    /// The buffer named `n`, or a new empty one, as a session has it.
    fn named_or_new(&mut self, n: &str) -> BufferId {
        match self.buffer_named(n) {
            Some(b) => b,
            None => self.add_buffer(Buffer::new(n, None)),
        }
    }

    /// Once a restored buffer's file has been read: its windows' places,
    /// marks and the rest.
    pub(crate) fn place_restored(&mut self, b: BufferId) {
        let waiting: Vec<WindowId> = self
            .windows
            .iter()
            .filter(|(_, w)| w.buffer == b && w.restore.is_some())
            .map(|(id, _)| id)
            .collect();
        for w in waiting {
            let win = &mut self.windows[w];
            let Some(r) = win.restore.take() else {
                continue;
            };
            let (dot, top) = (win.dot, win.top);
            let buffer = &self.buffers[b];
            let preview = buffer.preview.as_ref();
            win.following.restored = preview.is_some();
            let source = preview.and_then(|p| Some((p, self.buffers.get(p.source_buffer()?)?)));
            let (d, t) = match (source, r.in_source) {
                (Some((p, source)), Some(places)) => {
                    let [d, t] = places.map(|[line, col, on]| {
                        p.pos_of_place((pos_of(&source.text, [line, col]), on))
                    });
                    (d, t)
                }
                _ => {
                    // Into its line as far as it was, at the start of the
                    // row that's in now.
                    let start = line_start_of(&buffer.text, r.top);
                    let t = (start + r.top_column).min(buffer.text.eol(start));
                    let t = self.row_at(self.view(w), t).start;
                    (pos_of(&buffer.text, r.cursor), t)
                }
            };
            let buffer = &mut self.buffers[b];
            buffer.set_pos(dot, d);
            buffer.set_pos(top, t);
            if !r.earlier_tops.is_empty() {
                let tops = r.earlier_tops.iter();
                let mut tops: Vec<usize> = tops.map(|&l| line_start_of(&buffer.text, l)).collect();
                tops.push(t);
                self.set_shrunk_from(w, &tops);
            }
        }
        let buffer = &mut self.buffers[b];
        let Some(sb) = buffer.restore.take() else {
            return;
        };
        for (i, m) in sb.marks.iter().enumerate() {
            if let Some(place) = m {
                let p = pos_of(&buffer.text, *place);
                buffer.set_mark(i, p);
            }
        }
        if let Some(loc) = sb.saved_location {
            if let Some((d, t)) = buffer.saved_location.take() {
                buffer.remove_position(d);
                buffer.remove_position(t);
            }
            let (d, t) = (
                pos_of(&buffer.text, loc.cursor),
                line_start_of(&buffer.text, loc.top),
            );
            let (d, t) = (buffer.new_position(d), buffer.new_position(t));
            buffer.saved_location = Some((d, t));
        }
        buffer.upper_case = sb.upper_case;
        let lang = sb.language.as_deref().and_then(|n| self.language_named(n));
        // Through set_language, so the language's highlighter comes too.
        if let Some(lang) = lang {
            self.set_language(b, lang);
        }
        if let Some(wrap) = sb.wrap {
            self.buffers[b].wrap = wrap;
        }
        // The map it was in, if these bindings have keys for it.
        let map = sb.map.as_deref().and_then(|n| self.bindings.mode_named(n));
        if let Some(m) = map.filter(|&m| !m.is_fixed() && self.bindings.has_mode(m))
            && !self.buffers[b].read_only
        {
            self.put_in_map(b, m, None);
        }
        if sb.readonly
            && let Some(m) = self.bindings.nowrite_start()
        {
            let from = sb
                .previous_map
                .as_deref()
                .and_then(|n| self.bindings.mode_named(n))
                // Saved with other bindings, it can be a map these have no
                // keys for; then, the one buffers start in.
                .filter(|&m| !m.is_fixed() && self.bindings.has_mode(m));
            self.put_in_map(b, m, from);
        }
    }
}

/// What a session's diff from a commit compares with.
fn from_with(shows: &Shows) -> crate::preview::With {
    let Shows::From(_, commit, subject, before) = shows else {
        return crate::preview::With::Own;
    };
    let entry = |commit: &str, subject: &str, in_repo: &str| crate::requests::GitLogEntry {
        commit: commit.into(),
        subject: subject.into(),
        in_repo: in_repo.into(),
    };
    let from = crate::preview::FromCommit {
        of: entry(commit, subject, ""),
        before: before.as_ref().map(|(c, in_repo)| entry(c, "", in_repo)),
    };
    crate::preview::With::From(Box::new(from))
}

fn shows(e: &Editor, b: &Buffer) -> Shows {
    let source = b
        .preview
        .as_ref()
        .and_then(|p| p.source_buffer().and_then(|s| e.buffers.get(s)));
    use crate::preview::With;
    // Another file a diff compares with.
    let other = match b.preview.as_ref().and_then(|p| p.compared_with()) {
        Some(With::File(path)) => Some(path.clone()),
        Some(&With::Buffer(o)) => e.buffers.get(o).and_then(|o| o.path.clone()),
        _ => None,
    };
    let git = match b.preview.as_ref().and_then(|p| p.compared_with()) {
        Some(&With::Git(back)) => Some(back),
        _ => None,
    };
    // A diff with a buffer with no file, or of one, each side by name.
    let side = |s: &Buffer| match &s.path {
        Some(p) => Side::File(p.clone()),
        None => Side::Buffer(s.name.clone()),
    };
    let with_side = match b.preview.as_ref().and_then(|p| p.compared_with()) {
        Some(&With::Buffer(o)) => e.buffers.get(o).map(side),
        Some(With::File(path)) => Some(Side::File(path.clone())),
        _ => None,
    };
    if let (None, Some(s), Some(with)) = (&b.path, source, with_side)
        && (s.path.is_none() || matches!(with, Side::Buffer(_)))
    {
        return Shows::Between(side(s), with);
    }
    let at = match b.preview.as_ref().and_then(|p| p.compared_with()) {
        Some(With::From(from)) => Some(from),
        _ => None,
    };
    match (&b.path, source.and_then(|s| s.path.as_ref())) {
        (Some(p), _) => Shows::File(p.clone()),
        (None, Some(p)) if let Some(from) = at => Shows::From(
            p.clone(),
            from.of.commit.clone(),
            from.of.subject.clone(),
            (from.before.as_ref()).map(|b| (b.commit.clone(), b.in_repo.clone())),
        ),
        (None, Some(p)) if git.is_some() => Shows::Git(p.clone(), git.unwrap_or_default()),
        (None, Some(p)) if other.is_some() => Shows::Compare(p.clone(), other.unwrap_or_default()),
        (None, Some(p)) if b.preview.as_ref().is_some_and(|p| p.is_diff()) => {
            Shows::Diff(p.clone())
        }
        (None, Some(p)) => Shows::Preview(p.clone()),
        (None, None) => Shows::Buffer(b.name.clone()),
    }
}

pub(crate) fn macro_parts(body: &[Input]) -> Vec<MacroPart> {
    let mut parts = Vec::new();
    let mut keys = Vec::new();
    for input in body {
        match input {
            Input::Key(k, _) => keys.push(*k),
            Input::Paste(text) => {
                if !keys.is_empty() {
                    parts.push(MacroPart::Keys(to_notation(&std::mem::take(&mut keys))));
                }
                parts.push(MacroPart::Paste(text.clone()));
            }
            _ => {}
        }
    }
    if !keys.is_empty() {
        parts.push(MacroPart::Keys(to_notation(&keys)));
    }
    parts
}

pub(crate) fn macro_body(parts: &[MacroPart]) -> Rc<[Input]> {
    parts
        .iter()
        .flat_map(|p| match p {
            MacroPart::Keys(s) => parse_notation(s)
                .into_iter()
                .map(|k| Input::Key(k, Origin::Macro))
                .collect::<Vec<_>>(),
            MacroPart::Paste(t) => vec![Input::Paste(t.clone())],
        })
        .collect()
}
