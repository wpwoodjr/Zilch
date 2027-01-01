//! The prompt line (the original's `PROMPT.BND`): a one-line editor on the
//! message line, with recall of earlier answers.

use crate::bindings::Mode;
use crate::buffer::BufferId;
use crate::editor::Then;
use crate::paths::{Folders, split_path, windows_like};
use crate::requests::FolderEntry;

/// Answers remembered for recall. (The original remembered 5,
/// `WOOD/NEW.DOC`, 17-Nov-1986, and in the end 7, `PROMPT.CMN`.)
pub const RECALL_LINES: usize = 50;

/// New (the user's, 2026-12-24): where `^@` was typed at a prompt, the
/// place a macro will have the user type, shown as `<prompt>` as a line
/// break shows as `<newline>`; not part of the answer. A character of
/// Unicode's private use area, which text doesn't have.
pub const USERS_PART: char = '\u{E000}';

/// New: what stands for a line break in an answer while one of the text's
/// commands works on it (`Editor::run_on_answer`), so the answer is one
/// line to them, as it's one row on the screen. Private use, as above.
pub const LINE_BREAK: char = '\u{E001}';

/// New (the user's, 2026-12-26): the text's commands that work on an
/// answer, as they do on a line of a file, so keys do the same in both
/// (`default`). With `select_` before a movement's name, they select.
const ANSWER_COMMANDS: &[&str] = &[
    "previous_character",
    "next_character",
    "previous_word",
    "next_word",
    "beginning_of_line",
    "beginning_of_text_or_line",
    "end_of_line",
    "delete_previous_character",
    "delete_next_character",
    "delete_previous_word",
    "delete_next_word",
    "delete_line",
    "delete_to_end_of_line",
    "delete_to_beginning_of_line",
    "select_all",
    "copy",
    "cut",
];

/// Whether a command is one of the text's that works on an answer.
pub fn edits_answer(name: &str) -> bool {
    let base = crate::commands::selecting(name).map_or(name, |c| c.name);
    ANSWER_COMMANDS.contains(&base)
}

/// Where a file or buffer that's visited is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Where {
    /// In the current pane, in place of what's there.
    Here,
    /// In a new window below.
    Below,
    /// In a new pane beside the current one.
    Beside,
}

/// What to do with the answer. Holds only IDs, checked again on resuming.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// "Save file [Y/n]?" while exiting.
    ExitSave(BufferId),
    /// New: whether to write over a file another buffer has, which this one
    /// then takes the place of.
    WriteOverBuffer {
        buffer: BufferId,
        other: BufferId,
        then: crate::editor::Then,
    },
    /// New: whether to write over a file changed outside since it was read.
    WriteChanged {
        buffer: BufferId,
        then: crate::editor::Then,
    },
    /// "Save 3 files before exiting [y/n]?"
    ExitAll,
    /// `^P`: the file to write the region of this buffer to.
    WriteRegion(BufferId),
    /// New (the user's, 2026-12-25): what VS Code's find box at the top
    /// of the window is searching for, as it's typed (find.rs).
    Find,
    /// `wv` (in a new window) and `wc` (here).
    VisitFile { to: Where },
    /// `wb` (in a new window) and `wx` (here).
    VisitBuffer { to: Where },
    /// `wr`: replace the buffer's text with a file's.
    ReadFile(BufferId),
    /// `wi`: insert a file at the cursor.
    InsertFile(BufferId),
    /// New: `bdf`, the file to compare a buffer with (preview.rs).
    CompareWith(BufferId),
    /// New: `bdb`, the buffer to compare a buffer with (preview.rs).
    CompareWithBuffer(BufferId),
    /// New: `bdg`, how many commits back from HEAD to compare a buffer with
    /// its file as git has it (preview.rs).
    DiffWithGit(BufferId),
    /// `#`: the page to go to.
    Page,
    /// `goto_line`: the line to go to.
    Line,
    /// `wm`: the buffer's language.
    Language,
    /// `xdcl`: a shell command.
    ShellCommand,
    /// New: a password a command in the Session log's shell is waiting for:
    /// not shown, nor kept to recall or in a macro.
    ShellPassword,
    /// `xw` and `xg`: the macro file.
    MacroFile { write: bool },
    /// `ww`, or writing a buffer that has no file: the file to write it to,
    /// which becomes its file.
    WriteAs { buffer: BufferId, then: Then },
}

impl Purpose {
    /// New: whether it's text to search for, or to replace it with, which
    /// can be of several lines: the find box's.
    pub fn is_search(self) -> bool {
        self == Purpose::Find
    }

    /// New: the find box's, shown in the window, not on the message line.
    pub fn is_find(self) -> bool {
        self == Purpose::Find
    }

    /// New: whether the answer is a file's name, so a list of files goes
    /// with the question.
    pub fn asks_for_file(self) -> bool {
        matches!(
            self,
            Purpose::WriteRegion(_)
                | Purpose::VisitFile { .. }
                | Purpose::ReadFile(_)
                | Purpose::InsertFile(_)
                | Purpose::CompareWith(_)
                | Purpose::MacroFile { .. }
                | Purpose::WriteAs { .. }
        )
    }

    /// New: whether the answer is a buffer's name, so a list of buffers goes
    /// with the question: as of files, but with no folders.
    pub fn asks_for_buffer(self) -> bool {
        matches!(
            self,
            Purpose::VisitBuffer { .. } | Purpose::CompareWithBuffer(_)
        )
    }

    /// What's typed, split into the folder to list and what narrows the
    /// list. Buffers have no folders.
    pub fn split(self, answer: &str) -> (&str, &str) {
        match self.asks_for_buffer() {
            true => ("", answer),
            false => split_path(answer),
        }
    }

    /// The answer that a name in the list of `path` gives.
    pub fn answer_for(self, path: &str, name: &str, folders: &Folders) -> String {
        match self.asks_for_buffer() {
            true => name.to_string(),
            false => folders.join(path, name),
        }
    }
}

/// The folder a question for a file is listing: as typed, and what's in
/// it, or None while it's being read. For a question for a buffer, the
/// buffers, as if files in a folder with no name.
#[derive(Clone, Debug)]
pub struct Folder {
    pub path: String,
    pub entries: Option<Vec<FolderEntry>>,
}

/// What an answer that's more than a name has in it: separators or quotes.
pub const SEVERAL: [char; 4] = [',', ' ', '"', '\''];

/// A name in an answer that can have several.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Name {
    /// Where it starts, in characters, its quote included.
    pub start: usize,
    /// Without its quotes.
    pub text: String,
    /// Whether only spaces are between it and the name before, so it starts
    /// a page.
    pub page: bool,
}

/// The names in an answer, as on the command line: a comma, with or without
/// spaces around it, is between two that share a page, and spaces alone
/// between two that don't. Quotes, as a shell's, around a name or the end of
/// its path (`src/"a b.txt"`), keep either in it; one not closed goes on to
/// the end. Always at least one name; the last is empty after a separator.
pub fn names(answer: &str) -> Vec<Name> {
    let mut found = Vec::new();
    let mut name = Name::default();
    let mut quote = None;
    for (i, c) in answer.chars().enumerate() {
        let starts = name.text.is_empty() || name.text.ends_with(['/', '\\']);
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (Some(_), _) => name.text.push(c),
            (None, ',' | ' ') => {
                if name.start < i {
                    found.push(std::mem::take(&mut name));
                    name.page = true;
                }
                name.start = i + 1;
                name.page &= c == ' ';
            }
            (None, '"' | '\'') if starts => quote = Some(c),
            (None, _) => name.text.push(c),
        }
    }
    found.push(name);
    found
}

/// A name as it goes in an answer that can have several: in quotes if it
/// has to be. A folder's quote is left open, for the rest of the name.
pub fn quoted(name: &str) -> String {
    let mut name = quoted_whole(name);
    if name.ends_with(['"', '\'']) && name[..name.len() - 1].ends_with(['/', '\\']) {
        name.pop();
    }
    name
}

/// The same for a name that's only a name, as a buffer's is, with nothing to
/// come after it.
pub fn quoted_whole(name: &str) -> String {
    let quote = |c: char| matches!(c, '"' | '\'');
    let starts = |part: &str| part.starts_with(quote);
    if !name.contains([',', ' ']) && !name.split(['/', '\\']).any(starts) {
        return name.to_string();
    }
    let q = if name.contains('"') { '\'' } else { '"' };
    format!("{q}{name}{q}")
}

/// Whether a name has wildcards: `*`, `?`, or `[` with a `]` after it.
pub fn is_pattern(name: &str) -> bool {
    name.contains(['*', '?'])
        || name
            .split_once('[')
            .is_some_and(|(_, rest)| rest.chars().skip(1).any(|c| c == ']'))
}

/// Whether a name is what a pattern with wildcards matches, ignoring case or
/// not: `*` is any characters, `?` is one, and `[a-c]`
/// one of those (`[!a-c]` or `[^a-c]`, one that isn't).
fn wild_match(pattern: &str, name: &str, any_case: bool) -> bool {
    let chars = |s: &str| -> Vec<char> {
        match any_case {
            true => s.to_lowercase().chars().collect(),
            false => s.chars().collect(),
        }
    };
    let (p, n) = (chars(pattern), chars(name));
    // Where the last `*` was, and how much it has matched so far.
    let mut star: Option<(usize, usize)> = None;
    let (mut i, mut j) = (0, 0);
    while j < n.len() {
        let one = match p.get(i) {
            Some('*') => {
                star = Some((i, j));
                i += 1;
                continue;
            }
            Some('?') => Some(1),
            Some('[') => match set(&p[i..]) {
                Some((len, has)) => has(n[j]).then_some(len),
                None => (n[j] == '[').then_some(1),
            },
            Some(&c) => (c == n[j]).then_some(1),
            None => None,
        };
        match (one, star) {
            (Some(len), _) => {
                i += len;
                j += 1;
            }
            // The `*` takes one more.
            (None, Some((at, upto))) => {
                star = Some((at, upto + 1));
                (i, j) = (at + 1, upto + 1);
            }
            (None, None) => return false,
        }
    }
    p[i..].iter().all(|&c| c == '*')
}

/// The `[...]` a pattern starts with: its length, and whether a character is
/// in it. None if it has no end. A `]` first in it is one of its characters.
fn set(p: &[char]) -> Option<(usize, impl Fn(char) -> bool)> {
    let not = matches!(p.get(1), Some('!' | '^'));
    let from = 1 + usize::from(not);
    let end = from + 1 + p.get(from + 1..)?.iter().position(|&c| c == ']')?;
    let inside = p[from..end].to_vec();
    let has = move |c: char| {
        let mut i = 0;
        let mut found = false;
        while i < inside.len() {
            let range = inside.get(i + 1) == Some(&'-') && i + 2 < inside.len();
            let last = if range { i + 2 } else { i };
            found |= (inside[i]..=inside[last]).contains(&c);
            i = last + 1;
        }
        found != not
    };
    Some((end + 1, has))
}

/// The files in a folder that a name with wildcards stands for, in the order
/// the list shows them: none if it has no wildcards, or is a file's own name
/// (`a[1].txt`). Not folders, nor names beginning with `.` unless it does.
/// Case counts, as in a shell, but not on Windows, which the current folder,
/// `here`, tells.
pub fn wild_files(entries: &[FolderEntry], pattern: &str, here: &str) -> Vec<String> {
    if !is_pattern(pattern) || entries.iter().any(|e| e.name == pattern) {
        return Vec::new();
    }
    let mut found: Vec<String> = entries
        .iter()
        .filter(|e| !e.folder && (pattern.starts_with('.') || !e.name.starts_with('.')))
        .filter(|e| wild_match(pattern, &e.name, windows_like(here)))
        .map(|e| e.name.clone())
        .collect();
    found.sort_by_key(|n| (n.to_lowercase(), n.clone()));
    found
}

/// Whether a name begins with what's typed. Case counts, as Return opens
/// what's typed, but not on Windows, which the current folder, `here`,
/// tells.
fn begins(name: &str, start: &str, here: &str) -> bool {
    match windows_like(here) {
        true => name.to_lowercase().starts_with(&start.to_lowercase()),
        false => name.starts_with(start),
    }
}

/// What's in the folder `path` that begins with `start`, as the list
/// shows them: `./`, the folder itself, and `../` first (but not at the top,
/// `/` or `C:\`), then folders, ending in `/`, then files, each kind in
/// order. Names beginning with `.` only if `start` does.
pub fn matching(path: &str, entries: &[FolderEntry], start: &str, here: &str) -> Vec<String> {
    let mut found: Vec<&FolderEntry> = entries
        .iter()
        .filter(|e| start.starts_with('.') || !e.name.starts_with('.'))
        .filter(|e| begins(&e.name, start, here))
        .collect();
    found.sort_by_key(|e| (!e.folder, e.name.to_lowercase(), e.name.clone()));
    let shown = |e: &&FolderEntry| match e.folder {
        true => format!("{}/", e.name),
        false => e.name.clone(),
    };
    let top = !path.is_empty() && {
        let inner = path.trim_end_matches(['/', '\\']);
        inner.is_empty() || (inner.len() == 2 && inner.ends_with(':'))
    };
    let here = ".".starts_with(start).then(|| "./".to_string());
    // `~` typed: the home folder.
    let home = (path.is_empty() && start == "~").then(|| "~/".to_string());
    let up = (!top && "..".starts_with(start)).then(|| "../".to_string());
    here.into_iter()
        .chain(home)
        .chain(up)
        .chain(found.iter().map(shown))
        .collect()
}

#[derive(Clone, Debug)]
pub struct Prompt {
    pub label: String,
    pub text: Vec<char>,
    pub cursor: usize,
    pub purpose: Purpose,
    /// The mode to return to.
    pub return_mode: Mode,
    /// Which recall entry is shown: an index into the recall list, or its
    /// length for the new entry.
    recall_index: usize,
    /// New: what the answer was when recall first left the new entry, to
    /// come back to there, as the find box's string it starts with (the
    /// user's, 2026-12-31; the original's new entry was always empty).
    draft: Option<Vec<char>>,
    /// After `^@`: the answer is being typed by the user, even in the middle
    /// of a macro, until Return (`WOOD/NEW.DOC`, Feb 27, 1987).
    pub from_user: bool,
    /// `^@` was typed while a macro was being remembered: the user typed a
    /// sample answer, which the macro leaves out, so the keys remembered
    /// aren't to be swapped for the answer (`record_prompt`).
    pub sampled: bool,
    /// New: the answers there are, for a menu of them (menu.rs), and which
    /// Return alone gives. None: there's no menu.
    pub choices: Vec<String>,
    pub current: usize,
    /// New: what's typed picks the first answer with each of its words
    /// anywhere in it, not the first it begins, and a number picks none,
    /// being an answer of its own (`bdg`'s commits; the user's,
    /// 2027-01-01).
    pub anywhere: bool,
    /// New: for a question for a file, the folder the list is of.
    pub folder: Option<Folder>,
    /// In a macro being remembered, where the keys that asked the question
    /// start and end: what the list of files or `Tab` puts in the prompt is
    /// remembered as typed after them.
    pub recorded: Option<(usize, usize)>,
    /// New: the text selected when it was asked, for the question to start
    /// with (empty if none will do), and whether it did; in a macro it
    /// doesn't, but may have when the macro was made.
    pub selected: String,
    pub started_selected: bool,
    /// It's still as it started, and shown selected: typing replaces it.
    pub fresh: bool,
    /// New: where a selection in the answer began, the cursor being its
    /// other end, made with the text's keys (Shift with a movement, `^A`).
    pub mark: Option<usize>,
    /// New: the answer before each change, for `pr_undo`, and after each
    /// undone, for `pr_redo` (`Editor::track_prompt`).
    pub undo: Vec<Step>,
    pub redo: Vec<Step>,
    /// The answer when last looked at, and whether the change before was a
    /// character typed, so a run of them is one step.
    pub seen: Option<Step>,
    pub typing: bool,
    /// After undoing or redoing to a pick from the list of files: what the
    /// list was of, and the pick, until the list shows it again.
    pub repick: Option<(String, String)>,
}

/// An answer as `pr_undo` and `pr_redo` bring it back.
#[derive(Clone, Debug)]
pub struct Step {
    pub text: Vec<char>,
    pub cursor: usize,
    /// If it was picked from the list of files, what was typed when the
    /// list was made, so that list comes back, not the folder picked.
    pub pick: Option<String>,
}

impl Prompt {
    /// Whether the answer can be several files or buffers: names separated
    /// by commas or spaces, files' with wildcards.
    pub fn takes_several(&self) -> bool {
        matches!(
            self.purpose,
            Purpose::VisitFile { .. } | Purpose::VisitBuffer { .. }
        )
    }

    /// Whether a question for a file that needs one has no name yet, not
    /// even a folder. (For a macro file, nothing means the default.)
    pub fn unnamed(&self) -> bool {
        let needs = !matches!(self.purpose, Purpose::MacroFile { .. });
        let answer = self.answer();
        self.purpose.asks_for_file()
            && needs
            && match self.takes_several() {
                true => names(&answer).iter().all(|n| n.text.is_empty()),
                false => answer.is_empty(),
            }
    }

    /// If what's typed has just begun a name where there was nothing, not
    /// even a folder, `before` being the answer then: where the name starts.
    /// Not one that starts over by itself, or with a quote.
    pub fn begun_from_nothing(&self, before: &[char]) -> Option<usize> {
        let (first, rest) = self.text.split_last()?;
        let begins = !matches!(first, '/' | '\\' | '~' | ',' | ' ' | '"' | '\'');
        let start = self.text.len() - 1;
        (self.purpose.asks_for_file()
            && begins
            && rest == before
            && self.cursor == self.text.len()
            && self.last_name(&self.answer()).start == start)
            .then_some(start)
    }

    /// Whether it can be several files.
    fn takes_files(&self) -> bool {
        self.takes_several() && self.purpose.asks_for_file()
    }

    /// The name in an answer that the list is for: the last, of several.
    pub fn last_name(&self, answer: &str) -> Name {
        match self.takes_several() {
            true => names(answer).pop().unwrap_or_default(),
            false => Name {
                text: answer.to_string(),
                ..Name::default()
            },
        }
    }

    /// The names in it before that one.
    pub fn names_before(&self, answer: &str) -> Vec<Name> {
        if !self.takes_several() {
            return Vec::new();
        }
        let mut names = names(answer);
        names.pop();
        names
    }

    /// Takes one of those out, with what's between it and the next.
    pub fn take_out(&mut self, name: &Name) {
        let names = names(&self.answer());
        if let Some(next) = names.iter().find(|n| n.start > name.start) {
            self.text.drain(name.start..next.start);
            self.end();
        }
    }

    /// The answer with another name in place of that one.
    pub fn with_name(&self, name: &str) -> String {
        if !self.takes_several() {
            return name.to_string();
        }
        let start = self.last_name(&self.answer()).start;
        let before: String = self.text[..start].iter().collect();
        before + &self.quoted(name)
    }

    /// A name as it goes in the answer: in quotes if it has to be, where
    /// there can be several.
    pub fn quoted(&self, name: &str) -> String {
        match self.takes_several() {
            true if self.purpose.asks_for_buffer() => quoted_whole(name),
            true => quoted(name),
            false => name.to_string(),
        }
    }

    /// Puts an answer in, with the cursor at its end.
    pub fn set_answer(&mut self, answer: &str) {
        self.text = answer.chars().collect();
        self.mark = None;
        self.end();
    }

    /// What's selected in the answer, start and end, if anything: all of it
    /// as it started, or what the text's keys selected.
    pub fn selection(&self) -> Option<(usize, usize)> {
        let len = self.text.len();
        let (a, b) = match (self.fresh, self.mark) {
            (true, _) => (0, len),
            (false, Some(m)) => (m.min(self.cursor), m.max(self.cursor)),
            (false, None) => return None,
        };
        let (a, b) = (a.min(len), b.min(len));
        (a < b).then_some((a, b))
    }

    /// Takes out what's selected, the cursor where it was. Whether there
    /// was anything.
    pub fn delete_selection(&mut self) -> bool {
        let Some((start, end)) = self.selection() else {
            return false;
        };
        self.text.drain(start..end);
        self.cursor = start;
        self.fresh = false;
        self.mark = None;
        true
    }

    /// The answer as it is now, as a step for `pr_undo`.
    pub fn step(&self, pick: Option<String>) -> Step {
        Step {
            text: self.text.clone(),
            cursor: self.cursor,
            pick,
        }
    }

    /// The answer to a question for a file with its names as short as they
    /// can be.
    pub fn tidied(&self, folders: &Folders) -> String {
        let answer = self.answer();
        if !self.purpose.asks_for_file() {
            return answer;
        }
        if !self.takes_several() {
            return folders.tidy(&answer);
        }
        let names = names(&answer);
        let first = names.first().map_or(self.text.len(), |n| n.start);
        let mut out: String = self.text[..first].iter().collect();
        for (i, n) in names.iter().enumerate() {
            let end = names.get(i + 1).map_or(self.text.len(), |n| n.start);
            let typed: String = self.text[n.start..end].iter().collect();
            let last = i + 1 == names.len();
            if n.text.is_empty() || (!last && n.text.ends_with(['/', '\\'])) {
                out += &typed;
                continue;
            }
            out += &quoted(&folders.tidy(&n.text));
            if !last {
                let name = typed.trim_end_matches([',', ' ']);
                out += &typed[name.len()..];
            }
        }
        out
    }

    /// A name after another starts in its folder, as the first does in the
    /// last used: that folder, given the names. None if there's none
    /// before the last.
    fn folder_before(names: &[Name], folders: &Folders) -> Option<String> {
        let name = names.iter().rev().find(|n| !n.text.is_empty())?;
        Some(folders.folder_in_full(split_path(folders.effective(&name.text)).0))
    }

    /// Whether nothing has been typed after the folder the last of several
    /// names started with.
    pub fn only_started(&self, folders: &Folders) -> bool {
        if !self.takes_files() {
            return false;
        }
        let mut names = names(&self.answer());
        let last = names.pop().unwrap_or_default();
        Self::folder_before(&names, folders).is_some_and(|f| f == last.text)
    }

    /// Takes out the last name, if only started, and what's before it.
    pub fn drop_started(&mut self, folders: &Folders) {
        if self.only_started(folders) {
            self.text.truncate(self.last_name(&self.answer()).start);
            while self.text.pop_if(|c| matches!(c, ',' | ' ')).is_some() {}
            self.end();
        }
    }

    /// If a comma or a space has just been typed at the end, `before` being
    /// the answer without it, the folder the next name starts with, to go
    /// after it (nothing, for a buffer). One typed before anything else is
    /// after such a folder takes the place of the one before it.
    pub fn next_folder(&mut self, before: &[char], folders: &Folders) -> Option<String> {
        let (last, rest) = self.text.split_last()?;
        let typed = matches!(last, ',' | ' ') && rest == before;
        if !self.takes_several() || !typed || self.cursor != self.text.len() {
            return None;
        }
        let separator = *last;
        self.text.pop();
        let answer = self.answer();
        let started = match self.takes_files() {
            true => self.only_started(folders),
            false => !answer.is_empty() && self.last_name(&answer).text.is_empty(),
        };
        if started {
            self.text.truncate(self.last_name(&answer).start);
            while self.text.pop_if(|c| matches!(c, ',' | ' ')).is_some() {}
        }
        self.text.push(separator);
        self.end();
        let mut names = names(&self.answer());
        // In quotes it's only a character.
        names.pop().filter(|n| n.start == self.text.len())?;
        match self.takes_files() {
            true => Self::folder_before(&names, folders).map(|f| quoted(&f)),
            false => Some(String::new()),
        }
    }

    /// What the list of files shows of the folder `path`, whose entries
    /// these are, for what's typed after it, and whether it's what wildcards
    /// there match.
    pub fn files_for(
        &self,
        path: &str,
        entries: &[FolderEntry],
        start: &str,
        here: &str,
    ) -> (Vec<String>, bool) {
        if self.purpose.asks_for_buffer() {
            let names = entries.iter().map(|e| &e.name);
            let begin = names.filter(|n| begins(n, start, here));
            return (begin.cloned().collect(), false);
        }
        if self.takes_several() {
            let files = wild_files(entries, start, here);
            if !files.is_empty() {
                return (files, true);
            }
        }
        (matching(path, entries, start, here), false)
    }

    pub fn new(label: &str, purpose: Purpose, return_mode: Mode, recall: &Recall) -> Self {
        Prompt {
            label: label.into(),
            text: Vec::new(),
            cursor: 0,
            purpose,
            return_mode,
            recall_index: recall.entries.len(),
            draft: None,
            from_user: false,
            sampled: false,
            choices: Vec::new(),
            current: 0,
            anywhere: false,
            folder: None,
            recorded: None,
            selected: String::new(),
            started_selected: false,
            fresh: false,
            mark: None,
            undo: Vec::new(),
            redo: Vec::new(),
            seen: None,
            typing: false,
            repick: None,
        }
    }

    /// Whether the answer isn't to be shown or kept: a password.
    pub fn hides(&self) -> bool {
        matches!(self.purpose, Purpose::ShellPassword)
    }

    /// Some of the answer, as the message line shows it.
    pub fn shown(&self, text: &str) -> String {
        match self.hides() {
            true => "•".repeat(text.chars().count()),
            false => crate::screen::spelled_out(text),
        }
    }

    pub fn answer(&self) -> String {
        self.text.iter().filter(|&&c| c != USERS_PART).collect()
    }

    /// What the list of files is for: the answer, or for a pick brought
    /// back by undoing, what was typed when it was picked.
    pub fn listed_for(&self) -> String {
        let answer = self.answer();
        match &self.repick {
            Some((typed, pick)) if *pick == answer => typed.clone(),
            _ => answer,
        }
    }

    pub fn insert(&mut self, c: char) {
        self.text.insert(self.cursor, c);
        self.cursor += 1;
    }

    pub fn kill_to_beginning(&mut self) {
        self.text.drain(..self.cursor);
        self.cursor = 0;
    }

    pub fn end(&mut self) {
        self.cursor = self.text.len();
    }

    /// Shows the previous recall entry; before the oldest comes the new
    /// entry again, as it was.
    pub fn recall_previous(&mut self, recall: &Recall) {
        let n = recall.entries.len();
        self.keep_draft(n);
        self.recall_index = if self.recall_index == 0 {
            n
        } else {
            self.recall_index - 1
        };
        self.show_recall(recall);
    }

    pub fn recall_next(&mut self, recall: &Recall) {
        let n = recall.entries.len();
        self.keep_draft(n);
        self.recall_index = if self.recall_index >= n {
            0
        } else {
            self.recall_index + 1
        };
        self.show_recall(recall);
    }

    /// On the new entry, remembers what it says, to come back to.
    fn keep_draft(&mut self, n: usize) {
        if self.recall_index >= n {
            self.draft = Some(self.text.clone());
        }
    }

    fn show_recall(&mut self, recall: &Recall) {
        self.text = match recall.entries.get(self.recall_index) {
            Some(s) => s.chars().collect(),
            None => self.draft.clone().unwrap_or_default(),
        };
        self.mark = None;
        self.cursor = self.text.len();
    }
}

/// Earlier answers, oldest first.
#[derive(Clone, Debug, Default)]
pub struct Recall {
    entries: Vec<String>,
}

impl Recall {
    /// Remembers an answer, unless it's empty or the same as the last one.
    pub fn add(&mut self, s: &str) {
        if s.is_empty() || self.entries.last().is_some_and(|l| l == s) {
            return;
        }
        if self.entries.len() == RECALL_LINES {
            self.entries.remove(0);
        }
        self.entries.push(s.into());
    }

    /// The answers, oldest first, for the session.
    pub fn entries(&self) -> &[String] {
        &self.entries
    }

    /// A session's answers, oldest first, as many as are kept.
    pub fn from_entries(entries: &[String]) -> Recall {
        let mut recall = Recall::default();
        for s in entries {
            recall.add(s);
        }
        recall
    }
}

/// Whether an answer means yes: its first letter is `y`, or with a default of
/// yes, anything but `n` (the original's `q_pr_ask`).
pub fn is_yes(answer: &str, default: bool) -> bool {
    match answer.chars().next().map(|c| c.to_ascii_lowercase()) {
        Some('y') => true,
        Some('n') => false,
        _ => default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// In `default`, a key for one of the text's commands at a question does
    /// what it does in the text, so the two can't drift apart.
    #[test]
    fn new_s_answer_keys_are_the_text_s() {
        let mut e = crate::editor::Editor::new(80, 24);
        let source = crate::md_bindings::built_in("default").expect("default");
        e.load_markdown_bindings("default", source);
        let b = &e.bindings;
        let edit = crate::bindings::Mode::Insert;
        let mut checked = 0;
        for name in ANSWER_COMMANDS
            .iter()
            .flat_map(|n| [n.to_string(), format!("select_{n}")])
        {
            for keys in b.all_keys_for(Mode::Prompt, &name) {
                let same = matches!(
                    b.lookup(edit, keys),
                    crate::bindings::Lookup::Found(crate::bindings::Action::Command(c)) if *c == name
                );
                assert!(same, "{name} on {}", crate::bindings::to_notation(keys));
                checked += 1;
            }
        }
        assert!(checked > 20, "{checked}");
    }

    #[test]
    fn recall_cycles_through_the_new_entry() {
        let mut r = Recall::default();
        r.add("a");
        r.add("b");
        r.add("b");
        let mut p = Prompt::new("? ", Purpose::ExitAll, Mode::Control, &r);
        p.recall_previous(&r);
        assert_eq!(p.answer(), "b");
        p.recall_previous(&r);
        assert_eq!(p.answer(), "a");
        p.recall_previous(&r);
        assert_eq!(p.answer(), "");
        p.recall_next(&r);
        assert_eq!(p.answer(), "a");
    }

    /// New: the new entry comes back as it was, as the find box's string
    /// it starts with (the user's, 2026-12-31).
    #[test]
    fn recall_comes_back_to_what_was_there() {
        let mut r = Recall::default();
        r.add("a");
        let mut p = Prompt::new("? ", Purpose::ExitAll, Mode::Control, &r);
        for c in "diffs".chars() {
            p.insert(c);
        }
        p.recall_previous(&r);
        assert_eq!(p.answer(), "a");
        p.recall_previous(&r);
        assert_eq!(p.answer(), "diffs");
        p.recall_next(&r);
        p.recall_next(&r);
        assert_eq!(p.answer(), "diffs");
        // With nothing to recall, it stays.
        let none = Recall::default();
        let mut p = Prompt::new("? ", Purpose::ExitAll, Mode::Control, &none);
        p.insert('x');
        p.recall_previous(&none);
        assert_eq!(p.answer(), "x");
    }

    #[test]
    fn recall_keeps_the_last() {
        let mut r = Recall::default();
        for i in 0..RECALL_LINES + 2 {
            r.add(&i.to_string());
        }
        assert_eq!(r.entries.len(), RECALL_LINES);
        assert_eq!(r.entries[0], "2");
    }

    #[test]
    fn yes_and_no() {
        assert!(is_yes("", true));
        assert!(!is_yes("", false));
        assert!(is_yes("Yes", false));
        assert!(!is_yes("no", true));
        assert!(is_yes("x", true));
        assert!(!is_yes("x", false));
    }

    #[test]
    fn wildcards() {
        for (pattern, yes, no) in [
            ("*.rs", "main.rs", "main.rst"),
            ("M*.rs", "Main.rs", "main.rs"),
            ("m*n.*", "mean.main.n", "main"),
            ("?.c", "a.c", "ab.c"),
            ("a**b", "ab", "abc"),
            ("[a-c]x", "bx", "dx"),
            ("[!a-c]x", "dx", "bx"),
            ("[]x]y", "]y", "ay"),
            ("[a-]", "-", "b"),
            ("*[0-9]", "v10", "v10a"),
            ("*é?", "caféx", "café"),
        ] {
            assert!(is_pattern(pattern), "{pattern}");
            assert!(wild_match(pattern, yes, false), "{pattern} {yes}");
            assert!(!wild_match(pattern, no, false), "{pattern} {no}");
        }
        assert!(!is_pattern("a[1.txt"));
        assert!(!is_pattern("a[]"));
        assert!(!is_pattern("notes.txt"));
        // Nor does a long run of stars take long.
        assert!(!wild_match(&"*a".repeat(30), &"a".repeat(29), false));
        // On Windows, names ignore case.
        let entries = ["Main.rs", "lib.RS"].map(|n| FolderEntry {
            name: n.into(),
            folder: false,
        });
        assert_eq!(wild_files(&entries, "*.rs", "/home/me"), ["Main.rs"]);
        assert_eq!(
            wild_files(&entries, "*.rs", "C:\\me"),
            ["lib.RS", "Main.rs"]
        );
    }

    #[test]
    fn several_names() {
        let all = |answer| -> Vec<(usize, String)> {
            let names = names(answer).into_iter();
            names.map(|n| (n.start, n.text)).collect()
        };
        let one = |at: usize, text: &str| (at, text.to_string());
        assert_eq!(all(""), [one(0, "")]);
        assert_eq!(all("my file"), [one(0, "my"), one(3, "file")]);
        assert_eq!(all("'my file'"), [one(0, "my file")]);
        assert_eq!(all(", a,,  b,"), [one(2, "a"), one(7, "b"), one(9, "")]);
        let pages = |answer| -> String {
            let names = names(answer).into_iter();
            names.map(|n| if n.page { '|' } else { '-' }).collect()
        };
        assert_eq!(pages("a b,c , d ,e  f "), "-|---||");
        assert_eq!(pages(" a ,"), "--");
        assert_eq!(
            all("x, \"a,b\",c"),
            [one(0, "x"), one(3, "a,b"), one(9, "c")]
        );
        assert_eq!(all("src/'a,b'"), [one(0, "src/a,b")]);
        assert_eq!(all("\"a,b/c"), [one(0, "a,b/c")]);
        assert_eq!(all("don't,won't"), [one(0, "don't"), one(6, "won't")]);
        for name in ["a b", "a,b", "'tis", "x/\"a", " a", "don't", "a,\"b"] {
            assert_eq!(names(&quoted(name))[0].text, name);
            assert_eq!(names(&quoted(name)).len(), 1);
        }
        assert_eq!(quoted("a,b/"), "\"a,b/");
        assert_eq!(quoted("a b"), "\"a b\"");
    }
}
