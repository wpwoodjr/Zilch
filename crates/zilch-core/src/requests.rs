//! Requests to the front end and its responses (plan section 3.9).
//!
//! All access to the outside world goes through these. The terminal front end
//! answers at once; the web front end answers when the browser does.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RequestId(pub u64);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Request {
    /// Read a whole file. Answer with [`Response::FileRead`].
    ReadFile {
        id: RequestId,
        path: String,
    },
    /// Write a whole file safely (plan 3.9). Answer with [`Response::FileWritten`].
    WriteFile {
        id: RequestId,
        path: String,
        bytes: Vec<u8>,
    },
    /// Clear and repaint the whole screen.
    Redraw,
    Bell,
    Exit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Response {
    FileRead {
        id: RequestId,
        result: Result<Vec<u8>, IoError>,
    },
    FileWritten {
        id: RequestId,
        result: Result<(), IoError>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IoErrorKind {
    NotFound,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IoError {
    pub kind: IoErrorKind,
    pub message: String,
}
