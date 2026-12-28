//! Help (`?`): the bindings file loaded, with its keys and
//! descriptions filled in (`md_bindings`). Here: how keys are written in it.

use crate::bindings::Lookup;
use crate::editor::Editor;
use crate::keys::{Area, Base, Gesture, Key, Mods, Named};

impl Editor {
    /// Help in Markdown: the bindings file loaded, its errors first and the
    /// commands it doesn't bind last.
    pub fn help_markdown(&self) -> String {
        self.bindings_file
            .as_ref()
            .map(|f| f.help_markdown())
            .unwrap_or_default()
    }

    /// The keys on the keyboard the bindings use, in their order, and what
    /// for, in a few words: for the key test. Plain characters are left out,
    /// as they always arrive, and so is Esc, which begins other keys.
    pub fn keys_used(&self) -> Vec<(Key, String)> {
        let b = &self.bindings;
        let mut out: Vec<(Key, String)> = Vec::new();
        let mut add = |key: Key, text: String| {
            let typed = match key {
                Key::Char(c) => c.is_control() && c != '\x1b',
                // Focus is reported much as keys are: the key test asks for it.
                Key::Named(Named::FocusGained | Named::FocusLost) => true,
                Key::Named(n) => !n.is_event() && !matches!(n, Named::Mouse(..)),
                Key::Mod(_, Base::Named(n)) => !matches!(n, Named::Mouse(..)),
                Key::Mod(..) => true,
            };
            if typed && !out.iter().any(|(k, _)| *k == key) {
                out.push((key, text));
            }
        };
        // Keys as bound: `<A-x>` is typed as Alt+X, and `<A-X>`, which
        // matches only the capital, as Alt+Shift+X.
        for (mode, keys, action) in &b.log {
            let name = action.name();
            // These take every key there is, or say why one does nothing.
            if ["in_self_insert", "pr_self_insert", "say_readonly"].contains(&name.as_str())
                || b.lookup(*mode, keys) != Lookup::Found(action)
            {
                continue;
            }
            let file = self.bindings_file.as_ref();
            let text = file.and_then(|f| f.describe(&name, keys)).unwrap_or(name);
            let text = text.replace("{file}", "file");
            let text = crate::menu::first_sentence(&text);
            let text = text.split(" (").next().unwrap_or_default().to_string();
            match keys.as_slice() {
                [key] => add(*key, text),
                [first, rest @ ..] => {
                    let menu = b.menu_name(&[*first]);
                    let begins = menu.map_or_else(|| "Begins longer ones".into(), String::from);
                    add(*first, begins);
                    for key in rest {
                        add(*key, format!("{}: {text}", sequence(keys)));
                    }
                }
                [] => {}
            }
        }
        // Keys that are a button's click (`%click`), for its menu.
        for &(key, click) in &b.key_clicks {
            let menu = b.menu_name(&[click]);
            let menu =
                menu.map(|name| name.replace("{file}", "file").replace("{window}", "window"));
            add(key, format!("Opens a menu: {}", menu.unwrap_or_default()));
        }
        out
    }
}

/// Help without the tables that lost all their rows, and the sections
/// (`##`) left with nothing in them.
pub(crate) fn drop_empty(lines: Vec<String>) -> String {
    let is_table = |l: &str| l.starts_with('|');
    // A table whose rows are all gone is its blank header and rule.
    let mut kept: Vec<String> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if is_table(&lines[i]) {
            let end = (i..lines.len())
                .find(|&j| !is_table(&lines[j]))
                .unwrap_or(lines.len());
            if end - i > 2 {
                kept.extend_from_slice(&lines[i..end]);
            }
            i = end;
        } else {
            kept.push(lines[i].clone());
            i += 1;
        }
    }
    // A section with only blank lines left.
    let mut out = String::new();
    let mut section: Vec<String> = Vec::new();
    let flush = |section: &mut Vec<String>, out: &mut String| {
        let empty = section.len() > 1
            && section[0].starts_with("## ")
            && section[1..].iter().all(|l| l.trim().is_empty());
        if !empty {
            for l in section.iter() {
                out.push_str(l);
                out.push('\n');
            }
        }
        section.clear();
    };
    for l in kept {
        if l.starts_with("## ") {
            flush(&mut section, &mut out);
        }
        section.push(l);
    }
    flush(&mut section, &mut out);
    out
}

/// Key sequences as help shows them: each in code, `or` between them, and
/// runs of three or more that differ only in a last character that counts
/// up (`0`–`9`, `x1`–`x9`) as a range.
pub fn keys_text(keys: &[Vec<Key>]) -> String {
    let last = |k: &[Key]| match k.last() {
        Some(Key::Char(c)) if !c.is_control() && *c != ' ' => Some((None, *c)),
        Some(Key::Mod(m, Base::Char(c))) if !c.is_control() => Some((Some(*m), *c)),
        _ => None,
    };
    let follows = |a: &[Key], b: &[Key]| {
        a.len() == b.len()
            && a[..a.len() - 1] == b[..b.len() - 1]
            && matches!((last(a), last(b)), (Some((m, x)), Some((n, y))) if m == n && y as u32 == x as u32 + 1)
    };
    let mut parts = Vec::new();
    let mut i = 0;
    while i < keys.len() {
        let mut j = i;
        while j + 1 < keys.len() && follows(&keys[j], &keys[j + 1]) {
            j += 1;
        }
        if j >= i + 2 {
            parts.push(format!(
                "{}–{}",
                code(&sequence(&keys[i])),
                code(&sequence(&keys[j]))
            ));
            i = j + 1;
        } else {
            parts.push(code(&sequence(&keys[i])));
            i += 1;
        }
    }
    parts.join(" or ")
}

/// A key sequence: `wu`, `x$`, `Page Up`, `Esc ~`.
pub(crate) fn sequence(keys: &[Key]) -> String {
    let labels: Vec<String> = keys.iter().map(key_label).collect();
    if labels.iter().all(|l| l.chars().count() == 1) {
        labels.concat()
    } else {
        labels.join(" ")
    }
}

/// One key as help names it.
pub fn key_label(key: &Key) -> String {
    match *key {
        Key::Char(' ') => "Space".into(),
        Key::Char('\x1b') => "Esc".into(),
        // Enter, as keyboards have it, not Return (the user's).
        Key::Char('\r') => "Enter".into(),
        Key::Char('\t') => "Tab".into(),
        Key::Char('\x7f') => "Backspace".into(),
        Key::Char(c) if (c as u32) < 0x20 => format!("^{}", char::from(c as u8 + 0x40)),
        Key::Char(c) => c.to_string(),
        Key::Named(Named::PageUp) => "Page Up".into(),
        Key::Named(Named::PageDown) => "Page Down".into(),
        Key::Named(Named::BackTab) => "Shift+Tab".into(),
        Key::Named(Named::PrintScreen) => "Print Screen".into(),
        Key::Named(Named::F(n)) => format!("F{n}"),
        Key::Named(Named::NonAscii) => "any other character".into(),
        Key::Named(Named::Paste) => "Paste".into(),
        Key::Named(Named::LeaveWindow) => "Leaving a window".into(),
        Key::Named(Named::EnterWindow) => "Entering a window".into(),
        Key::Named(Named::FocusGained) => "The terminal gaining focus".into(),
        Key::Named(Named::FocusLost) => "The terminal losing focus".into(),
        Key::Named(Named::Resize) => "The terminal resizing".into(),
        Key::Named(Named::Mouse(area, gesture)) => {
            let g = match gesture {
                Gesture::Click => "click",
                Gesture::DoubleClick => "double-click",
                Gesture::TripleClick => "triple-click",
                Gesture::MiddleClick => "middle-click",
                Gesture::RightClick => "right-click",
                Gesture::Drag => "drag",
                Gesture::Release => "release",
                Gesture::WheelUp => "wheel up",
                Gesture::WheelDown => "wheel down",
                Gesture::WheelLeft => "wheel left",
                Gesture::WheelRight => "wheel right",
            };
            let s = match area {
                Area::Text => g.to_string(),
                Area::ModeLine => format!("mode line {g}"),
                Area::MessageLine => format!("message line {g}"),
                Area::Menu => format!("mode line ≡ {g}"),
                Area::Split => format!("mode line — {g}"),
                Area::SplitPane => format!("mode line │ {g}"),
                Area::Divider => format!("divider {g}"),
                Area::Equalize => format!("mode line = {g}"),
                Area::Maximise => format!("mode line + {g}"),
                Area::Close => format!("mode line × {g}"),
                Area::Readonly => format!("mode line R {g}"),
                Area::Modified => format!("mode line * {g}"),
                Area::Name => format!("mode line name {g}"),
                Area::LeftDollar => format!("$ at the left {g}"),
                Area::RightDollar => format!("$ at the right {g}"),
                Area::ScrollMarker => format!("scroll marker {g}"),
                Area::SideMarker => format!("sideways marker {g}"),
            };
            let mut c = s.chars();
            c.next()
                .map(|f| f.to_uppercase().chain(c).collect())
                .unwrap_or_default()
        }
        Key::Named(n) => format!("{n:?}"),
        Key::Mod(m, base) => {
            let (m, base) = crate::keys::as_typed(m, base);
            let mut s = String::new();
            for (bit, p) in [
                (Mods::CTRL, "Ctrl+"),
                (Mods::ALT, "Alt+"),
                (Mods::SHIFT, "Shift+"),
            ] {
                if m.has(bit) {
                    s.push_str(p);
                }
            }
            match base {
                // Alt+X for Alt and x; Alt+Shift+X for Alt and X.
                Base::Char(c) if c.is_ascii_uppercase() && !m.has(Mods::SHIFT) => {
                    s.push_str("Shift+");
                    s.push(c);
                }
                Base::Char(c) => s.push_str(&key_label(&Key::Char(c.to_ascii_uppercase()))),
                Base::Named(n) => s.push_str(&key_label(&Key::Named(n))),
            }
            s
        }
    }
}

/// `s` as Markdown code in a table cell: enough backticks around it, and
/// `|` escaped so it doesn't end the cell.
fn code(s: &str) -> String {
    let s = s.replace('|', "\\|");
    if s.contains('`') {
        format!("`` {s} ``")
    } else {
        format!("`{s}`")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bindings::parse_notation;

    #[test]
    fn keys_are_written_as_help_writes_them() {
        let k = |s: &str| parse_notation(s);
        assert_eq!(keys_text(&[k("^["), k("`")]), "`Esc` or `` ` ``");
        assert_eq!(
            keys_text(&[k("\\177"), k("<Space>")]),
            "`Backspace` or `Space`"
        );
        assert_eq!(keys_text(&[k("wu")]), "`wu`");
        assert_eq!(keys_text(&[k("<PageUp>")]), "`Page Up`");
        assert_eq!(
            keys_text(&[k("^Y"), k("<C-S-z>")]),
            "`^Y` or `Ctrl+Shift+Z`"
        );
        assert_eq!(
            keys_text(&[k("<S-Up>"), k("<C-S-PageDown>"), k("<A-x>"), k("<A-X>")]),
            "`Shift+Up` or `Ctrl+Shift+Page Down` or `Alt+X` or `Alt+Shift+X`"
        );
        assert_eq!(
            keys_text(&[k("<A-Backspace>"), k("<C-;>"), k("<C-A-x>")]),
            "`Alt+Backspace` or `Ctrl+;` or `Ctrl+Alt+X`"
        );
        let digits: Vec<Vec<Key>> = (b'0'..=b'9').map(|c| vec![Key::Char(c as char)]).collect();
        assert_eq!(keys_text(&digits), "`0`–`9`");
        assert_eq!(keys_text(&[k("x1"), k("x2"), k("x3")]), "`x1`–`x3`");
        assert_eq!(keys_text(&[k("xm"), k("x0")]), "`xm` or `x0`");
        assert_eq!(keys_text(&[k("a"), k("b")]), "`a` or `b`");
        assert_eq!(keys_text(&[k("\\|")]), "`\\|`");
    }
}
