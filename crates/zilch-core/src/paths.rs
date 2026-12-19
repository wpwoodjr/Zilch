//! Files' names: where they're from, and the ways Zilch writes them. By name
//! only, without asking the file system, so links aren't followed.

/// The folders that names are from, absolute. Either may be empty, unknown,
/// as on the web.
#[derive(Clone, Debug, Default)]
pub struct Folders {
    /// The current one, which Zilch started in.
    pub here: String,
    /// The home folder, `~`.
    pub home: String,
}

impl Folders {
    /// A name in full, to say where it is: from `~` if it's in the home folder,
    /// else from the top. A folder's ends in `/`. If the current folder isn't
    /// known, as short as it can be. Nothing is the current folder, if it's
    /// known.
    pub fn in_full(&self, path: &str) -> String {
        let (here, home) = (self.here.as_str(), self.home.as_str());
        if path.is_empty() {
            return match here.is_empty() {
                true => String::new(),
                false => self.in_full("./"),
            };
        }
        let from_home = path.starts_with("~/") || path.starts_with("~\\");
        let full = absolute(path, here, home);
        let whole = full.starts_with('/') || full.get(1..2) == Some(":");
        if !whole || (from_home && home.is_empty()) {
            return self.tidy(path);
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

    /// A folder in full, to start a name with: `./` for the current one if it
    /// isn't known.
    pub fn folder_in_full(&self, path: &str) -> String {
        match self.in_full(path) {
            f if f.is_empty() => "./".to_string(),
            f => f,
        }
    }

    /// A relative path made as short as it can be from the current folder: from
    /// `/h/zilch/bindings`, `../../zilch/` is `../`, and `../bindings/x` is
    /// `x`. A name from `~` becomes relative if that's no longer: with `/h`
    /// as the home folder, `~/zilch/` is `../`, but `~/other/` stays.
    /// Absolute paths stay too, unless the current folder isn't in the home
    /// folder, as the question then starts with one: that's relative if it's
    /// no longer. Paths that go above the top stay as they are. Either
    /// separator will do, as on Windows.
    pub fn tidy(&self, path: &str) -> String {
        let (here, home) = (self.here.as_str(), self.home.as_str());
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
            return match self.in_full(here).starts_with('~') {
                true => None,
                false => relative(path, here),
            }
            .filter(|r| r.chars().count() <= path.chars().count())
            .unwrap_or_else(|| path.to_string());
        }
        relative(&format!("{here}/{path}"), here).unwrap_or_else(|| path.to_string())
    }

    /// A file's name in full, to tell whether two names are the same file:
    /// `~` is the home folder, a relative name is from the current one, `.` and
    /// `..` are gone and separators are `/`; on Windows case is ignored.
    /// By name only, without asking the file system, so links aren't followed.
    pub fn full_name(&self, path: &str) -> String {
        let out = absolute(path, &self.here, &self.home);
        match windows_like(&self.here) || windows_like(&self.home) {
            true => out.to_lowercase(),
            false => out,
        }
    }

    /// A name from the list of the folder `path`, after it: `../` after a
    /// folder named goes back out of it, as `cd` does (`src/` and `../` give
    /// `./`, `./` and `../` give `../`), and after `..` or nothing, up another.
    /// `./` is the folder listed itself, so the prompt says which, and a name
    /// after `./` goes without it, as the answer does (`without_dot`). It's
    /// in full (`in_full`), so it says where it is; the answer is as short as
    /// it can be (`tidy`).
    pub fn join(&self, path: &str, name: &str) -> String {
        self.in_full(&joined(path, name))
    }

    /// Where a file's name starts over, as in Emacs (`substitute-in-file-name`):
    /// a separator right after another (`../maps//etc` is `/etc`), or `~` and
    /// a separator right after one (`../maps/~/x` is `~/x`; `../maps/~lock` is
    /// a file there). Not at the very start, where `//server` and `\\server` are
    /// Windows' shared folders. On Windows, also at a drive after a separator
    /// (`C:/me/D:/x` is `D:/x`).
    pub fn restart_at(&self, answer: &str) -> usize {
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
            let drive = windows_like(&self.here)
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
    pub fn effective<'a>(&self, answer: &'a str) -> &'a str {
        &answer[self.restart_at(answer)..]
    }
}

/// A name typed split into its folder, up to and with the last separator,
/// and the rest.
pub fn split_path(answer: &str) -> (&str, &str) {
    let at = answer.rfind(['/', '\\']).map_or(0, |i| i + 1);
    answer.split_at(at)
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

/// Whether a folder's name is Windows' (`C:\\...`, `\\\\server\\...`),
/// where names ignore case.
pub(crate) fn windows_like(folder: &str) -> bool {
    folder.get(1..2) == Some(":") || folder.starts_with('\\')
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

#[cfg(test)]
mod tests {
    use super::*;

    fn at(here: &str, home: &str) -> Folders {
        Folders {
            here: here.into(),
            home: home.into(),
        }
    }

    #[test]
    fn names_start_over() {
        assert_eq!(at("/h", "").effective("../maps//etc/hosts"), "/etc/hosts");
        assert_eq!(at("/h", "").effective("../maps/~/x"), "~/x");
        assert_eq!(at("/h", "").effective(".//"), "/");
        assert_eq!(at("/h", "").effective("a/~b/c"), "a/~b/c");
        assert_eq!(at("/h", "").effective("a/~"), "a/~");
        assert_eq!(at("/h", "").effective("a/~lock"), "a/~lock");
        assert_eq!(at("/h", "").effective("//server/x"), "//server/x");
        assert_eq!(at("/h", "").effective("\\\\server\\x"), "\\\\server\\x");
        assert_eq!(at("/h", "").effective("x\\\\y"), "\\y");
        assert_eq!(at("/h", "").effective("a//b//c"), "/c");
    }

    #[test]
    fn full_names() {
        let (here, home) = ("/h/zilch/bindings", "/h");
        let full = |p| at(here, home).full_name(p);
        assert_eq!(full("notes.txt"), "/h/zilch/bindings/notes.txt");
        assert_eq!(full("~/zilch/bindings/notes.txt"), full("notes.txt"));
        assert_eq!(full("/h/zilch/bindings/./notes.txt"), full("notes.txt"));
        assert_eq!(full("../maps/../bindings/notes.txt"), full("notes.txt"));
        assert_eq!(full("~x/y"), "/h/zilch/bindings/~x/y");
        assert_eq!(full("/../etc"), "/etc");
        assert_eq!(at("", "").full_name("../x"), "../x");
        assert_eq!(at("", "").full_name("~/x"), "~/x");
        let (here, home) = ("C:\\Users\\b\\Zilch", "C:\\Users\\b");
        assert_eq!(
            at(here, home).full_name("~\\zilch\\Notes.txt"),
            at(here, home).full_name("notes.txt")
        );
    }

    #[test]
    fn folders_shown_in_full() {
        let (here, home) = ("/h/zilch/bindings", "/h");
        let shown = |p| at(here, home).in_full(p);
        assert_eq!(shown(""), "~/zilch/bindings/");
        assert_eq!(shown("./"), "~/zilch/bindings/");
        assert_eq!(shown("../maps/"), "~/zilch/maps/");
        assert_eq!(shown("../../"), "~/");
        assert_eq!(shown("~/"), "~/");
        assert_eq!(shown("../../../"), "/");
        assert_eq!(shown("/etc/"), "/etc/");
        assert_eq!(shown("/home2/"), "/home2/");
        // The home folder not known, or the current one.
        assert_eq!(at(here, "").in_full("../"), "/h/zilch/");
        assert_eq!(at("", "").in_full("src/"), "src/");
        assert_eq!(at("", "").in_full(""), "");
        // Root's home may be the top.
        assert_eq!(at("/etc", "/").in_full(""), "/etc/");
        let (here, home) = ("C:\\Users\\b\\Zilch", "c:\\users\\b");
        assert_eq!(at(here, home).in_full("src\\"), "~/Zilch/src/");
        assert_eq!(at(here, home).in_full("..\\..\\..\\"), "C:/");
        assert_eq!(at("\\\\server\\x", home).in_full(""), "//server/x/");
    }

    #[test]
    fn tidy_paths() {
        let here = "/h/zilch/bindings";
        assert_eq!(at(here, "/h").tidy("../../zilch/"), "../");
        assert_eq!(at(here, "/h").tidy("../bindings/x.md"), "x.md");
        assert_eq!(at(here, "/h").tidy("../../zilch/bindings/"), "./");
        assert_eq!(at(here, "/h").tidy("../maps/"), "../maps/");
        assert_eq!(at(here, "/h").tidy("/etc/hosts"), "/etc/hosts");
        // From `~`, whichever is shorter.
        assert_eq!(at(here, "/h").tidy("~/x"), "~/x");
        assert_eq!(at(here, "/h").tidy("~/"), "~/");
        assert_eq!(at(here, "/h").tidy("~/zilch/"), "../");
        assert_eq!(at(here, "/h").tidy("~/zilch/bindings/x.md"), "x.md");
        assert_eq!(at(here, "/h").tidy("~/other/"), "~/other/");
        assert_eq!(at(here, "/h").tidy("~b/zilch/"), "~b/zilch/");
        assert_eq!(at(here, "").tidy("~/zilch/"), "~/zilch/");
        assert_eq!(at(here, "/h").tidy("../../../../x"), "../../../../x");
        assert_eq!(at("", "").tidy("../../zilch/"), "../../zilch/");
        let windows = "C:\\Users\\b\\Zilch\\bindings";
        assert_eq!(at(windows, "C:\\Users\\b").tidy("..\\..\\zilch\\"), "../");
        assert_eq!(at(windows, "C:\\Users\\b").tidy("../bindings/x.md"), "x.md");
        assert_eq!(at(windows, "C:\\Users\\b").tidy("~\\zilch\\"), "../");
        assert_eq!(at(windows, "D:\\b").tidy("~/x"), "~/x");
        assert_eq!(at(windows, "C:\\Users\\b").tidy("D:\\x"), "D:\\x");
    }
}
