//! Windows onto buffers (the original's `WINDOW.RAT`).
//!
//! A window's cursor ("dot") and top line are positions stored in its buffer,
//! so they move with every edit (plan section 3.3).

use crate::buffer::{BufferId, PosId};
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
    /// Its height before it was squashed, for opening it again.
    pub open_height: usize,
    /// Whether it was the screen getting smaller that squashed it, so it
    /// opens again when there's room.
    pub squashed_by_screen: bool,
    /// Other windows growing don't push this one below this size (`w#`), if
    /// it's been set; or else 0: below one line only by dragging.
    pub min_height: usize,
    /// From a restored session: the cursor and top line, placed once the
    /// file has been read.
    pub restore: Option<crate::session::WindowPlaces>,
    /// Columns the cursor's line is slid left, in a buffer that doesn't
    /// wrap. It changes only when the cursor leaves what's shown.
    pub slide: usize,
    /// Its height when it was last placed (`Editor::place_window`), or 0.
    pub placed: usize,
    /// Its tops before each time shrinking made it scroll to keep its cursor
    /// in view, the oldest first, then its top after the last, until it's
    /// scrolled some other way; else empty.
    pub shrunk_from: Vec<PosId>,
    /// The selection's anchor and head (selection.rs).
    pub selection: Option<(PosId, PosId)>,
}
