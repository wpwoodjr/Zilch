//! Session files (architecture-plan.md section 3.12): one per folder,
//! `.USERNAME.zil` in the folder Zilch starts in, as the original's login
//! command set up `/SAVE` and `/RESTORE` (`LOGIN.INP`). Files opened by a
//! relative path are saved relative to the session's folder, even outside
//! it (`../notes.txt`), so the folders can move together; files opened by
//! an absolute path stay absolute.

use std::io;
use std::path::{Component, Path, PathBuf};
use zilch_core::Session;
use zilch_core::session::{Shows, Side};

/// `.USERNAME.zil` in the current folder.
pub fn default_path() -> PathBuf {
    let user = std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .ok()
        .filter(|u| !u.is_empty() && !u.contains(['/', '\\']))
        .unwrap_or_else(|| "zilch".into());
    PathBuf::from(format!(".{user}.zil"))
}

/// The session in `path`, or `None` if there's no such file.
pub fn load(path: &Path) -> Result<Option<Session>, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    let mut session: Session = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let (dir, cwd) = folders(path);
    map_files(&mut session, |p| from_saved(p, &dir, &cwd));
    session.folder = map_folder(&session.folder, |p| from_saved(p, &dir, &cwd));
    Ok(Some(session))
}

pub fn save(path: &Path, mut session: Session) -> io::Result<()> {
    let (dir, cwd) = folders(path);
    map_files(&mut session, |p| to_saved(p, &dir, &cwd));
    session.folder = map_folder(&session.folder, |p| to_saved(p, &dir, &cwd));
    let mut json =
        compact_arrays(&serde_json::to_string_pretty(&session).map_err(io::Error::other)?);
    json.push('\n');
    crate::save::write_file(path, json.as_bytes())
}

/// Puts arrays of numbers and nulls on one line: `"cursor": [12, 4]`.
/// Text inside strings is left alone.
fn compact_arrays(json: &str) -> String {
    let chars: Vec<char> = json.chars().collect();
    let scalar = |c: char| {
        c.is_ascii_alphanumeric() || matches!(c, '-' | '+' | '.' | ',') || c.is_whitespace()
    };
    let mut out = String::with_capacity(json.len());
    let (mut i, mut in_string, mut escaped) = (0, false, false);
    while i < chars.len() {
        let c = chars[i];
        i += 1;
        if in_string {
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => in_string = false,
                _ => {}
            }
            out.push(c);
            continue;
        }
        if c == '"' {
            in_string = true;
        } else if c == '['
            && let Some(len) = chars[i..].iter().position(|&c| !scalar(c))
            && chars[i + len] == ']'
        {
            let inner: String = chars[i..i + len].iter().collect();
            let items: Vec<&str> = inner
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect();
            out.push('[');
            out.push_str(&items.join(", "));
            out.push(']');
            i += len + 1;
            continue;
        }
        out.push(c);
    }
    out
}

/// The session file's folder and the current folder, both absolute.
fn folders(path: &Path) -> (PathBuf, PathBuf) {
    let cwd = std::env::current_dir().unwrap_or_default();
    let file = normalize(&cwd.join(path));
    let dir = file
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| cwd.clone());
    (dir, cwd)
}

fn map_files(session: &mut Session, f: impl Fn(&str) -> String) {
    // Windows, their panes, and buffers.
    let shows = (session.pages.iter_mut())
        .flat_map(|p| p.windows.iter_mut())
        .flat_map(|w| std::iter::once(&mut w.shows).chain(w.panes.iter_mut().map(|p| &mut p.shows)))
        .chain(session.buffers.iter_mut().map(|b| &mut b.shows));
    for s in shows {
        match s {
            Shows::File(p)
            | Shows::Preview(p)
            | Shows::Diff(p)
            | Shows::Git(p, _)
            | Shows::From(p, ..) => *p = f(p),
            Shows::Compare(p, other) => (*p, *other) = (f(p), f(other)),
            Shows::Buffer(_) => {}
            Shows::Between(a, b) => {
                for side in [a, b] {
                    if let Side::File(p) = side {
                        *p = f(p);
                    }
                }
            }
        }
    }
}

/// The folder the list of files starts in, as a path: the current folder
/// is `""`, and a folder ends in a separator.
fn map_folder(folder: &str, f: impl Fn(&str) -> String) -> String {
    let path = match folder {
        "" => ".",
        _ => folder,
    };
    match f(path).as_str() {
        "" | "." => String::new(),
        p if p.ends_with(['/', std::path::MAIN_SEPARATOR]) => p.to_string(),
        p => format!("{p}/"),
    }
}

/// A file's path as saved: as opened if that was absolute or from `~`,
/// else relative to the session's folder, with `/`. Absolute is from the
/// root: on Windows `\notes` is too, without a drive.
fn to_saved(p: &str, dir: &Path, cwd: &Path) -> String {
    if p.starts_with('~') {
        return p.to_string();
    }
    let abs = normalize(&cwd.join(p));
    match relative(&abs, dir) {
        Some(rel) if !Path::new(p).has_root() => rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/"),
        _ => abs.to_string_lossy().into_owned(),
    }
}

/// A saved path as opened: relative to the current folder unless it was
/// saved absolute.
fn from_saved(p: &str, dir: &Path, cwd: &Path) -> String {
    if p.starts_with('~') {
        return p.to_string();
    }
    let abs = normalize(&dir.join(p));
    match relative(&abs, cwd) {
        Some(rel) if !Path::new(p).has_root() => rel.to_string_lossy().into_owned(),
        _ => abs.to_string_lossy().into_owned(),
    }
}

/// `path` from `base`, both absolute and without `.` or `..`: `..` for
/// each of `base`'s folders it isn't in. None on another drive.
fn relative(path: &Path, base: &Path) -> Option<PathBuf> {
    let (mut p, mut b) = (path.components().peekable(), base.components().peekable());
    let mut shared = false;
    while let (Some(x), Some(y)) = (p.peek(), b.peek()) {
        if x != y {
            break;
        }
        shared = true;
        p.next();
        b.next();
    }
    if !shared {
        return None;
    }
    let mut out: PathBuf = b.map(|_| Component::ParentDir).collect();
    out.extend(p);
    Some(match out.as_os_str().is_empty() {
        true => PathBuf::from("."),
        false => out,
    })
}

/// Removes `.` and `..` without touching the file system.
fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Native paths: `\` and `/` are both separators on Windows.
    fn same(a: String, b: &str) {
        assert_eq!(Path::new(&a), Path::new(b), "{a:?} vs {b:?}");
    }

    #[test]
    fn paths_inside_the_folder_are_relative() {
        let (dir, cwd) = (Path::new("/p/proj"), Path::new("/p/proj"));
        assert_eq!(to_saved("src/a.rs", dir, cwd), "src/a.rs");
        assert_eq!(to_saved("./x/../b.txt", dir, cwd), "b.txt");
        // Relative paths are saved with `/`; absolute ones are native.
        assert_eq!(to_saved("../other/c.txt", dir, cwd), "../other/c.txt");
        same(to_saved("/etc/hosts", dir, cwd), "/etc/hosts");
        same(to_saved("/p/proj/src/a.rs", dir, cwd), "/p/proj/src/a.rs");
        assert_eq!(to_saved("~/notes.txt", dir, cwd), "~/notes.txt");
        assert_eq!(from_saved("~/notes.txt", dir, cwd), "~/notes.txt");
        same(from_saved("src/a.rs", dir, cwd), "src/a.rs");
        same(from_saved("../other/c.txt", dir, cwd), "../other/c.txt");
        same(from_saved("/etc/hosts", dir, cwd), "/etc/hosts");
        // The folder the list of files starts in.
        let saved = |f| map_folder(f, |p| to_saved(p, dir, cwd));
        assert_eq!(saved(""), "");
        assert_eq!(saved("../maps/"), "../maps/");
        assert_eq!(saved("src/"), "src/");
    }

    #[test]
    fn short_arrays_on_one_line() {
        let pretty = "{\n  \"a\": [\n    3,\n    1\n  ],\n  \"m\": [\n    null,\n    [\n      2,\n      5\n    ]\n  ],\n  \"s\": \"x[ 1 ,2]\"\n}";
        assert_eq!(
            compact_arrays(pretty),
            "{\n  \"a\": [3, 1],\n  \"m\": [\n    null,\n    [2, 5]\n  ],\n  \"s\": \"x[ 1 ,2]\"\n}"
        );
        let v: serde_json::Value = serde_json::from_str(&compact_arrays(pretty)).unwrap();
        assert_eq!(v["m"][1][1], 5);
    }

    #[test]
    fn a_session_elsewhere() {
        // --session /p/proj/s.zil, started in /p.
        let (dir, cwd) = (Path::new("/p/proj"), Path::new("/p"));
        assert_eq!(to_saved("proj/a.rs", dir, cwd), "a.rs");
        assert_eq!(to_saved("b.rs", dir, cwd), "../b.rs");
        same(from_saved("a.rs", dir, cwd), "proj/a.rs");
        same(from_saved("../b.rs", dir, cwd), "b.rs");
        let opened = |f| map_folder(f, |p| from_saved(p, dir, cwd));
        assert_eq!(opened(""), "proj/");
        assert_eq!(opened(".."), "");
    }
}
