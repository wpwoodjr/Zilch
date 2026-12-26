//! Word classes, for moving by words (the original's `WORD.RAT` and
//! `q_se_define_word_class` in `SESSION.RAT`).
//!
//! Each class has primary members, which start a word, and secondary members,
//! which only continue one. The original's default, `A-Za-z~0-9,0-9~.A-Za-z,)`,
//! has three classes: words (letters, then letters and digits), numbers
//! (digits, then digits, `.` and letters) and `)` on its own. Here letters and
//! digits are Unicode letters and digits, and combining marks continue a word.
//! New: `_` is a letter, so an identifier (`foo_bar`, `_x`) is one word.

/// The class a character starts a word in, or 0 if it doesn't start one.
pub fn primary_class(c: char) -> u8 {
    if c.is_alphabetic() || c == '_' {
        1
    } else if c.is_numeric() {
        2
    } else if c == ')' {
        3
    } else {
        0
    }
}

/// Whether `c` continues a word of `class`. Class 0 means "any word".
pub fn continues(c: char, class: u8) -> bool {
    let mark = matches!(c as u32, 0x300..=0x36F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F);
    match class {
        0 => primary_class(c) != 0,
        1 => c.is_alphanumeric() || c == '_' || mark,
        2 => c.is_alphanumeric() || c == '.' || mark,
        3 => c == ')',
        _ => false,
    }
}

/// The class of the word that ends at `p`, or 0 if none does: a word
/// started on the line, and `p` just past its last character.
pub fn class_ending_at(char_at: impl Fn(usize) -> Option<char>, p: usize) -> u8 {
    let start = previous(&char_at, p, false);
    let class = char_at(start).map_or(0, primary_class);
    if class == 0 || start >= p || next(&char_at, start, false) != p {
        return 0;
    }
    class
}

/// Where moving by a word forward from `p` goes: past the end of the next
/// word (`WORD.RAT`), stopping at a line's end unless `cross`.
pub fn next(char_at: impl Fn(usize) -> Option<char>, mut p: usize, cross: bool) -> usize {
    while let Some(c) = char_at(p) {
        if primary_class(c) != 0 || (c == '\n' && !cross) {
            break;
        }
        p += 1;
    }
    let class = char_at(p).map_or(0, primary_class);
    while char_at(p).is_some_and(|c| continues(c, class)) {
        p += 1;
    }
    p
}

/// Where moving by a word back from `p` goes: the start of the previous
/// word (`WORD.RAT:19-32`), stopping at a line's start unless `cross`.
pub fn previous(char_at: impl Fn(usize) -> Option<char>, mut p: usize, cross: bool) -> usize {
    // `p` is one past the character being looked at.
    while p > 0 {
        let c = char_at(p - 1).unwrap_or(' ');
        if primary_class(c) != 0 || (c == '\n' && !cross) {
            break;
        }
        p -= 1;
    }
    let class = match p {
        0 => 0,
        _ => char_at(p - 1).map_or(0, primary_class),
    };
    while p > 0 && char_at(p - 1).is_some_and(|c| continues(c, class)) {
        p -= 1;
    }
    p
}
