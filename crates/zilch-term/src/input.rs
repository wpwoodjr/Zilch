//! Converts crossterm key events to the core's canonical keys (plan 3.7).

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use zilch_core::keys::{ESC, RETURN, RUBOUT, TAB};
use zilch_core::{Key, Named};

/// The canonical keys for one key event: usually one, two for Alt+key (Esc
/// then the key), none for key releases and keys Zilch doesn't use.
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
            Key::CtrlShift(c.to_ascii_lowercase())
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
        KeyCode::BackTab => Key::Named(Named::BackTab),
        KeyCode::Backspace => RUBOUT,
        KeyCode::Esc => ESC,
        KeyCode::Up => Key::Named(Named::Up),
        KeyCode::Down => Key::Named(Named::Down),
        KeyCode::Left => Key::Named(Named::Left),
        KeyCode::Right => Key::Named(Named::Right),
        KeyCode::Home => Key::Named(Named::Home),
        KeyCode::End => Key::Named(Named::End),
        KeyCode::PageUp => Key::Named(Named::PageUp),
        KeyCode::PageDown => Key::Named(Named::PageDown),
        KeyCode::Insert => Key::Named(Named::Insert),
        KeyCode::Delete => Key::Named(Named::Delete),
        KeyCode::F(n) => Key::Named(Named::F(n)),
        _ => return Vec::new(),
    };
    if alt {
        // Alt+key is Esc followed by the key, as the original saw it.
        vec![ESC, key]
    } else {
        vec![key]
    }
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
        assert_eq!(
            key(KeyCode::Char('Z'), ctrl | KeyModifiers::SHIFT),
            vec![Key::CtrlShift('z')]
        );
        assert_eq!(
            key(KeyCode::Char('p'), KeyModifiers::ALT),
            vec![ESC, Key::Char('p')]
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
