//! Scripted behaviour tests: start with given files, feed keys, check the
//! text, cursor and screen (architecture-plan.md section 6).
//!
//! A fake front end answers requests from an in-memory file system.

#![allow(dead_code)]

use std::collections::HashMap;
use zilch_core::{Editor, IoError, IoErrorKind, Key, Request, Response};

pub struct Harness {
    pub editor: Editor,
    pub files: HashMap<String, Vec<u8>>,
    /// Paths that exist but can't be read.
    pub unreadable: Vec<String>,
    pub bells: usize,
    pub redraws: usize,
    pub exited: bool,
    /// When false, requests wait until `answer` is called.
    pub answer_immediately: bool,
    waiting: Vec<Request>,
}

impl Harness {
    /// An editor of the given size with no file open.
    pub fn empty(width: u16, height: u16) -> Self {
        Harness {
            editor: Editor::new(width, height),
            files: HashMap::new(),
            unreadable: Vec::new(),
            bells: 0,
            redraws: 0,
            exited: false,
            answer_immediately: true,
            waiting: Vec::new(),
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

    /// Types keys written in bindings-file notation: `^X` for control keys,
    /// `\ooo` for octal codes, `\c` for a literal character, `<Name>` for
    /// named keys. Everything else, including spaces, is typed as is.
    pub fn keys(&mut self, notation: &str) {
        for key in parse(notation) {
            self.editor.handle_key(key);
            self.service();
        }
    }

    pub fn paste(&mut self, text: &str) {
        self.editor.handle_paste(text);
        self.service();
    }

    /// Carries out the editor's requests, answering file requests now or
    /// later.
    pub fn service(&mut self) {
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
                    r if self.answer_immediately => self.answer_one(r),
                    r => self.waiting.push(r),
                }
            }
        }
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
                let result = if self.unreadable.contains(&path) {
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
                Response::FileRead { id, result }
            }
            Request::WriteFile { id, path, bytes } => {
                self.files.insert(path, bytes);
                Response::FileWritten { id, result: Ok(()) }
            }
            _ => return,
        };
        self.editor.handle_response(response);
    }

    /// The screen as text, one line per row, trailing spaces removed.
    pub fn screen(&self) -> String {
        self.editor.render().to_text()
    }

    /// The screen's rows, as a vector of strings.
    pub fn rows(&self) -> Vec<String> {
        self.screen().lines().map(str::to_string).collect()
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
            '<' => match chars[i..].iter().position(|&c| c == '>') {
                Some(len) => {
                    let name: String = chars[i..i + len].iter().collect();
                    keys.push(Key::from_name(&name).expect("known key name"));
                    i += len + 1;
                }
                None => keys.push(Key::Char('<')),
            },
            c => keys.push(Key::Char(c)),
        }
    }
    keys
}

/// Text of `n` numbered lines: "line 1\nline 2\n...".
pub fn numbered_lines(n: usize) -> String {
    (1..=n).map(|i| format!("line {i}\n")).collect()
}
