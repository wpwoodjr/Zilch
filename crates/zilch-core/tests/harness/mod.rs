//! Scripted behaviour tests: start with given files, feed keys, check the
//! text, cursor and screen (architecture-plan.md section 6).
//!
//! A fake front end answers requests from an in-memory file system. The
//! editor has the `default` bindings, Zilch's own, and a file starts in their
//! control mode, as it does in Zilch: Esc goes to insert mode, to type.
//! Commands they leave without a key get one from [`Harness::bind`].

#![allow(dead_code)]

use std::collections::HashMap;
use zilch_core::{Editor, IoError, IoErrorKind, Key, Request, Response};

/// The bindings the tests type.
pub const SET: &str = include_str!("../../../../bindings/default.md");

pub struct Harness {
    pub editor: Editor,
    pub files: HashMap<String, Vec<u8>>,
    /// Paths that exist but can't be read.
    pub unreadable: Vec<String>,
    /// Names that are folders.
    pub folders: Vec<String>,
    pub bells: usize,
    pub redraws: usize,
    pub exited: bool,
    /// What the editor last put on the system clipboard.
    pub clipboard: Option<String>,
    /// Checkpoint files, by the path of the file they belong to.
    pub checkpoints: HashMap<String, Vec<u8>>,
    /// Files as git has them, by path and commits back from HEAD.
    pub git: HashMap<(String, usize), Vec<u8>>,
    /// Git's commits, HEAD first, back by first parents.
    pub git_log: Vec<String>,
    /// The commits that changed a file, newest first, each with the file as
    /// it was then: `bdg`'s menu. None, none to pick.
    pub file_log: Vec<(zilch_core::GitLogEntry, Vec<u8>)>,
    /// Slices of work run by `resume`.
    pub slices: usize,
    /// When false, requests wait until `answer` is called.
    pub answer_immediately: bool,
    waiting: Vec<Request>,
    /// Shell commands asked for, answered by the test.
    pub commands: Vec<(zilch_core::RequestId, String)>,
    pub stopped: Vec<zilch_core::RequestId>,
    pub shells: usize,
    /// The shell asked for in the Session log, and what's been sent to it.
    pub log_shell: Option<zilch_core::RequestId>,
    pub sent: Vec<String>,
}

impl Harness {
    /// An editor of the given size with no file open, and no line numbers
    /// (the tests were written without them; `zn` turns them on), nor
    /// change marks, whose column would be there without them
    /// (on where wanted).
    pub fn empty(width: u16, height: u16) -> Self {
        let mut editor = Editor::new(width, height);
        editor.line_numbers = false;
        editor.change_marks = false;
        // Looking for files changed outside wakes the editor every few
        // seconds, which tests of its timers don't expect: on where wanted.
        editor.set_watch_files(false);
        editor.load_markdown_bindings("default", SET);
        Harness {
            editor,
            files: HashMap::new(),
            unreadable: Vec::new(),
            folders: Vec::new(),
            bells: 0,
            redraws: 0,
            exited: false,
            clipboard: None,
            checkpoints: HashMap::new(),
            git: HashMap::new(),
            git_log: vec!["c0".into()],
            file_log: Vec::new(),
            slices: 0,
            answer_immediately: true,
            waiting: Vec::new(),
            commands: Vec::new(),
            stopped: Vec::new(),
            shells: 0,
            log_shell: None,
            sent: Vec::new(),
        }
    }

    /// An editor of the given size editing `test.txt` containing `text`.
    pub fn new(width: u16, height: u16, text: &str) -> Self {
        Self::with_bytes(width, height, text.as_bytes())
    }

    pub fn with_bytes(width: u16, height: u16, bytes: &[u8]) -> Self {
        let mut h = Self::empty(width, height);
        h.files.insert("test.txt".into(), bytes.to_vec());
        h.open("test.txt");
        h
    }

    pub fn open(&mut self, path: &str) {
        self.editor.open_files(&[path.to_string()]);
        self.service();
    }

    /// Gives commands keys, on top of the set, in control and insert
    /// modes: `h.bind(&["next_screen <F5>", "next_line <F6>"])`, for
    /// tests of commands it leaves without one. The buffers start again in
    /// control mode.
    pub fn bind(&mut self, rows: &[&str]) {
        let rows: String = rows
            .iter()
            .map(|r| format!("| {{{{{r}}}}} | |\n"))
            .collect();
        self.bind_markdown(&format!("%mode control insert\n\n| | |\n|---|---|\n{rows}"));
    }

    /// Adds a bindings file's lines to the set, as [`Self::bind`] does, for
    /// maps and modes of its own; a `%define` takes the place of the set's
    /// for that map.
    pub fn bind_markdown(&mut self, lines: &str) {
        let defines: Vec<&str> = lines
            .lines()
            .filter_map(|l| l.strip_prefix("%define "))
            .filter_map(|l| l.split_whitespace().next())
            .collect();
        let set: String = SET
            .lines()
            .filter(|l| {
                let map = l
                    .strip_prefix("%define ")
                    .and_then(|l| l.split_whitespace().next());
                !map.is_some_and(|m| defines.contains(&m))
            })
            .map(|l| format!("{l}\n"))
            .collect();
        let source = format!("{set}\n## The tests'\n\n{lines}");
        self.editor.load_markdown_bindings("default", &source);
        let warnings = self.editor.binding_warnings();
        assert!(warnings.is_empty(), "{warnings:?}");
    }

    /// Types keys written in bindings-file notation: `^X` for control keys,
    /// `\ooo` for octal codes, `\c` for a literal character, `<Name>` for
    /// named keys. Everything else, including spaces, is typed as is.
    pub fn keys(&mut self, notation: &str) {
        for key in parse(notation) {
            self.editor.handle_key(key);
            self.service();
            self.finish_work();
        }
    }

    /// Types keys faster than the screen is drawn, as in [`Self::keys`] but
    /// with the windows scrolled only after the last.
    pub fn keys_ahead(&mut self, notation: &str) {
        for key in parse(notation) {
            self.editor.handle_key(key);
            self.carry_out();
            while self.editor.is_busy() {
                self.editor.resume();
                self.carry_out();
            }
        }
        self.service();
    }

    /// Types one key without running the work it leaves waiting, as when a
    /// key arrives in the middle of a long repeat.
    pub fn key_now(&mut self, notation: &str) {
        for key in parse(notation) {
            self.editor.handle_key(key);
            self.service();
        }
    }

    /// Runs waiting work to the end, as a front end does between events.
    pub fn finish_work(&mut self) {
        while self.editor.is_busy() {
            self.editor.resume();
            self.slices += 1;
            self.service();
        }
    }

    /// The clock moves to `ms`.
    pub fn tick(&mut self, ms: u64) {
        self.editor.handle_tick(ms);
        self.service();
    }

    /// A mouse event at a screen row and column.
    pub fn mouse(&mut self, kind: zilch_core::MouseKind, row: u16, col: u16) {
        self.editor
            .handle_mouse(zilch_core::Mouse::left(kind, row, col));
        self.service();
    }

    /// Any mouse event: another button, or with modifiers.
    pub fn mouse_event(&mut self, m: zilch_core::Mouse) {
        self.editor.handle_mouse(m);
        self.service();
    }

    /// A click: press and release.
    pub fn click(&mut self, row: u16, col: u16) {
        self.mouse(zilch_core::MouseKind::Press, row, col);
        self.mouse(zilch_core::MouseKind::Release, row, col);
    }

    pub fn paste(&mut self, text: &str) {
        self.editor.handle_paste(text);
        self.service();
        self.finish_work();
    }

    /// Carries out the editor's requests, answering file requests now or
    /// later, and scrolls the windows, as a front end does before drawing.
    pub fn service(&mut self) {
        self.carry_out();
        self.editor.place_windows();
    }

    fn carry_out(&mut self) {
        loop {
            let requests = self.editor.take_requests();
            if requests.is_empty() {
                break;
            }
            for r in requests {
                match r {
                    Request::Bell => self.bells += 1,
                    Request::Redraw => self.redraws += 1,
                    Request::Exit => self.exited = true,
                    Request::SetClipboard(t) => self.clipboard = Some(t),
                    // The system clipboard, which a test sets as if another
                    // program had copied to it.
                    Request::ReadClipboard { id } => {
                        let text = self.clipboard.clone();
                        self.editor
                            .handle_response(Response::ClipboardRead { id, text });
                    }
                    Request::WriteCheckpoint { path, bytes } => {
                        self.checkpoints.insert(path, bytes);
                    }
                    Request::DeleteCheckpoint { path } => {
                        self.checkpoints.remove(&path);
                    }
                    // At once, as files are looked at quickly.
                    Request::CheckFiles { id, paths } => {
                        let stamps = paths.iter().map(|p| self.stamp(p)).collect();
                        self.editor
                            .handle_response(Response::FilesChecked { id, stamps });
                    }
                    // At once, as a folder is listed quickly.
                    Request::ListFolder { id, path } => {
                        let result = Ok(self.list_folder(&path));
                        self.editor
                            .handle_response(Response::FolderListed { id, result });
                    }
                    Request::RunCommand { id, command } => self.commands.push((id, command)),
                    Request::StopCommand { id } => self.stopped.push(id),
                    Request::StartShell { id, .. } => self.log_shell = Some(id),
                    Request::ShellInput { text, .. } => self.sent.push(text),
                    Request::Shell { id } => {
                        self.shells += 1;
                        self.commands.push((id, String::new()));
                    }
                    r if self.answer_immediately => self.answer_one(r),
                    r => self.waiting.push(r),
                }
            }
        }
    }

    /// What's in a folder, from the files and folders there are: those
    /// whose names begin with it, and the folders their names go through.
    fn list_folder(&self, path: &str) -> Vec<zilch_core::FolderEntry> {
        let path = path.strip_prefix("./").unwrap_or(path);
        let mut found: Vec<zilch_core::FolderEntry> = Vec::new();
        let names = self.files.keys().map(|n| (n, false));
        for (name, folder) in names.chain(self.folders.iter().map(|n| (n, true))) {
            let Some(rest) = name.strip_prefix(path).filter(|r| !r.is_empty()) else {
                continue;
            };
            let (name, folder) = match rest.split_once('/') {
                Some((first, _)) => (first, true),
                None => (rest, folder),
            };
            if !found.iter().any(|e| e.name == name) {
                found.push(zilch_core::FolderEntry {
                    name: name.to_string(),
                    folder,
                });
            }
        }
        found
    }

    /// How a file is, as the terminal would say: from what's in it, so it
    /// changes when that does.
    fn stamp(&self, path: &str) -> Result<zilch_core::FileStamp, IoError> {
        use std::hash::{Hash, Hasher};
        let bytes = self.files.get(path).ok_or(IoError {
            kind: IoErrorKind::NotFound,
            message: "not found".into(),
        })?;
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        bytes.hash(&mut hasher);
        Ok(zilch_core::FileStamp {
            modified: hasher.finish(),
            len: bytes.len() as u64,
        })
    }

    /// Answers requests held back while `answer_immediately` was false.
    pub fn answer(&mut self) {
        for r in std::mem::take(&mut self.waiting) {
            self.answer_one(r);
        }
        self.service();
    }

    fn answer_one(&mut self, r: Request) {
        let response = match r {
            Request::ReadFile { id, path } => {
                let result = if self.folders.contains(&path) {
                    Err(IoError {
                        kind: IoErrorKind::IsFolder,
                        message: "is a folder".into(),
                    })
                } else if self.unreadable.contains(&path) {
                    Err(IoError {
                        kind: IoErrorKind::Other,
                        message: "permission denied".into(),
                    })
                } else {
                    self.files.get(&path).cloned().ok_or(IoError {
                        kind: IoErrorKind::NotFound,
                        message: "not found".into(),
                    })
                };
                let stamp = self.stamp(&path).ok();
                Response::FileRead { id, result, stamp }
            }
            Request::ReadGitFile { id, path, back } => {
                let result = self.git.get(&(path.clone(), back)).cloned();
                let result = result.ok_or(IoError {
                    kind: IoErrorKind::Other,
                    message: format!("path '{path}' does not exist in 'HEAD~{back}'"),
                });
                Response::FileRead {
                    id,
                    result,
                    stamp: None,
                }
            }
            Request::GitCommit { id, back, .. } => Response::GitCommit {
                id,
                result: self.git_log.get(back).cloned().ok_or(IoError {
                    kind: IoErrorKind::Other,
                    message: format!("ambiguous argument 'HEAD~{back}'"),
                }),
            },
            Request::GitLog { id, .. } => Response::GitLog {
                id,
                result: Ok(self.file_log.iter().map(|(c, _)| c.clone()).collect()),
            },
            Request::ReadGitFileAt {
                id,
                commit,
                in_repo,
                ..
            } => {
                let at = |(c, _): &&(zilch_core::GitLogEntry, Vec<u8>)| {
                    c.commit == commit && c.in_repo == in_repo
                };
                let result = self.file_log.iter().find(at).map(|(_, text)| text.clone());
                Response::FileRead {
                    id,
                    result: result.ok_or(IoError {
                        kind: IoErrorKind::Other,
                        message: format!("path '{in_repo}' does not exist in '{commit}'"),
                    }),
                    stamp: None,
                }
            }
            Request::GitBack { id, commit, .. } => Response::GitBack {
                id,
                result: Ok(self.git_log.iter().position(|c| *c == commit)),
            },
            Request::ReadCheckpoint { id, path } => {
                let result = self.checkpoints.get(&path).cloned().ok_or(IoError {
                    kind: IoErrorKind::NotFound,
                    message: "not found".into(),
                });
                Response::FileRead {
                    id,
                    result,
                    stamp: None,
                }
            }
            Request::WriteFile { id, path, bytes } => {
                self.files.insert(path.clone(), bytes);
                let stamp = self.stamp(&path).ok();
                Response::FileWritten {
                    id,
                    result: Ok(()),
                    stamp,
                }
            }
            _ => return,
        };
        self.editor.handle_response(response);
    }

    /// The screen as text, one line per row, trailing spaces removed.
    pub fn screen(&self) -> String {
        self.editor.render().to_text()
    }

    /// The screen's rows, as a vector of strings. Mode lines are as they'd be
    /// without the buttons at their left: `<R> name *`, the `<R>` (or `<I>`)
    /// if the `R` is bright or not a button, the `*` if it's bright, with
    /// everything after the name where it is on the screen. A name that's a
    /// button is without its block's spaces.
    pub fn rows(&self) -> Vec<String> {
        use zilch_core::Style::{ModeLineButton, OtherModeLineButton};
        let bright = |s: &zilch_core::Span| matches!(s.style, ModeLineButton | OtherModeLineButton);
        let rows = self.editor.render().rows;
        let mut lines: Vec<String> = self.screen().lines().map(str::to_string).collect();
        for i in self.mode_line_rows() {
            let line = lines[i].clone();
            let chars: Vec<char> = line.chars().collect();
            let spans = &rows[i].spans;
            let at = |col: u16| spans.iter().rev().find(|s| s.col <= col);
            let first = &spans[0];
            let lit_r = bright(first) || first.text.len() > 3;
            // ` R   *  name`, or without the `*` (a preview's), ` R  name`.
            let (mark, star, prefix) = match chars.as_slice() {
                [' ', m, ' ', ' ', ' ', '*', ' ', ' ', ..] => {
                    (*m, at(4).is_some_and(|s| s.text == " * " && bright(s)), 8)
                }
                [' ', m, ' ', ' ', ..] => (*m, false, 4),
                // A name that's a button, without its block.
                [' ', c, ..] if *c != ' ' => {
                    let (name, after) =
                        line[1..].split_at(line[1..].find("  ").unwrap_or(line.len() - 1));
                    lines[i] = format!("{name} {after}").trim_end().to_string();
                    continue;
                }
                _ => {
                    lines[i] = line.trim_end().to_string();
                    continue;
                }
            };
            let prefix = prefix + usize::from(chars.get(prefix) == Some(&' '));
            let rest: String = chars[prefix..].iter().collect();
            let end = rest.find("  ").unwrap_or(rest.len());
            let name = &rest[..end];
            let mut left = match lit_r {
                true => format!("<{mark}> {name}"),
                false => name.to_string(),
            };
            if star {
                left.push_str(" *");
            }
            let width = prefix + name.chars().count();
            let pad = width.saturating_sub(left.chars().count());
            lines[i] = format!("{left}{}{}", " ".repeat(pad), &rest[end..])
                .trim_end()
                .to_string();
        }
        lines
    }

    /// The screen rows of the mode lines, by their look: they no longer
    /// all say `UTF-8`.
    #[allow(dead_code)]
    pub fn mode_line_rows(&self) -> Vec<usize> {
        let rows = self.editor.render().rows;
        let is_mode = |r: &zilch_core::Row| {
            let bar = |s: &zilch_core::Span| {
                use zilch_core::Style::{ModeLine, OtherModeLine};
                matches!(s.style, ModeLine | OtherModeLine)
            };
            r.spans.iter().any(bar)
        };
        (0..rows.len()).filter(|&i| is_mode(&rows[i])).collect()
    }

    /// The screen's rows from column `from` up to `to`, as `rows` has them
    /// (with panes, one pane's).
    pub fn columns(&self, from: usize, to: usize) -> Vec<String> {
        let rows = self.rows();
        let cut = |r: &String| -> String {
            let s: String = r.chars().skip(from).take(to - from).collect();
            s.trim_end().to_string()
        };
        rows.iter().map(cut).collect()
    }

    /// (column, row) of the cursor on the screen.
    pub fn cursor(&self) -> (u16, u16) {
        self.editor.render().cursor
    }

    pub fn text(&self) -> String {
        self.editor.current_text()
    }

    pub fn message(&self) -> String {
        self.editor.message().to_string()
    }
}

/// Parses key notation (see [`Harness::keys`]).
pub fn parse(s: &str) -> Vec<Key> {
    let chars: Vec<char> = s.chars().collect();
    let mut keys = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        i += 1;
        match c {
            '^' if i < chars.len() => {
                keys.push(Key::ctrl(chars[i]));
                i += 1;
            }
            '\\' if i < chars.len() && chars[i].is_digit(8) => {
                let mut n = 0;
                while i < chars.len() && chars[i].is_digit(8) {
                    n = n * 8 + chars[i].to_digit(8).unwrap();
                    i += 1;
                }
                keys.push(Key::Char(char::from_u32(n).unwrap()));
            }
            '\\' if i < chars.len() => {
                keys.push(Key::Char(chars[i]));
                i += 1;
            }
            // `<Name>` for a named key; otherwise `<` is typed as is.
            '<' => {
                // A name can have a `>` in it: `<A->>`.
                let named = (i..chars.len())
                    .filter(|&n| chars[n] == '>')
                    .take(2)
                    .find_map(|n| {
                        let name: String = chars[i..n].iter().collect();
                        Key::from_name(&name).map(|k| (k, n - i))
                    });
                match named {
                    Some((key, len)) => {
                        keys.push(key);
                        i += len + 1;
                    }
                    None => keys.push(Key::Char('<')),
                }
            }
            c => keys.push(Key::Char(c)),
        }
    }
    keys
}

/// Text of `n` numbered lines: "line 1\nline 2\n...".
/// A mode line without its buttons, for what it says about its buffer.
pub fn without_buttons(bar: &str) -> &str {
    bar.trim_end_matches(['≡', '—', '│', '=', '+', '-', '×', ' '])
}

pub fn numbered_lines(n: usize) -> String {
    (1..=n).map(|i| format!("line {i}\n")).collect()
}
