//! The core of the Zilch screen editor.
//!
//! No terminal, DOM or operating-system dependencies: a front end feeds it
//! events and carries out its requests. See `architecture-plan.md`.

pub mod bindings;
pub mod buffer;
pub mod commands;
pub mod editor;
pub mod encoding;
pub mod keys;
pub mod requests;
pub mod screen;
pub mod text;
pub mod window;

pub use editor::Editor;
pub use keys::{Key, Named};
pub use requests::{IoError, IoErrorKind, Request, RequestId, Response};
pub use screen::{Frame, Row, Span, Style};
