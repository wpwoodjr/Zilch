//! New: the characters `\?` offers, in insert mode and at a prompt (the
//! user's, 2027-01-01), from `bindings/characters.md`, built in, and the
//! user's `characters.md` in the config folder, which the front end reads:
//! a table's rows, each a character and its name.

use crate::editor::Editor;

const FILE: &str = include_str!("../../../bindings/characters.md");

/// A character and what it's called.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Character {
    pub c: char,
    pub name: String,
}

impl Character {
    /// As the menu shows it: the character, its name and its code, which
    /// `\0` and the digits type.
    pub fn shown(&self) -> String {
        format!("{}  {}  \\0{:o}", self.c, self.name, u32::from(self.c))
    }
}

/// The built-in characters, in the file's order.
pub fn built_in() -> Vec<Character> {
    parse(FILE)
}

/// `more` with `list`: one already there has its new name, in its place,
/// and the others go at the end.
pub fn merge(list: &mut Vec<Character>, more: Vec<Character>) {
    for c in more {
        match list.iter_mut().find(|o| o.c == c.c) {
            Some(o) => o.name = c.name,
            None => list.push(c),
        }
    }
}

impl Editor {
    /// New: the user's characters, `file` with `source` (`characters.md`
    /// in the config folder), for `\?`'s menu, with the built-in ones: a
    /// character already there is renamed, and others are added (the
    /// user's, 2027-01-01). A file with none is warned of, as a mapping
    /// file's mistakes are.
    pub fn load_characters(&mut self, file: &str, source: &str) {
        let more = parse(source);
        if more.is_empty() {
            (self.mapping_warnings).push(format!(
                "{file}: no characters in it (a table's rows, each a character and its name)"
            ));
            return;
        }
        merge(&mut self.characters, more);
    }
}

/// A table's rows whose first cell is one character: not its header, nor
/// the row under it. Only spaces are trimmed, so a no-break space is one.
pub fn parse(text: &str) -> Vec<Character> {
    let mut out = Vec::new();
    for line in text.lines() {
        let Some(row) = line.trim().strip_prefix('|') else {
            continue;
        };
        let cells: Vec<&str> = row.split('|').map(|c| c.trim_matches(' ')).collect();
        let (Some(first), Some(name)) = (cells.first(), cells.get(1)) else {
            continue;
        };
        let mut chars = first.chars();
        if let (Some(c), None) = (chars.next(), chars.next())
            && !name.is_empty()
            && !c.is_ascii()
        {
            out.push(Character {
                c,
                name: name.to_string(),
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn rows_are_a_character_and_its_name() {
        let table = "| Character | Name |\n| --- | --- |\n| é | e acute |\n| \u{a0} | no-break space |\nNot a row\n| ab | two |\n";
        let got = super::parse(table);
        let got: Vec<_> = got.iter().map(|c| (c.c, c.name.as_str())).collect();
        assert_eq!(got, [('é', "e acute"), ('\u{a0}', "no-break space")]);
        assert_eq!(super::parse(table)[0].shown(), "é  e acute  \\0351");
        assert!(super::built_in().len() > 100);
    }

    #[test]
    fn more_rename_or_are_added() {
        let mut list = super::parse("| é | e acute |\n| ü | u umlaut |\n");
        super::merge(
            &mut list,
            super::parse("| ü | u diaeresis |\n| ŵ | w circumflex |\n"),
        );
        let got: Vec<_> = list.iter().map(|c| (c.c, c.name.as_str())).collect();
        assert_eq!(
            got,
            [
                ('é', "e acute"),
                ('ü', "u diaeresis"),
                ('ŵ', "w circumflex")
            ]
        );
    }
}
