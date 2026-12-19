//! The prompt line (the original's `PROMPT.BND`): a one-line editor on the
//! message line, with recall of earlier answers.

use crate::bindings::Mode;
use crate::buffer::BufferId;
use crate::editor::Then;
use crate::requests::FolderEntry;
use crate::word;

/// Answers remembered for recall. (The original remembered 5,
/// `WOOD/NEW.DOC`, 17-Nov-1986, and in the end 7, `PROMPT.CMN`.)
pub const RECALL_LINES: usize = 50;

/// What to do with the answer. Holds only IDs, checked again on resuming.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// "Save file [Y/n]?" while exiting.
    ExitSave(BufferId),
    /// "Save 3 files before exiting [y/n]?"
    ExitAll,
    /// `^P`: the file to write the region of this buffer to.
    WriteRegion(BufferId),
    /// `/` and `\\`: the string to search for.
    Search {
        forward: bool,
        count: usize,
        /// New: the answer is the text selected (`Prompt::selected`), here
        /// and in query replace.
        selected: bool,
    },
    /// `c`: the string to replace, then what to replace it with.
    ReplaceOld {
        count: usize,
        selected: bool,
    },
    ReplaceNew {
        count: usize,
        selected: bool,
    },
    /// `wv` (in a new window) and `wc`.
    VisitFile {
        new_window: bool,
    },
    /// `wb` (in a new window) and `wx`.
    VisitBuffer {
        new_window: bool,
    },
    /// `wr`: replace the buffer's text with a file's.
    ReadFile(BufferId),
    /// `wi`: insert a file at the cursor.
    InsertFile(BufferId),
    /// `#`: the page to go to.
    Page,
    /// `goto_line`: the line to go to.
    Line,
    /// `wm`: the buffer's language.
    Language,
    /// `xdcl`: a shell command.
    ShellCommand,
    /// `xw` and `xg`: the macro file.
    MacroFile {
        write: bool,
    },
    /// `ww`, or writing a buffer that has no file: the file to write it to,
    /// which becomes its file.
    WriteAs {
        buffer: BufferId,
        then: Then,
    },
}

impl Purpose {
    /// New: whether it's text to search for, or to replace it with, which
    /// can be of several lines.
    pub fn is_search(self) -> bool {
        matches!(
            self,
            Purpose::Search { .. } | Purpose::ReplaceOld { .. } | Purpose::ReplaceNew { .. }
        )
    }

    /// Notes whether the answer is the text selected.
    pub fn set_selected(&mut self, is: bool) {
        if let Purpose::Search { selected, .. } | Purpose::ReplaceOld { selected, .. } = self {
            *selected = is;
        }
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
                | Purpose::MacroFile { .. }
                | Purpose::WriteAs { .. }
        )
    }

    /// New: whether the answer is a buffer's name, so a list of buffers goes
    /// with the question: as of files, but with no folders.
    pub fn asks_for_buffer(self) -> bool {
        matches!(self, Purpose::VisitBuffer { .. })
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
    pub fn answer_for(self, path: &str, name: &str, here: &str, home: &str) -> String {
        match self.asks_for_buffer() {
            true => name.to_string(),
            false => join(path, name, here, home),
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

/// A name typed split into its folder, up to and with the last separator,
/// and the rest.
pub fn split_path(answer: &str) -> (&str, &str) {
    let at = answer.rfind(['/', '\\']).map_or(0, |i| i + 1);
    answer.split_at(at)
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

/// A name from the list of the folder `path`, after it: `../` after a
/// folder named goes back out of it, as `cd` does (`src/` and `../` give
/// `./`, `./` and `../` give `../`), and after `..` or nothing, up another.
/// `./` is the folder listed itself, so the prompt says which, and a name
/// after `./` goes without it, as the answer does (`without_dot`). With
/// the current folder, `here`, and `home`, it's in full (`in_full`), so it
/// says where it is; the answer is as short as it can be (`tidy`).
pub fn join(path: &str, name: &str, here: &str, home: &str) -> String {
    in_full(&joined(path, name), here, home)
}

fn joined(path: &str, name: &str) -> String {
    if name == "./" {
        return match path {
            "" => "./".to_string(),
            _ => path.to_string(),
        };
    }
    if name == "../" && !path.ends_with("//") {
        let (parent, last) = split_path(path.trim_end_matches(['/', '\\']));
        match last {
            "." => return format!("{parent}../"),
            "" | ".." | "~" => {}
            _ if last.ends_with(':') => {}
            _ if parent.is_empty() => return "./".to_string(),
            _ => return parent.to_string(),
        }
    }
    without_dot(&format!("{path}{name}"))
}

/// Where a file's name starts over, as in Emacs (`substitute-in-file-name`):
/// a separator right after another (`../maps//etc` is `/etc`), or `~` and
/// a separator right after one (`../maps/~/x` is `~/x`; `../maps/~lock` is
/// a file there). Not at the very start, where `//server` and `\\server` are Windows' shared folders.
/// On Windows, which the current folder, `here`, tells, also at a drive
/// after a separator (`C:/me/D:/x` is `D:/x`).
pub fn restart_at(answer: &str, here: &str) -> usize {
    let chars: Vec<(usize, char)> = answer.char_indices().collect();
    let sep = |c: char| matches!(c, '/' | '\\');
    let mut at = 0;
    for w in 2..chars.len() {
        let (i, c) = chars[w];
        if !sep(chars[w - 1].1) {
            continue;
        }
        let home = c == '~' && chars.get(w + 1).is_some_and(|&(_, n)| sep(n));
        let next = |n: usize| chars.get(w + n).map(|&(_, c)| c);
        let drive = windows_like(here)
            && c.is_ascii_alphabetic()
            && next(1) == Some(':')
            && next(2).is_some_and(sep);
        if sep(c) || home || drive {
            at = i;
        }
    }
    at
}

/// A file's name from where it last starts over (`restart_at`).
pub fn effective<'a>(answer: &'a str, here: &str) -> &'a str {
    &answer[restart_at(answer, here)..]
}

/// A relative path made as short as it can be from the current folder,
/// `here` (absolute; or empty, unknown, as on the web): from
/// `/h/zilch/bindings`, `../../zilch/` is `../`, and `../bindings/x` is
/// `x`. A name from `~` becomes relative if that's no longer: with `/h`
/// as `home`, `~/zilch/` is `../`, but `~/other/` stays. Absolute paths do
/// too, unless the current folder isn't in the home folder, as the question
/// then starts with one: that's relative if it's shorter. Paths that go
/// above the top stay as they are. Either separator will do,
/// as on Windows.
pub fn tidy(path: &str, here: &str, home: &str) -> String {
    if let Some(rest) = path.strip_prefix('~') {
        if home.is_empty() || here.is_empty() || !rest.starts_with(['/', '\\']) {
            return path.to_string();
        }
        return relative(&format!("{home}{rest}"), here)
            .filter(|r| r.chars().count() <= path.chars().count())
            .unwrap_or_else(|| path.to_string());
    }
    let absolute = path.starts_with(['/', '\\']) || path.get(1..2) == Some(":");
    if here.is_empty() || path.is_empty() {
        return path.to_string();
    }
    if absolute {
        return match in_full(here, here, home).starts_with('~') {
            true => None,
            false => relative(path, here),
        }
        .filter(|r| r.chars().count() <= path.chars().count())
        .unwrap_or_else(|| path.to_string());
    }
    relative(&format!("{here}/{path}"), here).unwrap_or_else(|| path.to_string())
}

/// The way from `here` to `path`, both absolute, by name only. None if
/// there's none: above the top, or on another of Windows' drives.
fn relative(path: &str, here: &str) -> Option<String> {
    let parts = |p: &str| -> Vec<String> {
        p.split(['/', '\\'])
            .filter(|c| !c.is_empty())
            .map(String::from)
            .collect()
    };
    let from = parts(here);
    let mut at: Vec<String> = Vec::new();
    for c in parts(path) {
        match c.as_str() {
            "." => {}
            ".." => {
                at.pop()?;
            }
            _ => at.push(c),
        }
    }
    // Windows' names (`C:\\...`) ignore case.
    let windows = windows_like(here);
    let alike = |a: &String, b: &String| match windows {
        true => a.to_lowercase() == b.to_lowercase(),
        false => a == b,
    };
    let same = from
        .iter()
        .zip(&at)
        .take_while(|(a, b)| alike(a, b))
        .count();
    if windows && same == 0 {
        return None;
    }
    let mut out: Vec<&str> = vec![".."; from.len() - same];
    out.extend(at[same..].iter().map(String::as_str));
    let out = out.join("/");
    Some(match path.ends_with(['/', '\\']) {
        true if out.is_empty() => "./".to_string(),
        true => format!("{out}/"),
        false => out,
    })
}

/// Whether a folder's name is Windows' (`C:\\...`, `\\\\server\\...`),
/// where names ignore case.
pub(crate) fn windows_like(folder: &str) -> bool {
    folder.get(1..2) == Some(":") || folder.starts_with('\\')
}

/// A file's name in full, to tell whether two names are the same file:
/// `~` is the home folder, `home`, a relative name is from the current
/// folder, `here`, `.` and `..` are gone and separators are `/`; on Windows
/// case is ignored. Either folder may be empty, unknown (as on the web).
/// By name only, without asking the file system, so links aren't followed.
pub fn full_name(path: &str, here: &str, home: &str) -> String {
    let out = absolute(path, here, home);
    match windows_like(here) || windows_like(home) {
        true => out.to_lowercase(),
        false => out,
    }
}

/// A folder in full, as the list's title and its entries have it and the
/// question starts with it (`in_full`). If the current folder isn't known,
/// as it was typed.
pub fn shown_folder(path: &str, here: &str, home: &str) -> String {
    match path {
        "" if here.is_empty() => String::new(),
        "" => in_full("./", here, home),
        _ => in_full(path, here, home),
    }
}

/// A name in full, to say where it is: from `~` if it's in the home folder,
/// else from the top. A folder's ends in `/`. If the current folder isn't
/// known, as short as it can be.
pub fn in_full(path: &str, here: &str, home: &str) -> String {
    let from_home = path.starts_with("~/") || path.starts_with("~\\");
    let full = absolute(path, here, home);
    let whole = full.starts_with('/') || full.get(1..2) == Some(":");
    if path.is_empty() || !whole || (from_home && home.is_empty()) {
        return tidy(path, here, home);
    }
    // `//server/share` on Windows.
    let given = if path.starts_with(['/', '\\']) {
        path
    } else {
        here
    };
    let shared = given.starts_with("\\\\") || given.starts_with("//");
    let parts: Vec<&str> = full.split('/').collect();
    let home = absolute("", home, "");
    let home: Vec<&str> = home.split('/').collect();
    let windows = windows_like(here);
    let alike = |(a, b): (&&str, &&str)| match windows {
        true => a.to_lowercase() == b.to_lowercase(),
        false => a == b,
    };
    let inside = home.len() > 1
        && home.last() != Some(&"")
        && parts.len() >= home.len()
        && home.iter().zip(&parts).all(alike);
    let out = match inside {
        true => [&["~"], &parts[home.len()..]].concat().join("/"),
        false if shared => format!("/{full}"),
        false => full,
    };
    match path.ends_with(['/', '\\']) && !out.ends_with('/') {
        true => out + "/",
        false => out,
    }
}

/// A name in full, with `/` as the separator.
fn absolute(path: &str, here: &str, home: &str) -> String {
    let expanded = match path.strip_prefix('~') {
        Some(rest) if !home.is_empty() && (rest.is_empty() || rest.starts_with(['/', '\\'])) => {
            format!("{home}{rest}")
        }
        _ => path.to_string(),
    };
    let absolute = expanded.starts_with(['/', '\\']) || expanded.get(1..2) == Some(":");
    let whole = match absolute || here.is_empty() {
        true => expanded,
        false => format!("{here}/{expanded}"),
    };
    let rooted = whole.starts_with(['/', '\\']);
    let mut parts: Vec<&str> = Vec::new();
    for c in whole.split(['/', '\\']).filter(|c| !c.is_empty()) {
        match c {
            "." => {}
            ".." if parts.last().is_some_and(|l| *l != "..") => {
                parts.pop();
            }
            ".." if rooted => {}
            _ => parts.push(c),
        }
    }
    format!("{}{}", if rooted { "/" } else { "" }, parts.join("/"))
}

/// A file's name without a leading `./` (or `.\`), as buffers are found by
/// the name as typed: `./notes.txt` is `notes.txt`. `./` alone stays.
pub fn without_dot(name: &str) -> String {
    let mut rest = name;
    while let Some(r) = rest.strip_prefix("./").or_else(|| rest.strip_prefix(".\\"))
        && !r.is_empty()
    {
        rest = r;
    }
    rest.to_string()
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
    /// length for the new, empty entry.
    recall_index: usize,
    /// After `^@`: the answer is being typed by the user, even in the middle
    /// of a macro, until Return (`WOOD/NEW.DOC`, Feb 27, 1987).
    pub from_user: bool,
    /// `^@` was typed, for a macro being remembered: the answer is the
    /// user's when it's done, so Return now ends the question without one.
    pub for_user: bool,
    /// New: the answers there are, for a menu of them (menu.rs), and which
    /// Return alone gives. None: there's no menu.
    pub choices: Vec<String>,
    pub current: usize,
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

    /// The answer with another name in place of that one.
    pub fn with_name(&self, name: &str) -> String {
        if !self.takes_several() {
            return name.to_string();
        }
        let start = self.last_name(&self.answer()).start;
        let before: String = self.text[..start].iter().collect();
        before
            + &match self.purpose.asks_for_buffer() {
                true => quoted_whole(name),
                false => quoted(name),
            }
    }

    /// The answer to a question for a file with its names as short as they
    /// can be.
    pub fn tidied(&self, here: &str, home: &str) -> String {
        let answer = self.answer();
        if !self.purpose.asks_for_file() {
            return answer;
        }
        if !self.takes_several() {
            return tidy(&answer, here, home);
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
            out += &quoted(&tidy(&n.text, here, home));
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
    fn folder_before(names: &[Name], here: &str, home: &str) -> Option<String> {
        let name = names.iter().rev().find(|n| !n.text.is_empty())?;
        let folder = split_path(effective(&name.text, here)).0;
        Some(match shown_folder(folder, here, home) {
            f if f.is_empty() => "./".to_string(),
            f => f,
        })
    }

    /// Whether nothing has been typed after the folder the last of several
    /// names started with.
    pub fn only_started(&self, here: &str, home: &str) -> bool {
        if !self.takes_files() {
            return false;
        }
        let mut names = names(&self.answer());
        let last = names.pop().unwrap_or_default();
        Self::folder_before(&names, here, home).is_some_and(|f| f == last.text)
    }

    /// Takes out the last name, if only started, and what's before it.
    pub fn drop_started(&mut self, here: &str, home: &str) {
        if self.only_started(here, home) {
            self.text.truncate(self.last_name(&self.answer()).start);
            while self.text.pop_if(|c| matches!(c, ',' | ' ')).is_some() {}
            self.end();
        }
    }

    /// If a comma or a space has just been typed at the end, `before` being
    /// the answer without it, the folder the next name starts with, to go
    /// after it. One typed before anything else is after such a folder goes
    /// before the folder instead (`src/a, ` and not `src/a,src/ `).
    pub fn next_folder(&mut self, before: &[char], here: &str, home: &str) -> Option<String> {
        let (last, rest) = self.text.split_last()?;
        let typed = matches!(last, ',' | ' ') && rest == before;
        if !self.takes_files() || !typed || self.cursor != self.text.len() {
            return None;
        }
        let separator = *last;
        self.text.pop();
        if self.only_started(here, home) {
            self.text.truncate(self.last_name(&self.answer()).start);
        }
        self.text.push(separator);
        self.end();
        let mut names = names(&self.answer());
        // In quotes it's only a character.
        names.pop().filter(|n| n.start == self.text.len())?;
        Self::folder_before(&names, here, home).map(|f| quoted(&f))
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
            from_user: false,
            for_user: false,
            choices: Vec::new(),
            current: 0,
            folder: None,
            recorded: None,
            selected: String::new(),
            started_selected: false,
            fresh: false,
            undo: Vec::new(),
            redo: Vec::new(),
            seen: None,
            typing: false,
            repick: None,
        }
    }

    pub fn answer(&self) -> String {
        self.text.iter().collect()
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

    pub fn delete_previous(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
            self.text.remove(self.cursor);
        }
    }

    pub fn delete_next(&mut self) {
        if self.cursor < self.text.len() {
            self.text.remove(self.cursor);
        }
    }

    pub fn delete_previous_word(&mut self) {
        let end = self.cursor;
        self.word_left();
        self.text.drain(self.cursor..end);
    }

    pub fn delete_next_word(&mut self) {
        let start = self.cursor;
        self.word_right();
        self.text.drain(start..self.cursor);
        self.cursor = start;
    }

    /// By words, as in the text.
    pub fn word_left(&mut self) {
        self.cursor = word::previous(|i| self.text.get(i).copied(), self.cursor, true);
    }

    pub fn word_right(&mut self) {
        self.cursor = word::next(|i| self.text.get(i).copied(), self.cursor, true);
    }

    pub fn kill_to_beginning(&mut self) {
        self.text.drain(..self.cursor);
        self.cursor = 0;
    }

    pub fn left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub fn right(&mut self) {
        self.cursor = (self.cursor + 1).min(self.text.len());
    }

    pub fn home(&mut self) {
        self.cursor = 0;
    }

    pub fn end(&mut self) {
        self.cursor = self.text.len();
    }

    /// Shows the previous recall entry; before the oldest comes the empty
    /// new entry again.
    pub fn recall_previous(&mut self, recall: &Recall) {
        let n = recall.entries.len();
        self.recall_index = if self.recall_index == 0 {
            n
        } else {
            self.recall_index - 1
        };
        self.show_recall(recall);
    }

    pub fn recall_next(&mut self, recall: &Recall) {
        let n = recall.entries.len();
        self.recall_index = if self.recall_index >= n {
            0
        } else {
            self.recall_index + 1
        };
        self.show_recall(recall);
    }

    fn show_recall(&mut self, recall: &Recall) {
        self.text = recall
            .entries
            .get(self.recall_index)
            .map(|s| s.chars().collect())
            .unwrap_or_default();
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

    #[test]
    fn names_start_over() {
        assert_eq!(effective("../maps//etc/hosts", "/h"), "/etc/hosts");
        assert_eq!(effective("../maps/~/x", "/h"), "~/x");
        assert_eq!(effective(".//", "/h"), "/");
        assert_eq!(effective("a/~b/c", "/h"), "a/~b/c");
        assert_eq!(effective("a/~", "/h"), "a/~");
        assert_eq!(effective("a/~lock", "/h"), "a/~lock");
        assert_eq!(effective("//server/x", "/h"), "//server/x");
        assert_eq!(effective("\\\\server\\x", "/h"), "\\\\server\\x");
        assert_eq!(effective("x\\\\y", "/h"), "\\y");
        assert_eq!(effective("a//b//c", "/h"), "/c");
    }

    #[test]
    fn full_names() {
        let (here, home) = ("/h/zilch/bindings", "/h");
        let full = |p| full_name(p, here, home);
        assert_eq!(full("notes.txt"), "/h/zilch/bindings/notes.txt");
        assert_eq!(full("~/zilch/bindings/notes.txt"), full("notes.txt"));
        assert_eq!(full("/h/zilch/bindings/./notes.txt"), full("notes.txt"));
        assert_eq!(full("../maps/../bindings/notes.txt"), full("notes.txt"));
        assert_eq!(full("~x/y"), "/h/zilch/bindings/~x/y");
        assert_eq!(full("/../etc"), "/etc");
        assert_eq!(full_name("../x", "", ""), "../x");
        assert_eq!(full_name("~/x", "", ""), "~/x");
        let (here, home) = ("C:\\Users\\b\\Zilch", "C:\\Users\\b");
        assert_eq!(
            full_name("~\\zilch\\Notes.txt", here, home),
            full_name("notes.txt", here, home)
        );
    }

    #[test]
    fn folders_shown_in_full() {
        let (here, home) = ("/h/zilch/bindings", "/h");
        let shown = |p| shown_folder(p, here, home);
        assert_eq!(shown(""), "~/zilch/bindings/");
        assert_eq!(shown("./"), "~/zilch/bindings/");
        assert_eq!(shown("../maps/"), "~/zilch/maps/");
        assert_eq!(shown("../../"), "~/");
        assert_eq!(shown("~/"), "~/");
        assert_eq!(shown("../../../"), "/");
        assert_eq!(shown("/etc/"), "/etc/");
        assert_eq!(shown("/home2/"), "/home2/");
        // The home folder not known, or the current one.
        assert_eq!(shown_folder("../", here, ""), "/h/zilch/");
        assert_eq!(shown_folder("src/", "", ""), "src/");
        assert_eq!(shown_folder("", "", ""), "");
        // Root's home may be the top.
        assert_eq!(shown_folder("", "/etc", "/"), "/etc/");
        let (here, home) = ("C:\\Users\\b\\Zilch", "c:\\users\\b");
        assert_eq!(shown_folder("src\\", here, home), "~/Zilch/src/");
        assert_eq!(shown_folder("..\\..\\..\\", here, home), "C:/");
        assert_eq!(shown_folder("", "\\\\server\\x", home), "//server/x/");
    }

    #[test]
    fn tidy_paths() {
        let here = "/h/zilch/bindings";
        assert_eq!(tidy("../../zilch/", here, "/h"), "../");
        assert_eq!(tidy("../bindings/x.md", here, "/h"), "x.md");
        assert_eq!(tidy("../../zilch/bindings/", here, "/h"), "./");
        assert_eq!(tidy("../maps/", here, "/h"), "../maps/");
        assert_eq!(tidy("/etc/hosts", here, "/h"), "/etc/hosts");
        // From `~`, whichever is shorter.
        assert_eq!(tidy("~/x", here, "/h"), "~/x");
        assert_eq!(tidy("~/", here, "/h"), "~/");
        assert_eq!(tidy("~/zilch/", here, "/h"), "../");
        assert_eq!(tidy("~/zilch/bindings/x.md", here, "/h"), "x.md");
        assert_eq!(tidy("~/other/", here, "/h"), "~/other/");
        assert_eq!(tidy("~b/zilch/", here, "/h"), "~b/zilch/");
        assert_eq!(tidy("~/zilch/", here, ""), "~/zilch/");
        assert_eq!(tidy("../../../../x", here, "/h"), "../../../../x");
        assert_eq!(tidy("../../zilch/", "", ""), "../../zilch/");
        let windows = "C:\\Users\\b\\Zilch\\bindings";
        assert_eq!(tidy("..\\..\\zilch\\", windows, "C:\\Users\\b"), "../");
        assert_eq!(tidy("../bindings/x.md", windows, "C:\\Users\\b"), "x.md");
        assert_eq!(tidy("~\\zilch\\", windows, "C:\\Users\\b"), "../");
        assert_eq!(tidy("~/x", windows, "D:\\b"), "~/x");
        assert_eq!(tidy("D:\\x", windows, "C:\\Users\\b"), "D:\\x");
    }
}
