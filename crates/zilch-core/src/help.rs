//! Help (`?`): the bindings file loaded, with its keys and
//! descriptions filled in (`md_bindings`). Here: how keys are written in it.

use crate::bindings::{Action, Lookup, Mode};
use crate::editor::Editor;
use crate::keys::{Area, Base, Gesture, Key, Mods, Named};

/// New: a key the bindings use by itself in a mode, and what for: for the
/// key test, which says whether a key that doesn't work on a terminal has
/// another that does the same there (the user's, 2026-12-29).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyUse {
    pub key: Key,
    /// The mode's name, as `%mode` has it.
    pub mode: String,
    /// What it does, the same for keys that do the same: the command's
    /// name, or the keys a macro or a `%click` key stands for, as clicks.
    pub does: String,
    /// What it does, in a few words.
    pub text: String,
}

/// Commands that take every key there is, or say why one does nothing.
const EVERY_KEY: [&str; 4] = [
    "in_self_insert",
    "pr_self_insert",
    "say_readonly",
    "say_control_mode",
];

/// Whether a key is typed on the keyboard: not the mouse, nor an event
/// (but focus, which is reported much as keys are), nor Esc, which begins
/// other keys.
fn is_typed(key: Key) -> bool {
    match key {
        Key::Char(c) => c != '\x1b',
        Key::Named(Named::FocusGained | Named::FocusLost) => true,
        Key::Named(n) => !n.is_event() && !matches!(n, Named::Mouse(..)),
        Key::Mod(_, Base::Named(n)) => !matches!(n, Named::Mouse(..)),
        Key::Mod(..) => true,
    }
}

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
            let plain = matches!(key, Key::Char(c) if !c.is_control());
            if is_typed(key) && !plain && !out.iter().any(|(k, _)| *k == key) {
                out.push((key, text));
            }
        };
        // Keys as bound: `<A-x>` is typed as Alt+X, and `<A-X>`, which
        // matches only the capital, as Alt+Shift+X.
        for (mode, keys, action) in &b.log {
            let name = action.name();
            // say_control_mode's are all plain characters.
            if ["in_self_insert", "pr_self_insert", "say_readonly"].contains(&name.as_str())
                || b.lookup(*mode, keys) != Lookup::Found(action)
            {
                continue;
            }
            let text = self.said_briefly(&name, keys);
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
            add(key, self.click_said(click));
        }
        out
    }

    /// What a command bound to `keys` does, in a few words: "Select: back
    /// a word" for a `select_` one, whose description is the movement's.
    fn said_briefly(&self, name: &str, keys: &[Key]) -> String {
        let file = self.bindings_file.as_ref();
        let text = file.and_then(|f| f.describe(name, keys));
        let text = text
            .unwrap_or_else(|| name.to_string())
            .replace("{file}", "file");
        let text = crate::menu::first_sentence(&text);
        let text = text.split(" (").next().unwrap_or_default().to_string();
        match name.starts_with("select_") && !text.starts_with("Select") {
            true => {
                let mut chars = text.chars();
                let first = chars.next().map(|c| c.to_lowercase().collect::<String>());
                format!("Select: {}{}", first.unwrap_or_default(), chars.as_str())
            }
            false => text,
        }
    }

    /// What a `%click` key does: "Opens a menu: Zilch".
    fn click_said(&self, click: Key) -> String {
        let menu = self.bindings.menu_name(&[click]);
        let menu = menu.map(|name| name.replace("{file}", "file").replace("{window}", "window"));
        format!("Opens a menu: {}", menu.unwrap_or_default())
    }

    /// New: each key the bindings use by itself, in each mode, and what for,
    /// for the key test: plain characters too, which always arrive, as
    /// another key may stand for one (`z` in control mode opens the Zilch
    /// menu, as `Alt+Z` does). Keys that begin longer ones (a menu's) do
    /// that. A `%click` key, in every mode the click opens something in.
    pub fn key_uses(&self) -> Vec<KeyUse> {
        let b = &self.bindings;
        let mut modes: Vec<Mode> = Vec::new();
        let mut out: Vec<KeyUse> = Vec::new();
        let mode_name = |mode: Mode| {
            let name = b.settings(mode).name;
            if name.is_empty() { mode.name() } else { name }
        };
        for (mode, keys, action) in &b.log {
            if !modes.contains(mode) {
                modes.push(*mode);
            }
            let name = action.name();
            let Some(&key) = keys.first() else {
                continue;
            };
            if EVERY_KEY.contains(&name.as_str())
                || !is_typed(key)
                || b.lookup(*mode, keys) != Lookup::Found(action)
            {
                continue;
            }
            let (does, text) = match keys.len() {
                // A key that's a click either way up is that click, as
                // Alt+Shift+Z is Alt+Z's.
                _ if b.click_for(key).is_some() => continue,
                1 => (self.does(*mode, action, 0), self.said_briefly(&name, keys)),
                _ => {
                    let menu = b.menu_name(&[key]).map(String::from);
                    let text = menu.unwrap_or_else(|| "Begins longer ones".into());
                    (format!("begins {}", key_label(&key)), text)
                }
            };
            let used = KeyUse {
                key,
                mode: mode_name(*mode),
                does,
                text,
            };
            if !out.contains(&used) {
                out.push(used);
            }
        }
        // `%click` keys, and those bound that are one either way up.
        let mut clicks: Vec<(Key, Key)> = b.key_clicks.clone();
        for (_, keys, _) in &b.log {
            if let [key] = keys.as_slice()
                && let Some(click) = b.click_for(*key)
                && !clicks.contains(&(*key, click))
            {
                clicks.push((*key, click));
            }
        }
        for (key, click) in clicks {
            for &mode in &modes {
                let used = KeyUse {
                    key,
                    mode: mode_name(mode),
                    does: format!("keys {}", sequence(&[click])),
                    text: self.click_said(click),
                };
                if b.lookup(mode, &[click]) != Lookup::Unbound && !out.contains(&used) {
                    out.push(used);
                }
            }
        }
        out
    }

    /// What `action` does in `mode`, the same for actions that do the same:
    /// a macro is the keys it runs, as clicks, or if it's one key that's
    /// bound, what that does.
    fn does(&self, mode: Mode, action: &Action, depth: usize) -> String {
        let b = &self.bindings;
        let Action::Macro(n) = action else {
            return action.name();
        };
        let body: Vec<Key> = b.macros.get(n).cloned().unwrap_or_default();
        let body: Vec<Key> = body.iter().map(|&k| b.click_for(k).unwrap_or(k)).collect();
        if let [one] = body.as_slice()
            && depth < 3
            && let Lookup::Found(a) = b.lookup(mode, &[*one])
        {
            return self.does(mode, a, depth + 1);
        }
        format!("keys {}", sequence(&body))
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
