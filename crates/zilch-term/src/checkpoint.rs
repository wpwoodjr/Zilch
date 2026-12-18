//! Checkpoint files (architecture-plan.md sections 1 and 3.9): `.~NAME`
//! beside the file, with the file's permissions. Where the folder can't be
//! written, a private folder is used instead.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// `notes.txt` -> `.~notes.txt` in the same folder.
fn beside(path: &Path) -> Option<PathBuf> {
    let name = path.file_name()?.to_string_lossy();
    Some(path.with_file_name(format!(".~{name}")))
}

/// In the user's own state folder, named after the file's full path.
fn private(path: &Path) -> Option<PathBuf> {
    let base = if cfg!(windows) {
        PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
    } else if let Some(state) = std::env::var_os("XDG_STATE_HOME") {
        PathBuf::from(state)
    } else {
        PathBuf::from(std::env::var_os("HOME")?).join(".local/state")
    };
    let full = std::path::absolute(path).ok()?;
    let name: String = full
        .to_string_lossy()
        .chars()
        .map(|c| {
            if matches!(c, '/' | '\\' | ':') {
                '%'
            } else {
                c
            }
        })
        .collect();
    Some(base.join("zilch/checkpoints").join(name))
}

pub fn write(path: &str, bytes: &[u8]) -> io::Result<()> {
    let path = &crate::home(path);
    if let Some(ck) = beside(path)
        && fs::write(&ck, bytes).is_ok()
    {
        if let Ok(meta) = fs::metadata(path) {
            let _ = fs::set_permissions(&ck, meta.permissions());
        }
        return Ok(());
    }
    let ck = private(path).ok_or_else(|| io::Error::other("no folder for checkpoints"))?;
    if let Some(dir) = ck.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(&ck, bytes)
}

pub fn read(path: &str) -> io::Result<Vec<u8>> {
    let path = &crate::home(path);
    let mut last = io::Error::from(io::ErrorKind::NotFound);
    for ck in [beside(path), private(path)].into_iter().flatten() {
        match fs::read(&ck) {
            Ok(b) => return Ok(b),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => last = e,
        }
    }
    Err(last)
}

pub fn exists(path: &str) -> bool {
    let path = &crate::home(path);
    [beside(path), private(path)]
        .into_iter()
        .flatten()
        .any(|ck| ck.exists())
}

pub fn delete(path: &str) {
    let path = &crate::home(path);
    for ck in [beside(path), private(path)].into_iter().flatten() {
        let _ = fs::remove_file(ck);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_read_delete() {
        let dir = std::env::temp_dir().join(format!("zilch-ck-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("notes.txt");
        fs::write(&file, b"old").unwrap();
        let p = file.to_str().unwrap();
        write(p, b"new").unwrap();
        assert_eq!(fs::read(dir.join(".~notes.txt")).unwrap(), b"new");
        assert!(exists(p));
        assert_eq!(read(p).unwrap(), b"new");
        delete(p);
        assert!(!exists(p));
        fs::remove_dir_all(&dir).unwrap();
    }
}
