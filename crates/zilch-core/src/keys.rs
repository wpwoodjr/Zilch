//! Keys in canonical form (plan section 3.7).
//!
//! Front ends convert their key events to this form before the core sees them:
//! Tab is `^I`, Enter is `^M`, Esc is `^[`, Backspace is Rubout (`\177`), and
//! Ctrl+letter is its control character. Other keys held with Ctrl, Alt or
//! Shift are [`Key::Mod`]: Shift+Up, Ctrl+Left, Ctrl+Backspace, Alt+x (new:
//! Alt was turned into Esc followed by the key, as the original saw it).

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    /// A character, including control characters such as `'\x01'` for `^A`.
    Char(char),
    Named(Named),
    /// A key held with modifiers, only where the front end can report it:
    /// a named key with any of Ctrl, Alt and Shift (`<S-Up>`, `<C-A-Left>`),
    /// and so Backspace, Return, Tab and Esc (`<C-Backspace>`, held as their
    /// characters), a character with Alt (`<A-x>`, the case as typed), a
    /// letter with Ctrl+Shift (`<C-S-z>`, held in lower case), or a digit or
    /// symbol with Ctrl that has no control character (`<C-;>`).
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
    Menu,
    Pause,
    PrintScreen,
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
    /// Not a real key: the terminal resized, after the windows are fitted
    /// to it (which is built in).
    Resize,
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
    /// The `≡` at the start of a mode line, there when the map binds
    /// `<MenuClick>`; the `—`, `=`, `+` and `×` beside it, likewise.
    Menu,
    Split,
    /// New: the `│` beside the `—`, which splits the current pane.
    SplitPane,
    Equalize,
    Maximise,
    Close,
    /// The `R` before the buffer's name, bright in a readonly map, and the
    /// `*` beside it, bright when it's changed (each pane's own).
    Readonly,
    Modified,
    /// New: the name of a pane's buffer, a button if a click on it is bound.
    Name,
    /// New: the `│` between two panes.
    Divider,
    /// New: a `$` at the left or right edge of a line cut off, where the
    /// map binds a click on it (else it's the text).
    LeftDollar,
    RightDollar,
    /// New: the scroll marker in a pane's last column (marker.rs), where
    /// the map binds a drag of it (else it's the text).
    ScrollMarker,
    /// New: the sideways marker on a pane's mode line (marker.rs), where
    /// the map binds a drag of it (else it's the mode line).
    SideMarker,
}

impl Area {
    /// A button on a mode line: a press on it is always a click.
    pub fn is_button(self) -> bool {
        matches!(
            self,
            Area::Menu
                | Area::Split
                | Area::SplitPane
                | Area::Equalize
                | Area::Maximise
                | Area::Close
                | Area::Readonly
                | Area::Modified
                | Area::Name
        )
    }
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
    /// New: sideways, where the terminal sends it.
    WheelLeft,
    WheelRight,
}

impl Gesture {
    /// Whether it's a button going down.
    pub fn is_press(self) -> bool {
        use Gesture::*;
        matches!(
            self,
            Click | DoubleClick | TripleClick | MiddleClick | RightClick
        )
    }
}

const AREAS: [(Area, &str); 17] = [
    (Area::ModeLine, "ModeLine"),
    (Area::MessageLine, "MessageLine"),
    (Area::Menu, "Menu"),
    (Area::Split, "Split"),
    (Area::SplitPane, "SplitPane"),
    (Area::Divider, "Divider"),
    (Area::Equalize, "Equalize"),
    (Area::Maximise, "Maximise"),
    (Area::Close, "Close"),
    (Area::Readonly, "Readonly"),
    (Area::Modified, "Modified"),
    (Area::Name, "Name"),
    (Area::LeftDollar, "LeftDollar"),
    (Area::RightDollar, "RightDollar"),
    (Area::ScrollMarker, "ScrollMarker"),
    (Area::SideMarker, "SideMarker"),
    (Area::Text, ""),
];

const GESTURES: [Gesture; 11] = [
    Gesture::Click,
    Gesture::DoubleClick,
    Gesture::TripleClick,
    Gesture::MiddleClick,
    Gesture::RightClick,
    Gesture::Drag,
    Gesture::Release,
    Gesture::WheelUp,
    Gesture::WheelDown,
    Gesture::WheelLeft,
    Gesture::WheelRight,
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
                | Named::Resize
        )
    }
}

pub const ESC: Key = Key::Char('\x1b');
pub const RUBOUT: Key = Key::Char('\x7f');
pub const RETURN: Key = Key::Char('\r');
pub const TAB: Key = Key::Char('\t');

/// Keys with names of their own that are held as characters.
/// The first of a character's names is how it's written, in saved macros
/// too: `<Enter>`, as keyboards have it (the user's); `<Enter>` is read
/// as well, as files written before have it.
const CHAR_KEYS: [(char, &str); 5] = [
    ('\x7f', "Backspace"),
    ('\r', "Enter"),
    ('\r', "Return"),
    ('\t', "Tab"),
    ('\x1b', "Esc"),
];

/// The name of a key held as a character: `Backspace` for `\177`.
pub(crate) fn char_key_name(c: char) -> Option<&'static str> {
    CHAR_KEYS.iter().find(|(k, _)| *k == c).map(|(_, n)| *n)
}

impl Key {
    /// Whether it's the mouse's, not a real key.
    pub fn is_mouse(&self) -> bool {
        matches!(
            self,
            Key::Named(Named::Mouse(..)) | Key::Mod(_, Base::Named(Named::Mouse(..)))
        )
    }

    /// The control character for `^c`, as in the original: `^A` is 1, `^[` is 27.
    pub fn ctrl(c: char) -> Key {
        match c.to_ascii_uppercase() {
            '?' => RUBOUT,
            u @ '@'..='_' => Key::Char(char::from(u as u8 - 0x40)),
            other => Key::Char(other),
        }
    }

    /// The control character Ctrl with a character is, if it has one:
    /// Ctrl+X is `^X`, Ctrl+`]` is `^]` and Ctrl+Space is `^@`. Ctrl with a
    /// digit or another symbol is a key of its own.
    pub fn control_char(c: char) -> Option<Key> {
        match c {
            ' ' => Some(Key::Char('\0')),
            '@'..='_' | 'a'..='z' => Some(Key::ctrl(c)),
            _ => None,
        }
    }

    /// The key with ASCII letters folded to lower case, for bindings that
    /// match either case (the original's `ta_lower`).
    pub fn folded(self) -> Key {
        match self {
            Key::Char(c) => Key::Char(c.to_ascii_lowercase()),
            Key::Mod(Mods(Mods::ALT), Base::Char(c)) => {
                Key::Mod(Mods(Mods::ALT), Base::Char(c.to_ascii_lowercase()))
            }
            other => other,
        }
    }

    /// A key held with modifiers, if the combination is one a front end
    /// reports this way; with none, the plain key. Backspace, Return, Tab
    /// and Esc take any, as named keys do (Shift+Tab is `BackTab`). Other
    /// characters take Alt, or Ctrl where that isn't a control character
    /// (Ctrl+Shift for a letter): Shift alone is the other case. Ctrl+Alt
    /// with one is Alt with its control character, as terminals send it.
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
            Base::Char('\t') if s => {
                Key::with(Mods(mods.0 & !Mods::SHIFT), Base::Named(Named::BackTab))
            }
            Base::Char(ch) if char_key_name(ch).is_some() => Some(Key::Mod(mods, base)),
            Base::Char(ch) if c && s && !a && ch.is_ascii_alphabetic() => {
                Some(Key::Mod(mods, Base::Char(ch.to_ascii_lowercase())))
            }
            Base::Char(ch) if c && a => match Key::control_char(ch) {
                _ if s && ch.is_ascii_alphabetic() => {
                    Some(Key::Mod(mods, Base::Char(ch.to_ascii_lowercase())))
                }
                Some(Key::Char(k)) => Key::with(Mods(Mods::ALT), Base::Char(k)),
                _ => Some(Key::Mod(mods, base)),
            },
            Base::Char(ch) if c && Key::control_char(ch).is_none() => Some(Key::Mod(mods, base)),
            Base::Char(_) if a && !c && !s => Some(Key::Mod(mods, base)),
            // New: Shift+Space, where the front end can tell it from Space
            // (the kitty protocol, Windows): Shift isn't in the character.
            Base::Char(' ') if s && !c && !a => Some(Key::Mod(mods, base)),
            Base::Char(_) => None,
        }
    }

    /// The character a typing key types: its own, or a space for
    /// Shift+Space.
    pub fn typed_char(self) -> Option<char> {
        match self {
            Key::Char(c) => Some(c),
            Key::Mod(Mods(Mods::SHIFT), Base::Char(' ')) => Some(' '),
            _ => None,
        }
    }

    /// Parses the name inside `<...>` in bindings files: `Up`, `F1`, or
    /// with modifiers first, `S-Up`, `C-S-Left`, `C-Backspace`, `A-x`,
    /// `C-S-z`.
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
            Some(Key::Char(c)) => Base::Char(c),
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
        if (mods, base) == (Mods::CTRL, Base::Char(' ')) {
            return Key::control_char(' ');
        }
        Key::with(Mods(mods), base)
    }

    fn plain_name(name: &str) -> Option<Key> {
        let lower = name.to_ascii_lowercase();
        if let Some((c, _)) = CHAR_KEYS.iter().find(|(_, n)| n.eq_ignore_ascii_case(name)) {
            return Some(Key::Char(*c));
        }
        if lower == "space" {
            return Some(Key::Char(' '));
        }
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
            "menu" => Named::Menu,
            "pause" => Named::Pause,
            "printscreen" => Named::PrintScreen,
            "nonascii" => Named::NonAscii,
            "paste" => Named::Paste,
            "leavewindow" => Named::LeaveWindow,
            "enterwindow" => Named::EnterWindow,
            "focusgained" => Named::FocusGained,
            "focuslost" => Named::FocusLost,
            "resize" => Named::Resize,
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

/// A key with modifiers as it's typed and written: Ctrl+Alt+X, held as Alt
/// with `^X`.
pub(crate) fn as_typed(m: Mods, base: Base) -> (Mods, Base) {
    match base {
        Base::Char(c) if (c as u32) < 0x20 && char_key_name(c).is_none() => (
            Mods(m.0 | Mods::CTRL),
            Base::Char(char::from(c as u8 + 0x40).to_ascii_lowercase()),
        ),
        _ => (m, base),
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
                let (m, base) = as_typed(m, base);
                f.write_str("<")?;
                for (bit, p) in [(Mods::CTRL, "C-"), (Mods::ALT, "A-"), (Mods::SHIFT, "S-")] {
                    if m.has(bit) {
                        f.write_str(p)?;
                    }
                }
                match base {
                    Base::Named(n) => f.write_str(&n.name())?,
                    Base::Char(c) => match char_key_name(c) {
                        Some(n) => f.write_str(n)?,
                        None if c == ' ' => f.write_str("Space")?,
                        None => write!(f, "{c}")?,
                    },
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
        // Backspace, Return, Tab and Esc are characters, with names.
        assert_eq!(Key::from_name("Backspace"), Some(RUBOUT));
        assert_eq!(Key::from_name("Space"), Some(Key::Char(' ')));
        assert_eq!(Key::from_name("C-Space"), Some(Key::Char('\0')));
        assert_eq!(
            Key::from_name("C-Backspace"),
            m(Mods::CTRL, Base::Char('\x7f'))
        );
        assert_eq!(Key::from_name("A-^?"), Key::from_name("A-Backspace"));
        assert_eq!(Key::from_name("S-Tab"), Some(Key::Named(Named::BackTab)));
        assert_eq!(Key::from_name("C-S-Tab"), Key::from_name("C-BackTab"));
        // Ctrl with a symbol, unless it's a control character.
        assert_eq!(Key::from_name("C-;"), m(Mods::CTRL, Base::Char(';')));
        assert_eq!(Key::from_name("C-/"), m(Mods::CTRL, Base::Char('/')));
        assert_eq!(Key::from_name("C-5"), m(Mods::CTRL, Base::Char('5')));
        assert_eq!(Key::from_name("C-]"), None);
        assert_eq!(Key::from_name("C-["), None);
        // Ctrl+x is ^X, and Shift+x is X.
        assert_eq!(Key::from_name("C-x"), None);
        assert_eq!(Key::from_name("S-x"), None);
        // Ctrl+Alt is Alt with the control character.
        assert_eq!(Key::from_name("C-A-x"), m(Mods::ALT, Base::Char('\x18')));
        assert_eq!(Key::from_name("A-^X"), Key::from_name("C-A-x"));
        assert_eq!(Key::from_name("C-A-m"), Key::from_name("A-Return"));
        // Enter, as keyboards have it, is Return too.
        assert_eq!(Key::from_name("A-Enter"), Key::from_name("A-Return"));
        assert_eq!(Key::from_name("Enter"), Some(RETURN));
        assert_eq!(Key::from_name("S-Paste"), None);
        assert_eq!(Key::from_name("nope"), None);
        // Written back as read.
        assert_eq!(Key::from_name("ModeLine"), None);
        for name in [
            "<C-S-z>",
            "<S-Up>",
            "<C-A-S-F5>",
            "<A-x>",
            "<A-Enter>",
            "<A-Space>",
            "<C-A-h>",
            "<C-A-S-x>",
            "<C-A-;>",
            "<C-Backspace>",
            "<S-Enter>",
            "<C-Tab>",
            "<C-;>",
            "<C-->",
            "<C-8>",
            "<Menu>",
            "<PrintScreen>",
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
