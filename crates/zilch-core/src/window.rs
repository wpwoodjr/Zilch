//! Windows onto buffers (the original's `WINDOW.RAT`).
//!
//! A window's cursor ("dot") and top line are positions stored in its buffer,
//! so they move with every edit (plan section 3.3).

use crate::buffer::{BufferId, PosId};
use crate::sizes::Squeeze;
use slotmap::new_key_type;

new_key_type! {
    pub struct WindowId;
}

#[derive(Debug)]
pub struct Window {
    pub buffer: BufferId,
    /// The cursor.
    pub dot: PosId,
    /// The first character shown (the original's `wi_bow`, "beginning of
    /// window"). Always kept at the start of a row (rows.rs).
    pub top: PosId,
    /// Rows of text, not counting the mode line: none if it has been
    /// squashed by dragging another's mode line, so only its own shows. The
    /// current window always has one (`Editor::open_current_window`).
    pub height: usize,
    /// What the screen getting smaller has taken from its height, the
    /// oldest first, to have back as it grows (sizes.rs).
    pub squeezed: Vec<Squeeze>,
    /// New: its height when it was last open, after a key or a drag let go,
    /// to open to if it's squashed (sizes.rs).
    pub last_height: usize,
    /// Other windows growing don't push this one below this size (`w#`), if
    /// it's been set; or else 0: below one line only by dragging.
    pub min_height: usize,
    /// The same for a pane's width, pushed by the others' dividers.
    pub min_width: usize,
    /// From a restored session: the cursor and top line, placed once the
    /// file has been read.
    pub restore: Option<crate::session::WindowPlaces>,
    /// Columns the cursor's line is slid left, in a buffer that doesn't
    /// wrap. It changes only when the cursor leaves what's shown.
    pub slide: usize,
    /// New: columns every line is scrolled left, in a buffer that doesn't
    /// wrap, by the mouse and keys; the cursor's line slides from there.
    pub hscroll: usize,
    /// Its height when it was last placed (`Editor::place_window`), or 0.
    pub placed: usize,
    /// New: the columns its text had then, or 0, as a pane narrowed or
    /// widened is shrunk or grown too.
    pub placed_columns: usize,
    /// Its tops before each time shrinking made it scroll to keep its cursor
    /// in view, the oldest first, then its top after the last, until it's
    /// scrolled some other way; else empty.
    pub shrunk_from: Vec<PosId>,
    /// The selection's anchor and head (selection.rs).
    pub selection: Option<(PosId, PosId)>,
    /// It's a search's match, which leaves the marks where they were.
    pub selection_is_match: bool,
    /// New: columns, its line numbers among them, as one of several panes
    /// side by side (the screen's width when it's the only one); not
    /// counting the divider after it.
    pub width: usize,
    /// New: in the stack of windows (`Editor::window_order`) a window is its
    /// leftmost pane; these are the others, left to right, with its height.
    pub panes: Vec<WindowId>,
    /// What the screen getting narrower has taken from its width, as
    /// `squeezed` is for its height (sizes.rs).
    pub narrowed: Vec<Squeeze>,
    /// The same as `last_height`, for a pane's width.
    pub last_width: usize,
    /// The leftmost's: which of its panes was current, to go back to.
    pub last_pane: Option<WindowId>,
    /// Showing a preview: how it goes with its source (preview.rs).
    pub following: crate::preview::Following,
}

impl Window {
    /// A window onto `buffer`, with its cursor and top there.
    pub fn new(buffer: BufferId, dot: PosId, top: PosId, height: usize) -> Self {
        Window {
            buffer,
            dot,
            top,
            height,
            squeezed: Vec::new(),
            last_height: height,
            min_height: 0,
            min_width: 0,
            restore: None,
            slide: 0,
            hscroll: 0,
            placed: 0,
            placed_columns: 0,
            shrunk_from: Vec::new(),
            selection: None,
            selection_is_match: false,
            width: 0,
            panes: Vec::new(),
            narrowed: Vec::new(),
            last_width: 0,
            last_pane: None,
            following: Default::default(),
        }
    }
}
