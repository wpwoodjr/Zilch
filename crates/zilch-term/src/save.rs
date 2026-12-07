//! Safe saving (architecture-plan.md section 3.9).
//!
//! Normally: write a temporary file in the same folder, flush it to disk, give
//! it the original's permissions, then rename it over the original, so a crash
//! never leaves a half-written file. Symlinks are followed, so the link
//! survives. When renaming would break something (other hard links, a file
//! owned by someone else, a folder we can't write to), the file is written in
//! place instead.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub fn write_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
    // Follow symlinks to the real file.
    let target = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let existing = fs::metadata(&target).ok();
    if let Some(meta) = &existing
        && has_other_links(meta)
    {
        return write_in_place(&target, bytes);
    }
    let (tmp_path, mut tmp) = match create_temp(&target) {
        Ok(t) => t,
        // Can't create files in the folder: write the file itself.
        Err(_) if existing.is_some() => return write_in_place(&target, bytes),
        Err(e) => return Err(e),
    };
    // Ok(false): the new file would belong to someone else, so renaming it
    // over the original would change the file's owner.
    let result = (|| -> io::Result<bool> {
        if let Some(meta) = &existing
            && !same_owner(meta, &tmp.metadata()?)
        {
            return Ok(false);
        }
        tmp.write_all(bytes)?;
        tmp.sync_all()?;
        if let Some(meta) = &existing {
            fs::set_permissions(&tmp_path, meta.permissions())?;
        }
        Ok(true)
    })();
    drop(tmp);
    match result {
        Ok(true) => {}
        Ok(false) => {
            let _ = fs::remove_file(&tmp_path);
            return write_in_place(&target, bytes);
        }
        Err(e) => {
            let _ = fs::remove_file(&tmp_path);
            return Err(e);
        }
    }
    if let Err(e) = fs::rename(&tmp_path, &target) {
        let _ = fs::remove_file(&tmp_path);
        return Err(e);
    }
    sync_folder(&target);
    Ok(())
}

fn write_in_place(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut f = OpenOptions::new().write(true).truncate(true).open(path)?;
    f.write_all(bytes)?;
    f.sync_all()
}

/// Creates `.~NAME.saving-PID-N` next to the file.
fn create_temp(target: &Path) -> io::Result<(PathBuf, File)> {
    let dir = target
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let name = target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    for n in 0..100 {
        let tmp = dir.join(format!(".~{name}.saving-{}-{n}", std::process::id()));
        match OpenOptions::new().write(true).create_new(true).open(&tmp) {
            Ok(f) => return Ok((tmp, f)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::other("couldn't create a temporary file"))
}

#[cfg(unix)]
fn has_other_links(meta: &fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    meta.nlink() > 1
}

#[cfg(not(unix))]
fn has_other_links(_meta: &fs::Metadata) -> bool {
    false
}

#[cfg(unix)]
fn same_owner(a: &fs::Metadata, b: &fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    a.uid() == b.uid() && a.gid() == b.gid()
}

#[cfg(not(unix))]
fn same_owner(_a: &fs::Metadata, _b: &fs::Metadata) -> bool {
    true
}

#[cfg(unix)]
fn sync_folder(target: &Path) {
    if let Some(dir) = target.parent()
        && let Ok(d) = File::open(if dir.as_os_str().is_empty() {
            Path::new(".")
        } else {
            dir
        })
    {
        let _ = d.sync_all();
    }
}

#[cfg(not(unix))]
fn sync_folder(_target: &Path) {}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("zilch-save-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn writes_new_and_existing_files_leaving_no_temporaries() {
        let dir = scratch("basic");
        let f = dir.join("a.txt");
        write_file(&f, b"one").unwrap();
        write_file(&f, b"two").unwrap();
        assert_eq!(fs::read(&f).unwrap(), b"two");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn keeps_permissions_symlinks_and_hard_links() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let dir = scratch("links");
        let real = dir.join("real.txt");
        fs::write(&real, b"old").unwrap();
        fs::set_permissions(&real, fs::Permissions::from_mode(0o640)).unwrap();

        let link = dir.join("link.txt");
        symlink(&real, &link).unwrap();
        write_file(&link, b"via link").unwrap();
        assert!(
            fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(fs::read(&real).unwrap(), b"via link");
        assert_eq!(
            fs::metadata(&real).unwrap().permissions().mode() & 0o777,
            0o640
        );

        let hard = dir.join("hard.txt");
        fs::hard_link(&real, &hard).unwrap();
        write_file(&real, b"both").unwrap();
        assert_eq!(fs::read(&hard).unwrap(), b"both");
        fs::remove_dir_all(dir).unwrap();
    }
}
