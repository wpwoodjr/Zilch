//! The prompt line (the original's `PROMPT.BND`): a one-line editor on the
//! message line, with recall of earlier answers.

use crate::bindings::Mode;
use crate::buffer::BufferId;
use crate::editor::Then;
use crate::requests::FolderEntry;
use crate::word;

/// Answers remembered for recall (`WOOD/NEW.DOC`, 17-Nov-1986).
pub const RECALL_LINES: usize = 5;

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
    },
    /// `c`: the string to replace, then what to replace it with.
    ReplaceOld {
        count: usize,
    },
    ReplaceNew {
        count: usize,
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
}

/// The folder a question for a file is listing: as typed, and what's in
/// it, or None while it's being read.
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

/// What's in the folder `path` that begins with `start`, ignoring case, and
/// as the list shows them: `./`, the folder itself, and `../` first (but
/// not at the top, `/` or `C:\`), then folders, ending in `/`, then files, each kind in order. Names
/// beginning with `.` only if `start` does.
pub fn matching(path: &str, entries: &[FolderEntry], start: &str) -> Vec<String> {
    let lower = start.to_lowercase();
    let mut found: Vec<&FolderEntry> = entries
        .iter()
        .filter(|e| lower.starts_with('.') || !e.name.starts_with('.'))
        .filter(|e| e.name.to_lowercase().starts_with(&lower))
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
/// the current folder, `here`, and `home`, it's then as short as it can be
/// (`tidy`).
pub fn join(path: &str, name: &str, here: &str, home: &str) -> String {
    tidy(&joined(path, name), here, home)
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
pub fn restart_at(answer: &str) -> usize {
    let chars: Vec<(usize, char)> = answer.char_indices().collect();
    let sep = |c: char| matches!(c, '/' | '\\');
    let mut at = 0;
    for w in 2..chars.len() {
        let (i, c) = chars[w];
        if !sep(chars[w - 1].1) {
            continue;
        }
        let home = c == '~' && chars.get(w + 1).is_some_and(|&(_, n)| sep(n));
        if sep(c) || home {
            at = i;
        }
    }
    at
}

/// A file's name from where it last starts over (`restart_at`).
pub fn effective(answer: &str) -> &str {
    &answer[restart_at(answer)..]
}

/// A relative path made as short as it can be from the current folder,
/// `here` (absolute; or empty, unknown, as on the web): from
/// `/h/zilch/bindings`, `../../zilch/` is `../`, and `../bindings/x` is
/// `x`. A name from `~` becomes relative if that's no longer: with `/h`
/// as `home`, `~/zilch/` is `../`, but `~/other/` stays. Absolute paths and
/// paths that go above the top stay as they are. Either separator will do,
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
    if here.is_empty() || path.is_empty() || absolute {
        return path.to_string();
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
fn windows_like(folder: &str) -> bool {
    folder.get(1..2) == Some(":") || folder.starts_with('\\')
}

/// A file's name in full, to tell whether two names are the same file:
/// `~` is the home folder, `home`, a relative name is from the current
/// folder, `here`, `.` and `..` are gone and separators are `/`; on Windows
/// case is ignored. Either folder may be empty, unknown (as on the web).
/// By name only, without asking the file system, so links aren't followed.
pub fn full_name(path: &str, here: &str, home: &str) -> String {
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
    let out = format!("{}{}", if rooted { "/" } else { "" }, parts.join("/"));
    match windows_like(here) || windows_like(home) {
        true => out.to_lowercase(),
        false => out,
    }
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
    /// The folder a question for a file started with, if it did.
    pub start: Option<String>,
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
    pub fn new(label: &str, purpose: Purpose, return_mode: Mode, recall: &Recall) -> Self {
        Prompt {
            label: label.into(),
            text: Vec::new(),
            cursor: 0,
            purpose,
            return_mode,
            recall_index: recall.entries.len(),
            from_user: false,
            choices: Vec::new(),
            current: 0,
            folder: None,
            recorded: None,
            start: None,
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
    fn recall_keeps_five() {
        let mut r = Recall::default();
        for s in ["1", "2", "3", "4", "5", "6"] {
            r.add(s);
        }
        assert_eq!(r.entries, ["2", "3", "4", "5", "6"]);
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
    fn names_start_over() {
        assert_eq!(effective("../maps//etc/hosts"), "/etc/hosts");
        assert_eq!(effective("../maps/~/x"), "~/x");
        assert_eq!(effective(".//"), "/");
        assert_eq!(effective("a/~b/c"), "a/~b/c");
        assert_eq!(effective("a/~"), "a/~");
        assert_eq!(effective("a/~lock"), "a/~lock");
        assert_eq!(effective("//server/x"), "//server/x");
        assert_eq!(effective("\\\\server\\x"), "\\\\server\\x");
        assert_eq!(effective("x\\\\y"), "\\y");
        assert_eq!(effective("a//b//c"), "/c");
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
