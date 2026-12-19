//! The files named on the command line.

use zilch_core::FolderEntry;
use zilch_core::paths::split_path;
use zilch_core::prompt::{is_pattern, wild_files};

/// What names are looked up in: the file system, or a test's.
pub trait Disk {
    /// Whether there's a file or folder of this name.
    fn exists(&self, name: &str) -> bool;
    fn is_folder(&self, name: &str) -> bool;
    /// What's in a folder, "" being the current one; nothing if it can't be
    /// read.
    fn list(&self, folder: &str) -> Vec<FolderEntry>;
    /// The current folder's name.
    fn here(&self) -> String;
}

/// The command line's files, a group for each page.
#[derive(Debug, Default, PartialEq)]
pub struct Files {
    pub groups: Vec<Vec<String>>,
    /// How many folders were left out (`zilch *`).
    pub folders: usize,
    /// Names with wildcards that no file matched.
    pub unmatched: Vec<String>,
}

/// Command-line words to files. Each word is a page, the reverse of the
/// original (`EDIT.RAT:146-165`), as a shell expands `*` into words; commas
/// separate files that share one, spaces around them not counting, so a
/// word that ends or starts with one goes on the page of the word before. A
/// word that's the name of a file is that file, whatever is in it.
///
/// Wildcards no shell has expanded (on Windows none does, nor do others in
/// `keys*,x.x`) are expanded here: the first match goes where the name is,
/// and each of the others has a page of its own.
pub fn file_groups(words: &[String], disk: &impl Disk) -> Files {
    let mut pages: Vec<Vec<&str>> = Vec::new();
    // Whether the last word ended with a comma.
    let mut more = false;
    for w in words {
        let one = disk.exists(w) || !w.contains(',');
        let (names, starts, ends) = match one {
            true => (vec![w.as_str()], false, false),
            false => (
                w.split(',')
                    .map(str::trim)
                    .filter(|f| !f.is_empty())
                    .collect(),
                w.trim_start().starts_with(','),
                w.trim_end().ends_with(','),
            ),
        };
        match pages.last_mut() {
            Some(page) if more || starts => page.extend(names),
            _ => pages.push(names),
        }
        more = ends;
    }
    let mut files = Files::default();
    for page in pages {
        let mut group = Vec::new();
        let mut others = Vec::new();
        for name in page {
            if disk.is_folder(name) {
                files.folders += 1;
                continue;
            }
            let Some(found) = expand(name, disk) else {
                group.push(name.to_string());
                continue;
            };
            let mut found = found.into_iter();
            match found.next() {
                Some(first) => group.push(first),
                None => files.unmatched.push(name.to_string()),
            }
            others.extend(found.map(|f| vec![f]));
        }
        files.groups.push(group);
        files.groups.extend(others);
    }
    files.groups.retain(|g| !g.is_empty());
    files
}

/// The files a name with wildcards stands for; None if it's just a name. One
/// with only `[...]` that nothing matches may be a new file's: `[id].tsx`.
fn expand(name: &str, disk: &impl Disk) -> Option<Vec<String>> {
    if !is_pattern(name) || disk.exists(name) {
        return None;
    }
    let (folder, pattern) = split_path(name);
    let found: Vec<String> = wild_files(&disk.list(folder), pattern, &disk.here())
        .into_iter()
        .map(|f| format!("{folder}{f}"))
        .collect();
    (!found.is_empty() || name.contains(['*', '?'])).then_some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Files by name; those ending in `/` are folders.
    struct Fake(&'static [&'static str], &'static str);

    impl Disk for Fake {
        fn exists(&self, name: &str) -> bool {
            self.0.contains(&name) || self.is_folder(name)
        }
        fn is_folder(&self, name: &str) -> bool {
            self.0.contains(&format!("{name}/").as_str())
        }
        fn list(&self, folder: &str) -> Vec<FolderEntry> {
            let inside = self.0.iter().filter_map(|f| f.strip_prefix(folder));
            inside
                .filter(|f| !f.is_empty())
                .filter(|f| !f.trim_end_matches('/').contains('/'))
                .map(|f| FolderEntry {
                    name: f.trim_end_matches('/').into(),
                    folder: f.ends_with('/'),
                })
                .collect()
        }
        fn here(&self) -> String {
            self.1.into()
        }
    }

    const DISK: Fake = Fake(
        &[
            "keysB", "keysA", "keysC", "keysdir/", "x.x", "a,b", "odd*", "src/", "src/m.rs",
            "src/n.rs", "[id]/",
        ],
        "/h",
    );

    /// The pages as `a b | c`, for words separated by `|`.
    fn pages(words: &str, disk: &Fake) -> String {
        let words: Vec<String> = words.split('|').map(String::from).collect();
        let files = file_groups(&words, disk);
        let pages: Vec<String> = files.groups.iter().map(|g| g.join(" ")).collect();
        pages.join(" | ")
    }

    #[test]
    fn commas_share_a_page() {
        for (words, expected) in [
            ("p|q,r|,", "p | q r"),
            // Spaces around them don't count.
            ("p,|q", "p q"),
            ("p|,q", "p q"),
            ("p|,|q|r", "p q | r"),
            ("p , q", "p q"),
            (",p|q", "p | q"),
            // A name of a file is that file.
            ("a,b|q", "a,b | q"),
            ("p,|a,b", "p a,b"),
            ("my file|q", "my file | q"),
        ] {
            assert_eq!(pages(words, &DISK), expected, "{words}");
        }
    }

    #[test]
    fn wildcards_are_expanded() {
        for (words, expected) in [
            ("keys*", "keysA | keysB | keysC"),
            ("keys*,x.x", "keysA x.x | keysB | keysC"),
            ("keys*,|x.x", "keysA x.x | keysB | keysC"),
            ("x.x,keys*|p", "x.x keysA | keysB | keysC | p"),
            (
                "keys?,src/*.rs",
                "keysA src/m.rs | keysB | keysC | src/n.rs",
            ),
            // As the shell leaves `keys* , x.x`.
            ("keysA|keysB|keysC|,|x.x", "keysA | keysB | keysC x.x"),
            ("odd*", "odd*"),
            // A new file's name.
            ("[id].tsx|[id]/new.tsx", "[id].tsx | [id]/new.tsx"),
            ("key[st][AC]", "keysA | keysC"),
            ("KEYS*", ""),
        ] {
            assert_eq!(pages(words, &DISK), expected, "{words}");
        }
        let windows = Fake(DISK.0, "C:\\h");
        assert_eq!(pages("KEYS*", &windows), "keysA | keysB | keysC");
        let words = ["no*,x.x", "no/*", "s*/m.rs"].map(String::from);
        let files = file_groups(&words, &DISK);
        assert_eq!(files.groups, [["x.x"]]);
        assert_eq!(files.unmatched, ["no*", "no/*", "s*/m.rs"]);
    }

    #[test]
    fn folders_are_skipped() {
        let words = ["src", "p,keysdir,q", "src,[id]"].map(String::from);
        let files = file_groups(&words, &DISK);
        assert_eq!(files.groups, [["p", "q"]]);
        assert_eq!(files.folders, 4);
    }
}
