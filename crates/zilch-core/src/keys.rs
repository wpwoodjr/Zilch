//! Keys in canonical form (plan section 3.7).
//!
//! Front ends convert their key events to this form before the core sees them:
//! Tab is `^I`, Enter is `^M`, Esc is `^[`, Backspace is Rubout (`\177`), and
//! Alt+key arrives as Esc followed by the key.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    /// A character, including control characters such as `'\x01'` for `^A`.
    Char(char),
    Named(Named),
    /// Ctrl+Shift+letter, only where the front end can report it. Holds the
    /// lower-case letter.
    CtrlShift(char),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Named {
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    Insert,
    Delete,
    BackTab,
    F(u8),
    /// Not a real key: in bindings, `<NonASCII>` stands for any character
    /// beyond ASCII that has no binding of its own, so self-inserting
    /// commands can take all of Unicode.
    NonAscii,
    /// Not a real key: text pasted from the system (bracketed paste) comes
    /// as `<Paste>`, so bindings decide what a paste does, if anything.
    Paste,
    /// Not real keys: sent on leaving the current window (in its mode) and
    /// on entering another (in that one's), or when the window changes to
    /// another buffer. Unbound, they do nothing.
    LeaveWindow,
    EnterWindow,
}

pub const ESC: Key = Key::Char('\x1b');
pub const RUBOUT: Key = Key::Char('\x7f');
pub const RETURN: Key = Key::Char('\r');
pub const TAB: Key = Key::Char('\t');

impl Key {
    /// The control character for `^c`, as in the original: `^A` is 1, `^[` is 27.
    pub fn ctrl(c: char) -> Key {
        match c.to_ascii_uppercase() {
            '?' => RUBOUT,
            u @ '@'..='_' => Key::Char(char::from(u as u8 - 0x40)),
            other => Key::Char(other),
        }
    }

    /// The key with ASCII letters folded to lower case, for bindings that
    /// match either case (the original's `ta_lower`).
    pub fn folded(self) -> Key {
        match self {
            Key::Char(c) => Key::Char(c.to_ascii_lowercase()),
            other => other,
        }
    }

    /// Parses the name inside `<...>` in bindings files, such as `Up`, `F1`
    /// or `C-S-z`.
    pub fn from_name(name: &str) -> Option<Key> {
        let lower = name.to_ascii_lowercase();
        let named = match lower.as_str() {
            "up" => Named::Up,
            "down" => Named::Down,
            "left" => Named::Left,
            "right" => Named::Right,
            "home" => Named::Home,
            "end" => Named::End,
            "pageup" => Named::PageUp,
            "pagedown" => Named::PageDown,
            "insert" => Named::Insert,
            "delete" => Named::Delete,
            "backtab" => Named::BackTab,
            "nonascii" => Named::NonAscii,
            "paste" => Named::Paste,
            "leavewindow" => Named::LeaveWindow,
            "enterwindow" => Named::EnterWindow,
            _ => {
                if let Some(n) = lower.strip_prefix('f').and_then(|n| n.parse::<u8>().ok()) {
                    return (1..=24).contains(&n).then_some(Key::Named(Named::F(n)));
                }
                if let Some(c) = lower.strip_prefix("c-s-") {
                    let mut chars = c.chars();
                    return match (chars.next(), chars.next()) {
                        (Some(c), None) if c.is_ascii_alphabetic() => Some(Key::CtrlShift(c)),
                        _ => None,
                    };
                }
                return None;
            }
        };
        Some(Key::Named(named))
    }
}

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Key::Char('\x7f') => write!(f, "\\177"),
            Key::Char(c) if (c as u32) < 0x20 => write!(f, "^{}", char::from(c as u8 + 0x40)),
            Key::Char(' ') => write!(f, "\\40"),
            Key::Char(c) => write!(f, "{c}"),
            Key::Named(Named::F(n)) => write!(f, "<F{n}>"),
            Key::Named(Named::NonAscii) => write!(f, "<NonASCII>"),
            Key::Named(n) => write!(f, "<{n:?}>"),
            Key::CtrlShift(c) => write!(f, "<C-S-{c}>"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_keys() {
        assert_eq!(Key::ctrl('a'), Key::Char('\x01'));
        assert_eq!(Key::ctrl('['), ESC);
        assert_eq!(Key::ctrl('?'), RUBOUT);
        assert_eq!(Key::ctrl('M'), RETURN);
        assert_eq!(Key::ctrl('M').to_string(), "^M");
    }

    #[test]
    fn names() {
        assert_eq!(Key::from_name("F12"), Some(Key::Named(Named::F(12))));
        assert_eq!(Key::from_name("c-s-Z"), Some(Key::CtrlShift('z')));
        assert_eq!(Key::from_name("nope"), None);
    }
}
