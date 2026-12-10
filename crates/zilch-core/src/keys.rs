//! Keys in canonical form (plan section 3.7).
//!
//! Front ends convert their key events to this form before the core sees them:
//! Tab is `^I`, Enter is `^M`, Esc is `^[`, Backspace is Rubout (`\177`), and
//! Ctrl+letter is its control character. Other keys held with Ctrl, Alt or
//! Shift are [`Key::Mod`]: Shift+Up, Ctrl+Left, Alt+x (new: Alt was turned
//! into Esc followed by the key, as the original saw it).

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    /// A character, including control characters such as `'\x01'` for `^A`.
    Char(char),
    Named(Named),
    /// A key held with modifiers, only where the front end can report it:
    /// a named key with any of Ctrl, Alt and Shift (`<S-Up>`, `<C-A-Left>`),
    /// a character with Alt (`<A-x>`, the case as typed), or a letter with
    /// Ctrl+Shift (`<C-S-z>`, held in lower case).
    Mod(Mods, Base),
}

/// Ctrl, Alt and Shift, as bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Mods(pub u8);

impl Mods {
    pub const CTRL: u8 = 1;
    pub const ALT: u8 = 2;
    pub const SHIFT: u8 = 4;

    pub fn has(self, bit: u8) -> bool {
        self.0 & bit != 0
    }
}

/// The key held with modifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Base {
    Char(char),
    Named(Named),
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
    /// Not real keys: the terminal's window gaining or losing focus, where
    /// the terminal reports it (you may have copied something elsewhere).
    FocusGained,
    FocusLost,
    /// Not keys: the mouse (`<Click>`, `<ModeLineDrag>`), with where it
    /// happened kept for the command bound to it.
    Mouse(Area, Gesture),
}

/// Where on the screen a mouse event happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Area {
    Text,
    ModeLine,
    MessageLine,
}

/// What the mouse did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesture {
    Click,
    DoubleClick,
    TripleClick,
    MiddleClick,
    RightClick,
    /// Moving with the left button held, after a press: once for each
    /// screen cell the pointer reaches.
    Drag,
    /// The left button let go, after a press.
    Release,
    WheelUp,
    WheelDown,
}

const AREAS: [(Area, &str); 3] = [
    (Area::ModeLine, "ModeLine"),
    (Area::MessageLine, "MessageLine"),
    (Area::Text, ""),
];

const GESTURES: [Gesture; 9] = [
    Gesture::Click,
    Gesture::DoubleClick,
    Gesture::TripleClick,
    Gesture::MiddleClick,
    Gesture::RightClick,
    Gesture::Drag,
    Gesture::Release,
    Gesture::WheelUp,
    Gesture::WheelDown,
];

impl Named {
    /// The name inside `<...>`.
    pub fn name(self) -> String {
        match self {
            Named::F(n) => format!("F{n}"),
            Named::NonAscii => "NonASCII".into(),
            Named::Mouse(area, gesture) => {
                let prefix = AREAS
                    .iter()
                    .find(|(a, _)| *a == area)
                    .map_or("", |(_, p)| p);
                format!("{prefix}{gesture:?}")
            }
            n => format!("{n:?}"),
        }
    }

    /// A mouse event's name: `Click`, `ModeLineDrag`.
    fn mouse(lower: &str) -> Option<Named> {
        for (area, prefix) in AREAS {
            let Some(rest) = lower.strip_prefix(&prefix.to_ascii_lowercase()) else {
                continue;
            };
            if let Some(&g) = GESTURES
                .iter()
                .find(|g| format!("{g:?}").eq_ignore_ascii_case(rest))
            {
                return Some(Named::Mouse(area, g));
            }
        }
        None
    }

    /// Not a key on the keyboard, and no modifiers are held with it (the
    /// mouse's events can have them: `<S-Click>`).
    pub fn is_event(self) -> bool {
        matches!(
            self,
            Named::NonAscii
                | Named::Paste
                | Named::LeaveWindow
                | Named::EnterWindow
                | Named::FocusGained
                | Named::FocusLost
        )
    }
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

    /// A key held with modifiers, if the combination is one a front end
    /// reports this way; with none, the plain key. A character takes Alt
    /// (and Ctrl+Shift for a letter): Ctrl alone is its control character,
    /// Shift alone its other case, and Ctrl+Alt is AltGr on Windows.
    pub fn with(mods: Mods, base: Base) -> Option<Key> {
        let (c, a, s) = (
            mods.has(Mods::CTRL),
            mods.has(Mods::ALT),
            mods.has(Mods::SHIFT),
        );
        match base {
            _ if mods.0 == 0 => Some(match base {
                Base::Char(ch) => Key::Char(ch),
                Base::Named(n) => Key::Named(n),
            }),
            Base::Named(_) => Some(Key::Mod(mods, base)),
            Base::Char(ch) if c && s && !a && ch.is_ascii_alphabetic() => {
                Some(Key::Mod(mods, Base::Char(ch.to_ascii_lowercase())))
            }
            Base::Char(_) if a && !c && !s => Some(Key::Mod(mods, base)),
            Base::Char(_) => None,
        }
    }

    /// Parses the name inside `<...>` in bindings files: `Up`, `F1`, or
    /// with modifiers first, `S-Up`, `C-S-Left`, `A-x`, `C-S-z`.
    pub fn from_name(name: &str) -> Option<Key> {
        let mut mods = 0;
        let mut rest = name;
        while rest.len() > 2 && rest.as_bytes()[1] == b'-' {
            mods |= match rest.as_bytes()[0].to_ascii_lowercase() {
                b'c' => Mods::CTRL,
                b'a' => Mods::ALT,
                b's' => Mods::SHIFT,
                _ => return None,
            };
            rest = &rest[2..];
        }
        if mods == 0 {
            return Self::plain_name(name);
        }
        let base = match Self::plain_name(rest) {
            Some(Key::Named(n)) => Base::Named(n),
            _ => {
                let mut chars = rest.chars();
                match (chars.next(), chars.next(), chars.next()) {
                    (Some(c), None, _) => Base::Char(c),
                    (Some('^'), Some(c), None) => match Key::ctrl(c) {
                        Key::Char(c) => Base::Char(c),
                        _ => return None,
                    },
                    _ => return None,
                }
            }
        };
        if matches!(base, Base::Named(n) if n.is_event()) {
            return None;
        }
        Key::with(Mods(mods), base)
    }

    fn plain_name(name: &str) -> Option<Key> {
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
            "focusgained" => Named::FocusGained,
            "focuslost" => Named::FocusLost,
            _ => {
                if let Some(n) = lower.strip_prefix('f').and_then(|n| n.parse::<u8>().ok()) {
                    return (1..=24).contains(&n).then_some(Key::Named(Named::F(n)));
                }
                return Named::mouse(&lower).map(Key::Named);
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
            Key::Named(n) => write!(f, "<{}>", n.name()),
            Key::Mod(m, base) => {
                f.write_str("<")?;
                for (bit, p) in [(Mods::CTRL, "C-"), (Mods::ALT, "A-"), (Mods::SHIFT, "S-")] {
                    if m.has(bit) {
                        f.write_str(p)?;
                    }
                }
                match base {
                    Base::Named(n) => f.write_str(&n.name())?,
                    Base::Char(c) if (c as u32) < 0x20 => {
                        write!(f, "^{}", char::from(c as u8 + 0x40))?
                    }
                    Base::Char(c) => write!(f, "{c}")?,
                }
                f.write_str(">")
            }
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
        let m = |bits, base| Some(Key::Mod(Mods(bits), base));
        assert_eq!(
            Key::from_name("c-s-Z"),
            m(Mods::CTRL | Mods::SHIFT, Base::Char('z'))
        );
        assert_eq!(
            Key::from_name("S-Up"),
            m(Mods::SHIFT, Base::Named(Named::Up))
        );
        assert_eq!(
            Key::from_name("C-S-Left"),
            m(Mods::CTRL | Mods::SHIFT, Base::Named(Named::Left))
        );
        assert_eq!(Key::from_name("A-x"), m(Mods::ALT, Base::Char('x')));
        assert_eq!(Key::from_name("A-X"), m(Mods::ALT, Base::Char('X')));
        assert_eq!(Key::from_name("A-^M"), m(Mods::ALT, Base::Char('\r')));
        // Ctrl+x is ^X, Shift+x is X, and Ctrl+Alt is AltGr.
        assert_eq!(Key::from_name("C-x"), None);
        assert_eq!(Key::from_name("S-x"), None);
        assert_eq!(Key::from_name("C-A-x"), None);
        assert_eq!(Key::from_name("S-Paste"), None);
        assert_eq!(Key::from_name("nope"), None);
        // Written back as read.
        assert_eq!(Key::from_name("ModeLine"), None);
        for name in [
            "<C-S-z>",
            "<S-Up>",
            "<C-A-S-F5>",
            "<A-x>",
            "<A-^M>",
            "<PageDown>",
            "<Click>",
            "<S-Click>",
            "<MessageLineClick>",
            "<C-WheelUp>",
            "<ModeLineDrag>",
        ] {
            let k = Key::from_name(&name[1..name.len() - 1]).expect(name);
            assert_eq!(k.to_string(), name);
        }
    }
}
