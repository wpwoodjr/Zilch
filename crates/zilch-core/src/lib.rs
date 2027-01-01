//! The core of the Zilch screen editor.
//!
//! No terminal, DOM or operating-system dependencies: a front end feeds it
//! events and carries out its requests. See `architecture-plan.md`.

pub mod bindings;
mod brackets;
pub mod buffer;
pub mod calc;
pub mod changes;
pub mod characters;
pub mod checkpoint;
pub mod column;
pub mod commands;
pub mod diff;
pub mod editor;
pub mod encoding;
pub mod files;
pub mod find;
pub mod help;
pub mod highlight;
mod indent;
pub mod keys;
pub mod lines;
pub mod log_shell;
pub mod macros;
pub mod mappings;
pub mod markdown;
mod marker;
pub mod md_bindings;
pub mod menu;
pub mod mouse;
mod outside;
pub mod pages;
pub mod panes;
pub mod paths;
pub mod preview;
pub mod prompt;
pub mod region;
pub mod requests;
pub mod rows;
pub mod rules;
pub mod screen;
pub mod search;
pub mod selection;
pub mod session;
mod shell;
pub mod sizes;
pub mod stdin;
pub mod text;
pub mod undo;
pub mod window;
pub mod windows;
pub mod word;

pub use bindings::CursorShape;
pub use editor::Editor;
pub use keys::{Area, Base, Gesture, Key, Mods, Named};
pub use mouse::{Button, Mouse, MouseKind};
pub use requests::{
    FileStamp, FolderEntry, GitLogEntry, IoError, IoErrorKind, Request, RequestId, Response,
};
pub use screen::{Frame, Kind, Row, Span, Style, Tint};
pub use session::Session;
pub use stdin::STANDARD_INPUT;
