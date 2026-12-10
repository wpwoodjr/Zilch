//! Converts crossterm key events to the core's canonical keys (plan 3.7).

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use zilch_core::keys::{ESC, RETURN, RUBOUT, TAB};
use zilch_core::{Base, Key, Mods, Named};

/// The canonical keys for one key event: one, or none for key releases and
/// keys Zilch doesn't use.
pub fn convert(ev: KeyEvent) -> Vec<Key> {
    if ev.kind == KeyEventKind::Release {
        return Vec::new();
    }
    let m = ev.modifiers;
    let ctrl = m.contains(KeyModifiers::CONTROL);
    let alt = m.contains(KeyModifiers::ALT);
    let shift = m.contains(KeyModifiers::SHIFT);
    let key = match ev.code {
        KeyCode::Char(c) if ctrl && alt => {
            // On Windows, AltGr characters (such as `@` on a German keyboard)
            // arrive as Ctrl+Alt: they're ordinary characters.
            return vec![Key::Char(c)];
        }
        KeyCode::Char(c) if ctrl && shift && c.is_ascii_alphabetic() => {
            return Key::with(Mods(Mods::CTRL | Mods::SHIFT), Base::Char(c))
                .into_iter()
                .collect();
        }
        KeyCode::Char(c) if ctrl => match c {
            ' ' | '2' => Key::Char('\0'),
            '3' => ESC,
            '4' => Key::ctrl('\\'),
            '5' => Key::ctrl(']'),
            '6' => Key::ctrl('^'),
            '7' | '/' | '-' => Key::ctrl('_'),
            '8' => RUBOUT,
            c => Key::ctrl(c),
        },
        KeyCode::Char(c) => Key::Char(c),
        KeyCode::Enter => RETURN,
        KeyCode::Tab => TAB,
        KeyCode::Backspace => RUBOUT,
        KeyCode::Esc => ESC,
        // Shift+Tab, with no more Shift to add.
        KeyCode::BackTab => return modified(m & !KeyModifiers::SHIFT, Named::BackTab),
        KeyCode::Up => return modified(m, Named::Up),
        KeyCode::Down => return modified(m, Named::Down),
        KeyCode::Left => return modified(m, Named::Left),
        KeyCode::Right => return modified(m, Named::Right),
        KeyCode::Home => return modified(m, Named::Home),
        KeyCode::End => return modified(m, Named::End),
        KeyCode::PageUp => return modified(m, Named::PageUp),
        KeyCode::PageDown => return modified(m, Named::PageDown),
        KeyCode::Insert => return modified(m, Named::Insert),
        KeyCode::Delete => return modified(m, Named::Delete),
        KeyCode::F(n) => return modified(m, Named::F(n)),
        _ => return Vec::new(),
    };
    if alt {
        // New: Alt+key is a key of its own (`<A-x>`); it was Esc followed
        // by the key, as the original saw it.
        let base = match key {
            Key::Char(c) => Base::Char(c),
            _ => return vec![key],
        };
        return Key::with(Mods(Mods::ALT), base).into_iter().collect();
    }
    vec![key]
}

/// A named key with the modifiers held.
fn modified(m: KeyModifiers, named: Named) -> Vec<Key> {
    Key::with(mods(m), Base::Named(named)).into_iter().collect()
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

    fn key(code: KeyCode, m: KeyModifiers) -> Vec<Key> {
        convert(KeyEvent::new(code, m))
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
        assert_eq!(
            key(KeyCode::Char('@'), ctrl | KeyModifiers::ALT),
            vec![Key::Char('@')]
        );
    }

    #[test]
    fn releases_are_dropped() {
        let mut ev = KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE);
        ev.kind = KeyEventKind::Release;
        assert!(convert(ev).is_empty());
    }
}
