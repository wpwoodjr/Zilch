//! Converts crossterm key events to the core's canonical keys (plan 3.7).

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use std::collections::VecDeque;
use std::io;
use std::time::Duration;
use zilch_core::{Base, Key, Mods, Named};

/// What the terminal says about a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reports {
    /// Bytes, as terminals always have: Ctrl with a key is a control
    /// character, or nothing to tell it from the key.
    Bytes,
    /// The key and what's held with it (the kitty protocol).
    Keys,
    /// Windows' console: the same, but AltGr arrives as Ctrl+Alt.
    Console,
}

/// How long after Esc the rest of a key can come: nobody types that fast.
const REST_OF_KEY: Duration = Duration::from_millis(10);

/// The terminal's events. Some terminals (macOS's Terminal, for one) send
/// Alt with an arrow as Esc and then the arrow, which crossterm takes for two
/// keys, or if they come together for Esc, `[` and a letter: here they're the
/// one key they were. So is an arrow alone that a slow link has split after
/// its Esc: that looks the same, but the `[` comes a moment later.
#[derive(Debug, Default)]
pub struct Events {
    /// Read already, to see what came after an Esc.
    waiting: VecDeque<Event>,
}

impl Events {
    /// Whether there's an event to read, waiting this long for one.
    pub fn poll(&self, timeout: Duration) -> io::Result<bool> {
        Ok(!self.waiting.is_empty() || event::poll(timeout)?)
    }

    /// Takes what the terminal has answered about its colours from what has
    /// arrived, leaving the keys typed meanwhile.
    pub fn take_answers(&mut self) -> io::Result<()> {
        while crate::scheme::waiting() && event::poll(Duration::ZERO)? {
            self.waiting.push_back(event::read()?);
        }
        let mut i = 0;
        while i < self.waiting.len() {
            if starts_answer(&self.waiting[i])
                && let Answer::Whole(said, events) = answer_after(self.waiting.range(i + 1..))
            {
                self.waiting.drain(i..=i + events);
                crate::scheme::answer(&said);
            } else {
                i += 1;
            }
        }
        Ok(())
    }

    /// The next event, waiting for it.
    pub fn read(&mut self, reports: Reports) -> io::Result<Event> {
        let first = match self.waiting.pop_front() {
            Some(e) => e,
            None => event::read()?,
        };
        if crate::scheme::waiting() && starts_answer(&first) {
            // The terminal's answer about its colours, if it's late; not a
            // key, which nobody follows with another so soon.
            while let Answer::Unfinished = answer_after(self.waiting.iter()) {
                if !event::poll(REST_OF_KEY).unwrap_or(false) {
                    break;
                }
                self.waiting.push_back(event::read()?);
            }
            if let Answer::Whole(said, events) = answer_after(self.waiting.iter()) {
                self.waiting.drain(..events);
                crate::scheme::answer(&said);
                // Something to say that isn't a key: the size is as it was.
                let (width, height) = crossterm::terminal::size()?;
                return Ok(Event::Resize(width, height));
            }
        }
        if reports != Reports::Bytes || plain(&first) != Some(KeyCode::Esc) {
            return Ok(first);
        }
        let mut split = false;
        loop {
            match arrow_after_esc(&self.waiting) {
                Rest::Arrow(code, events) => {
                    self.waiting.drain(..events);
                    let held = if split && events > 1 {
                        KeyModifiers::NONE
                    } else {
                        held_with(code)
                    };
                    return Ok(Event::Key(KeyEvent::new(code, held)));
                }
                Rest::Other => return Ok(first),
                // An error will come again, when the next event is read.
                Rest::Unfinished => {
                    let now = event::poll(Duration::ZERO).unwrap_or(false);
                    if !now && !event::poll(REST_OF_KEY).unwrap_or(false) {
                        return Ok(first);
                    }
                    split |= !now && self.waiting.is_empty();
                    self.waiting.push_back(event::read()?);
                }
            }
        }
    }
}

/// Whether it can be the start of an answer from the terminal, `Esc ]`, which
/// looks like Alt+].
fn starts_answer(e: &Event) -> bool {
    matches!(e, Event::Key(k) if k.code == KeyCode::Char(']') && k.modifiers == KeyModifiers::ALT)
}

/// What came after an `Esc ]`.
#[derive(Debug, PartialEq, Eq)]
enum Answer {
    /// An answer, and how many events it took, with its end: `Esc \` or a
    /// bell.
    Whole(String, usize),
    Unfinished,
    Not,
}

fn answer_after<'a>(after: impl Iterator<Item = &'a Event>) -> Answer {
    let mut said = String::new();
    for (i, e) in after.enumerate() {
        let Event::Key(k) = e else {
            return Answer::Not;
        };
        match (k.code, k.modifiers) {
            (KeyCode::Char('\\'), KeyModifiers::ALT)
            | (KeyCode::Char('g'), KeyModifiers::CONTROL) => {
                return Answer::Whole(said, i + 1);
            }
            (KeyCode::Char(c), m)
                if (m - KeyModifiers::SHIFT).is_empty()
                    && (c.is_ascii_hexdigit() || "rgba:/;".contains(c))
                    && said.len() < 40 =>
            {
                said.push(c)
            }
            _ => return Answer::Not,
        }
        if !said.starts_with(['1', '4']) {
            return Answer::Not;
        }
    }
    Answer::Unfinished
}

/// What was held with an arrow that came after an Esc. macOS's Terminal
/// sends Option with Left and Right as Alt+B and Alt+F, so there Esc and one
/// of those is Option with Shift (or Ctrl) too. It's taken so everywhere, by
/// the user's choice, though urxvt sends Alt+Left that way.
fn held_with(arrow: KeyCode) -> KeyModifiers {
    match arrow {
        KeyCode::Left | KeyCode::Right => KeyModifiers::ALT | KeyModifiers::SHIFT,
        _ => KeyModifiers::ALT,
    }
}

/// What came after an Esc.
#[derive(Debug, PartialEq, Eq)]
enum Rest {
    /// This arrow, as this many events.
    Arrow(KeyCode, usize),
    /// Perhaps an arrow, if there's more to come.
    Unfinished,
    Other,
}

fn arrow_after_esc(after: &VecDeque<Event>) -> Rest {
    use KeyCode::{Char, Down, Left, Right, Up};
    let Some(first) = after.front() else {
        return Rest::Unfinished;
    };
    match plain(first) {
        Some(code @ (Up | Down | Left | Right)) => Rest::Arrow(code, 1),
        Some(Char('[')) => match after.get(1).map(plain) {
            None => Rest::Unfinished,
            Some(Some(Char('A'))) => Rest::Arrow(Up, 2),
            Some(Some(Char('B'))) => Rest::Arrow(Down, 2),
            Some(Some(Char('C'))) => Rest::Arrow(Right, 2),
            Some(Some(Char('D'))) => Rest::Arrow(Left, 2),
            Some(_) => Rest::Other,
        },
        _ => Rest::Other,
    }
}

/// The key pressed, if nothing was held with it but a capital's Shift.
fn plain(event: &Event) -> Option<KeyCode> {
    match event {
        Event::Key(k) if k.kind == KeyEventKind::Press => match k.code {
            KeyCode::Char(_) => (k.modifiers - KeyModifiers::SHIFT).is_empty(),
            _ => k.modifiers.is_empty(),
        }
        .then_some(k.code),
        _ => None,
    }
}

/// The canonical keys for one key event: one, or none for key releases and
/// keys Zilch doesn't use. They're the keys that arrived: what Shift+Return
/// does, say, is for the bindings. `reports` says what the terminal tells us.
pub fn convert(ev: KeyEvent, reports: Reports) -> Vec<Key> {
    let m = ev.modifiers;
    // Cmd or the Windows key, if the system passes it on, makes a shortcut
    // Zilch has no use for, not the plain key.
    let system = KeyModifiers::SUPER | KeyModifiers::HYPER | KeyModifiers::META;
    if ev.kind == KeyEventKind::Release || m.intersects(system) {
        return Vec::new();
    }
    let base = match ev.code {
        KeyCode::Char(c) => return character(c, m, reports).into_iter().collect(),
        KeyCode::Enter => Base::Char('\r'),
        KeyCode::Tab => Base::Char('\t'),
        KeyCode::Backspace => Base::Char('\x7f'),
        KeyCode::Esc => Base::Char('\x1b'),
        KeyCode::BackTab => Base::Named(Named::BackTab),
        KeyCode::Up => Base::Named(Named::Up),
        KeyCode::Down => Base::Named(Named::Down),
        KeyCode::Left => Base::Named(Named::Left),
        KeyCode::Right => Base::Named(Named::Right),
        KeyCode::Home => Base::Named(Named::Home),
        KeyCode::End => Base::Named(Named::End),
        KeyCode::PageUp => Base::Named(Named::PageUp),
        KeyCode::PageDown => Base::Named(Named::PageDown),
        KeyCode::Insert => Base::Named(Named::Insert),
        KeyCode::Delete => Base::Named(Named::Delete),
        KeyCode::F(n) => Base::Named(Named::F(n)),
        KeyCode::Menu => Base::Named(Named::Menu),
        KeyCode::Pause => Base::Named(Named::Pause),
        KeyCode::PrintScreen => Base::Named(Named::PrintScreen),
        _ => return Vec::new(),
    };
    let held = match ev.code {
        // It's Shift+Tab, with no more Shift to add.
        KeyCode::BackTab => m & !KeyModifiers::SHIFT,
        _ => m,
    };
    Key::with(mods(held), base).into_iter().collect()
}

/// A character key. Shift is in the character, except for a letter with
/// Ctrl+Shift.
fn character(c: char, mut m: KeyModifiers, reports: Reports) -> Option<Key> {
    let ctrl = m.contains(KeyModifiers::CONTROL);
    // The kitty protocol names the key and gives its shifted character
    // beside it (`,` and `<`); crossterm puts that in the key's place and
    // takes the Shift away. That's right but for Ctrl with a capital, which
    // is Ctrl+Shift with the letter: without Shift the key is in lower case.
    if ctrl && reports == Reports::Keys && c.is_ascii_uppercase() {
        m |= KeyModifiers::SHIFT;
    }
    let alt = m.contains(KeyModifiers::ALT);
    let shift = m.contains(KeyModifiers::SHIFT);
    // crossterm's names for the control characters after `^[`, which older
    // terminals send for Ctrl+`]` and the like: back to what arrived.
    let c = match c {
        '4'..='7' if ctrl && reports == Reports::Bytes => {
            ['\\', ']', '^', '_'][c as usize - '4' as usize]
        }
        c => c,
    };
    if ctrl && alt && reports == Reports::Console && !c.is_ascii_alphabetic() {
        // On Windows, AltGr characters (such as `@` on a German keyboard)
        // arrive as Ctrl+Alt: they're ordinary characters. None is a plain
        // letter, so Ctrl+Alt+C is that, unless the keyboard has a character
        // there (Polish ones do: `ć`).
        Some(Key::Char(c))
    } else if ctrl && (alt || shift && c.is_ascii_alphabetic()) {
        Key::with(mods(m), Base::Char(c))
    } else if ctrl {
        // `^X`, or for a symbol with no control character, `<C-;>`.
        Key::control_char(c).or_else(|| Key::with(mods(m), Base::Char(c)))
    } else if alt {
        // New: a key of its own (`<A-x>`); it was Esc followed by the key,
        // as the original saw it.
        Key::with(Mods(Mods::ALT), Base::Char(c))
    } else if shift && c == ' ' {
        // New: Shift+Space, which only the kitty protocol and Windows tell
        // from Space (Shift isn't in the character, as it is in a capital).
        Key::with(Mods(Mods::SHIFT), Base::Char(c))
    } else {
        Some(Key::Char(c))
    }
}

/// Ctrl, Alt and Shift, for keys and the mouse.
pub fn mods(m: KeyModifiers) -> Mods {
    let mut bits = 0;
    for (modifier, bit) in [
        (KeyModifiers::CONTROL, Mods::CTRL),
        (KeyModifiers::ALT, Mods::ALT),
        (KeyModifiers::SHIFT, Mods::SHIFT),
    ] {
        if m.contains(modifier) {
            bits |= bit;
        }
    }
    Mods(bits)
}

#[cfg(test)]
mod tests {
    use super::*;
    use zilch_core::keys::{RETURN, RUBOUT};

    fn key(code: KeyCode, m: KeyModifiers) -> Vec<Key> {
        convert(KeyEvent::new(code, m), Reports::Keys)
    }

    /// New: Shift+Space is a key of its own, where it's reported; Shift
    /// with a character is in the character.
    #[test]
    fn answers_about_colours_arent_keys() {
        // As crossterm reads them.
        let key = |c: char, m| Event::Key(KeyEvent::new(KeyCode::Char(c), m));
        let typed =
            |s: &str| -> Vec<Event> { s.chars().map(|c| key(c, KeyModifiers::NONE)).collect() };
        let mut events = typed("11;rgb:2828/2a2a/3636");
        assert_eq!(answer_after(events.iter()), Answer::Unfinished);
        events.push(key('\\', KeyModifiers::ALT));
        events.extend(typed("x"));
        let said = "11;rgb:2828/2a2a/3636".to_string();
        assert_eq!(answer_after(events.iter()), Answer::Whole(said, 22));
        events[21] = key('g', KeyModifiers::CONTROL);
        assert!(matches!(answer_after(events.iter()), Answer::Whole(_, 22)));
        // Alt+] typed, and something after it.
        assert_eq!(answer_after(typed("x").iter()), Answer::Not);
        assert_eq!(answer_after(typed("a").iter()), Answer::Not);
        assert_eq!(answer_after([].iter()), Answer::Unfinished);
    }

    #[test]
    fn shift_space_is_its_own_key() {
        let shift = KeyModifiers::SHIFT;
        let space = key(KeyCode::Char(' '), shift);
        assert_eq!(space, vec![Key::Mod(Mods(Mods::SHIFT), Base::Char(' '))]);
        assert_eq!(space[0].typed_char(), Some(' '));
        assert_eq!(Key::from_name("S-Space"), Some(space[0]));
        assert_eq!(key(KeyCode::Char('A'), shift), vec![Key::Char('A')]);
        assert_eq!(
            key(KeyCode::Char(' '), KeyModifiers::NONE),
            vec![Key::Char(' ')]
        );
    }

    #[test]
    fn control_letters_and_folding() {
        let ctrl = KeyModifiers::CONTROL;
        assert_eq!(key(KeyCode::Char('z'), ctrl), vec![Key::Char('\x1a')]);
        assert_eq!(key(KeyCode::Char('j'), ctrl), vec![Key::Char('\n')]);
        assert_eq!(key(KeyCode::Enter, KeyModifiers::NONE), vec![RETURN]);
        assert_eq!(key(KeyCode::Backspace, KeyModifiers::NONE), vec![RUBOUT]);
        let m = |bits, base| vec![Key::Mod(Mods(bits), base)];
        assert_eq!(
            key(KeyCode::Char('Z'), ctrl | KeyModifiers::SHIFT),
            m(Mods::CTRL | Mods::SHIFT, Base::Char('z'))
        );
        // New: Alt is a key of its own, not Esc then the key.
        assert_eq!(
            key(KeyCode::Char('p'), KeyModifiers::ALT),
            m(Mods::ALT, Base::Char('p'))
        );
        assert_eq!(
            key(KeyCode::Char('P'), KeyModifiers::ALT | KeyModifiers::SHIFT),
            m(Mods::ALT, Base::Char('P'))
        );
        assert_eq!(
            key(KeyCode::Enter, KeyModifiers::ALT),
            m(Mods::ALT, Base::Char('\r'))
        );
        assert_eq!(
            key(KeyCode::Up, KeyModifiers::SHIFT),
            m(Mods::SHIFT, Base::Named(Named::Up))
        );
        assert_eq!(
            key(KeyCode::Left, ctrl | KeyModifiers::SHIFT),
            m(Mods::CTRL | Mods::SHIFT, Base::Named(Named::Left))
        );
        assert_eq!(
            key(KeyCode::BackTab, KeyModifiers::SHIFT),
            vec![Key::Named(Named::BackTab)]
        );
        // Ctrl+Alt with a symbol is AltGr on Windows.
        let ctrl_alt = ctrl | KeyModifiers::ALT;
        assert_eq!(
            character('@', ctrl_alt, Reports::Console),
            Some(Key::Char('@'))
        );
        assert_eq!(
            character('ć', ctrl_alt, Reports::Console),
            Some(Key::Char('ć'))
        );
        // A letter isn't one of AltGr's characters.
        for reports in [Reports::Bytes, Reports::Keys, Reports::Console] {
            assert_eq!(character('x', ctrl_alt, reports), Key::from_name("C-A-x"));
        }
    }

    /// With the kitty protocol, the shifted character comes with no Shift
    /// (what crossterm makes of `ESC [44:60;4u`, Alt+`<`).
    #[test]
    fn shifted_characters_from_the_kitty_protocol() {
        let (ctrl, alt) = (KeyModifiers::CONTROL, KeyModifiers::ALT);
        for (c, m, name) in [
            ('<', alt, "A-<"),
            ('?', alt, "A-?"),
            ('P', alt, "A-P"),
            ('Z', ctrl, "C-S-z"),
            ('C', ctrl | alt, "C-A-S-c"),
            ('c', ctrl | alt, "C-A-c"),
            ('?', ctrl, "C-?"),
        ] {
            let named = Key::from_name(name).expect(name);
            assert_eq!(key(KeyCode::Char(c), m), vec![named], "{name}");
        }
        // Ctrl+Shift+2 and Ctrl+Shift+- on a US keyboard.
        assert_eq!(key(KeyCode::Char('@'), ctrl), vec![Key::Char('\0')]);
        assert_eq!(key(KeyCode::Char('_'), ctrl), vec![Key::Char('\x1f')]);
        // Elsewhere a capital with Ctrl is only that.
        let z = Some(Key::Char('\x1a'));
        assert_eq!(character('Z', ctrl, Reports::Bytes), z);
        assert_eq!(character('Z', ctrl, Reports::Console), z);
    }

    /// Every key keeps its modifiers, unless it's a control character.
    #[test]
    fn modifiers_are_kept() {
        let (ctrl, alt, shift) = (
            KeyModifiers::CONTROL,
            KeyModifiers::ALT,
            KeyModifiers::SHIFT,
        );
        for (code, m, name) in [
            (KeyCode::Backspace, ctrl, "C-Backspace"),
            (KeyCode::Backspace, alt, "A-Backspace"),
            (KeyCode::Backspace, shift, "S-Backspace"),
            (KeyCode::Backspace, ctrl | alt, "C-A-Backspace"),
            (KeyCode::Enter, ctrl, "C-Return"),
            (KeyCode::Enter, shift, "S-Return"),
            (KeyCode::Esc, ctrl, "C-Esc"),
            (KeyCode::Tab, ctrl, "C-Tab"),
            (KeyCode::BackTab, ctrl | shift, "C-BackTab"),
            (KeyCode::Delete, ctrl, "C-Delete"),
            (KeyCode::Char(';'), ctrl, "C-;"),
            (KeyCode::Char('1'), ctrl, "C-1"),
            (KeyCode::Char('3'), ctrl, "C-3"),
            (KeyCode::Char('5'), ctrl, "C-5"),
            (KeyCode::Char('8'), ctrl, "C-8"),
            (KeyCode::Char('/'), ctrl, "C-/"),
            (KeyCode::Char('-'), ctrl, "C--"),
            (KeyCode::Char('?'), ctrl, "C-?"),
            (KeyCode::Menu, shift, "S-Menu"),
            (KeyCode::Pause, KeyModifiers::NONE, "Pause"),
            (KeyCode::Char(';'), alt, "A-;"),
        ] {
            let named = Key::from_name(name).expect(name);
            assert_eq!(key(code, m), vec![named], "{name}");
        }
        for (c, k) in [(' ', '\0'), ('[', '\x1b'), (']', '\x1d'), ('i', '\t')] {
            assert_eq!(key(KeyCode::Char(c), ctrl), vec![Key::Char(k)], "{c}");
        }
    }

    /// An older terminal's `^]` is Ctrl+5 to crossterm; a newer one's
    /// Ctrl+5 is that key.
    #[test]
    fn control_characters_are_as_sent() {
        let ctrl = KeyModifiers::CONTROL;
        for (c, sent) in [('4', '\x1c'), ('5', '\x1d'), ('6', '\x1e'), ('7', '\x1f')] {
            assert_eq!(character(c, ctrl, Reports::Bytes), Some(Key::Char(sent)));
            let own = Some(Key::Mod(Mods(Mods::CTRL), Base::Char(c)));
            assert_eq!(character(c, ctrl, Reports::Keys), own);
            assert_eq!(character(c, ctrl, Reports::Console), own);
        }
        let plain = KeyModifiers::NONE;
        assert_eq!(character('5', plain, Reports::Bytes), Some(Key::Char('5')));
    }

    /// Alt+Up from macOS's Terminal: Esc and the arrow, as two keys or three.
    #[test]
    fn an_arrow_straight_after_esc_is_with_alt() {
        let events = |keys: &[KeyCode]| -> VecDeque<Event> {
            keys.iter()
                .map(|&code| {
                    let shift = matches!(code, KeyCode::Char(c) if c.is_ascii_uppercase());
                    let m = KeyModifiers::from_bits_truncate(u8::from(shift));
                    Event::Key(KeyEvent::new(code, m))
                })
                .collect()
        };
        let (open, a, d) = (KeyCode::Char('['), KeyCode::Char('A'), KeyCode::Char('D'));
        for (after, rest) in [
            (&[][..], Rest::Unfinished),
            (&[KeyCode::Up], Rest::Arrow(KeyCode::Up, 1)),
            (&[open], Rest::Unfinished),
            (&[open, a, a], Rest::Arrow(KeyCode::Up, 2)),
            (&[open, d], Rest::Arrow(KeyCode::Left, 2)),
            (&[open, KeyCode::Char('a')], Rest::Other),
            (&[open, KeyCode::Up], Rest::Other),
            (&[KeyCode::Esc, KeyCode::Up], Rest::Other),
            (&[KeyCode::Home], Rest::Other),
        ] {
            assert_eq!(arrow_after_esc(&events(after)), rest, "{after:?}");
        }
        assert_eq!(held_with(KeyCode::Up), KeyModifiers::ALT);
        let both = KeyModifiers::ALT | KeyModifiers::SHIFT;
        assert_eq!(held_with(KeyCode::Left), both);
        let held = KeyEvent::new(KeyCode::Up, KeyModifiers::CONTROL);
        assert_eq!(arrow_after_esc(&[Event::Key(held)].into()), Rest::Other);
    }

    #[test]
    fn system_shortcuts_are_ignored() {
        assert!(key(KeyCode::Char('c'), KeyModifiers::SUPER).is_empty());
        assert!(key(KeyCode::Left, KeyModifiers::SUPER).is_empty());
    }

    #[test]
    fn releases_are_dropped() {
        let mut ev = KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE);
        ev.kind = KeyEventKind::Release;
        assert!(convert(ev, Reports::Keys).is_empty());
    }
}
