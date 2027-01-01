//! New: the characters `\?` offers, in insert mode and at a prompt (the
//! user's, 2027-01-01), from `bindings/characters.md`: a table's rows, each
//! a character and its name.

use std::sync::OnceLock;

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

/// Every character in the file, in its order.
pub fn all() -> &'static [Character] {
    static ALL: OnceLock<Vec<Character>> = OnceLock::new();
    ALL.get_or_init(|| parse(FILE))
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
        assert!(super::all().len() > 100);
    }
}
