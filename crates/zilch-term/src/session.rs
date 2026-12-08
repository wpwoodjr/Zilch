//! Session files (architecture-plan.md section 3.12): one per folder,
//! `.USERNAME.zil` in the folder Zilch starts in, as the original's login
//! command set up `/SAVE` and `/RESTORE` (`LOGIN.INP`). Files inside the
//! session's folder are saved relative to it, so the folder can move.

use std::io;
use std::path::{Component, Path, PathBuf};
use zilch_core::Session;
use zilch_core::session::Shows;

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
    Ok(Some(session))
}

pub fn save(path: &Path, mut session: Session) -> io::Result<()> {
    let (dir, cwd) = folders(path);
    map_files(&mut session, |p| to_saved(p, &dir, &cwd));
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
    let shows = session
        .pages
        .iter_mut()
        .flat_map(|p| p.windows.iter_mut().map(|w| &mut w.shows))
        .chain(session.buffers.iter_mut().map(|b| &mut b.shows));
    for s in shows {
        if let Shows::File(p) | Shows::Preview(p) = s {
            *p = f(p);
        }
    }
}

/// A file's path as saved: relative to the session's folder (with `/`) if
/// it's inside it, else absolute.
fn to_saved(p: &str, dir: &Path, cwd: &Path) -> String {
    let abs = normalize(&cwd.join(p));
    match abs.strip_prefix(dir) {
        Ok(rel) => rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/"),
        Err(_) => abs.to_string_lossy().into_owned(),
    }
}

/// A saved path as opened: relative to the current folder if it's inside
/// it, else absolute.
fn from_saved(p: &str, dir: &Path, cwd: &Path) -> String {
    let abs = normalize(&dir.join(p));
    match abs.strip_prefix(cwd) {
        Ok(rel) if !rel.as_os_str().is_empty() => rel.to_string_lossy().into_owned(),
        _ => abs.to_string_lossy().into_owned(),
    }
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
        // Saved paths inside the folder always use `/`; others are native.
        same(to_saved("../other/c.txt", dir, cwd), "/p/other/c.txt");
        same(to_saved("/etc/hosts", dir, cwd), "/etc/hosts");
        same(from_saved("src/a.rs", dir, cwd), "src/a.rs");
        same(from_saved("/etc/hosts", dir, cwd), "/etc/hosts");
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
        same(from_saved("a.rs", dir, cwd), "proj/a.rs");
    }
}
