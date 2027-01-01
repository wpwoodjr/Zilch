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
    /// New: the file at `path` as git has it `back` commits before HEAD
    /// (`git show HEAD~BACK:./NAME`, in the file's folder), for a diff with
    /// it (`bdg`). Answer with [`Response::FileRead`], an error's message
    /// git's, or that there's no git.
    ReadGitFile {
        id: RequestId,
        path: String,
        back: usize,
    },
    /// New: the commit `back` commits before HEAD, in the folder of the
    /// file at `path` (`git rev-parse HEAD~BACK`), that a diff with git's
    /// read (the user's, 2026-12-30). Answer with
    /// [`Response::GitCommit`].
    GitCommit {
        id: RequestId,
        path: String,
        back: usize,
    },
    /// New: how many commits before HEAD `commit` is now, going back by
    /// each commit's first parent, in the folder of the file at `path`
    /// (`git rev-list --first-parent HEAD`), or that it's not among them,
    /// as after a commit or a rebase. Answer with [`Response::GitBack`].
    GitBack {
        id: RequestId,
        path: String,
        commit: String,
    },
    /// New: the commits that changed the file at `path`, newest first,
    /// following it back through renames, at most a few hundred (`git log
    /// --follow`, in its folder), for `bdg`'s menu of them (the user's,
    /// 2027-01-01). Answer with [`Response::GitLog`].
    GitLog {
        id: RequestId,
        path: String,
    },
    /// New: the file `in_repo` (its path from the top of the repository,
    /// as a [`GitLogEntry`] has it) as it was at `commit`, in the folder of
    /// the file at `path` (`git show COMMIT:IN_REPO`), for a diff with it.
    /// Answer with [`Response::FileRead`], as for [`Request::ReadGitFile`].
    ReadGitFileAt {
        id: RequestId,
        path: String,
        commit: String,
        in_repo: String,
    },
    /// Write a whole file safely (plan 3.9). Answer with [`Response::FileWritten`].
    WriteFile {
        id: RequestId,
        path: String,
        bytes: Vec<u8>,
    },
    /// Write the checkpoint for the file at `path` (plan section 1: the front
    /// end names it, normally `.~FILENAME` beside the file). No answer.
    WriteCheckpoint {
        path: String,
        bytes: Vec<u8>,
    },
    /// Delete the checkpoint for the file at `path`, if there is one. No
    /// answer.
    DeleteCheckpoint {
        path: String,
    },
    /// Read the checkpoint for the file at `path`. Answer with
    /// [`Response::FileRead`].
    ReadCheckpoint {
        id: RequestId,
        path: String,
    },
    /// Run a command in the user's shell, without input, while editing goes
    /// on. Answer with [`Response::CommandOutput`] as output arrives (stdout
    /// and stderr together), then [`Response::CommandFinished`].
    RunCommand {
        id: RequestId,
        command: String,
    },
    /// Stop a running command. It still finishes with
    /// [`Response::CommandFinished`].
    StopCommand {
        id: RequestId,
    },
    /// Start a shell for the Session log, its output `columns` wide, if
    /// [`Editor::set_shell_in_log`](crate::Editor::set_shell_in_log) said
    /// there can be one. It keeps running between commands. Answer with
    /// [`Response::ShellOutput`] as it writes, then
    /// [`Response::CommandFinished`] when it ends or if it can't start.
    StartShell {
        id: RequestId,
        columns: usize,
    },
    /// What's typed for that shell (a line break is Return, `\x03` is `^C`),
    /// and how wide its output is from now on.
    ShellInput {
        id: RequestId,
        text: String,
        columns: usize,
    },
    /// Hand the terminal to an interactive shell until it exits, its
    /// output kept: answer with [`Response::CommandOutput`] and
    /// [`Response::CommandFinished`] for that id.
    Shell {
        id: RequestId,
    },
    /// List a folder, for the list of files at a prompt that asks for one:
    /// `path` is the folder as typed, ending in a separator, or empty for
    /// the folder Zilch started in. Answer with [`Response::FolderListed`].
    ListFolder {
        id: RequestId,
        path: String,
    },
    /// New: how each file is now, to notice changes made outside Zilch.
    /// Answer with [`Response::FilesChecked`], in the same order.
    CheckFiles {
        id: RequestId,
        paths: Vec<String>,
    },
    /// Put text on the system clipboard (plan 3.10). No answer.
    SetClipboard(String),
    /// New: what's on the system clipboard, for `^V`, where
    /// [`Editor::set_clipboard_readable`](crate::Editor::set_clipboard_readable)
    /// said it can be read. Answer with [`Response::ClipboardRead`].
    ReadClipboard {
        id: RequestId,
    },
    /// Clear and repaint the whole screen.
    Redraw,
    Bell,
    Exit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Response {
    /// With how the file was just before it was read, if that's known.
    FileRead {
        id: RequestId,
        result: Result<Vec<u8>, IoError>,
        stamp: Option<FileStamp>,
    },
    /// With how the file is just after it was written, if that's known.
    FileWritten {
        id: RequestId,
        result: Result<(), IoError>,
        stamp: Option<FileStamp>,
    },
    FilesChecked {
        id: RequestId,
        stamps: Vec<Result<FileStamp, IoError>>,
    },
    /// The commit, in full.
    GitCommit {
        id: RequestId,
        result: Result<String, IoError>,
    },
    /// The commits that changed the file, newest first.
    GitLog {
        id: RequestId,
        result: Result<Vec<GitLogEntry>, IoError>,
    },
    /// How many commits before HEAD it is, if it's among them.
    GitBack {
        id: RequestId,
        result: Result<Option<usize>, IoError>,
    },
    FolderListed {
        id: RequestId,
        result: Result<Vec<FolderEntry>, IoError>,
    },
    /// The system clipboard's text, or `None` if it couldn't be read or
    /// holds no text.
    ClipboardRead {
        id: RequestId,
        text: Option<String>,
    },
    CommandOutput {
        id: RequestId,
        text: String,
    },
    /// The shell in the Session log wrote something, without escape
    /// sequences, or started or stopped reading a line `hidden`, as for a
    /// password.
    ShellOutput {
        id: RequestId,
        text: String,
        hidden: bool,
    },
    /// More of standard input, for [`STANDARD_INPUT`](crate::STANDARD_INPUT)
    /// among the files opened: whole lines, but for the last.
    InputRead {
        bytes: Vec<u8>,
    },
    /// Standard input has ended, or couldn't be read.
    InputEnded {
        result: Result<(), IoError>,
    },
    /// The exit status; `None` if the command was stopped by a signal; an
    /// error if it couldn't start.
    CommandFinished {
        id: RequestId,
        result: Result<Option<i32>, IoError>,
    },
}

/// How a file is on disk, to tell whether it's changed: when it was last
/// modified, in nanoseconds since 1970, and its size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileStamp {
    pub modified: u64,
    pub len: u64,
}

/// What's in a folder: a file, or a folder in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderEntry {
    pub name: String,
    pub folder: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IoErrorKind {
    NotFound,
    /// The name is a folder.
    IsFolder,
    Other,
}

/// New: a commit that changed a file, for [`Response::GitLog`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitLogEntry {
    /// The commit, in full.
    pub commit: String,
    /// The first line of its message.
    pub subject: String,
    /// The file's path then, from the top of the repository: it may have
    /// been renamed since.
    pub in_repo: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IoError {
    pub kind: IoErrorKind,
    pub message: String,
}
