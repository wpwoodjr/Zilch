//! Bindings files in Markdown, which are their own help (plan section 3.6).
//!
//! A bindings file is Markdown. `{{command keys…}}` binds the keys to the
//! command, and help shows the keys in its place; `{{command keys…\|Label}}`
//! shows the label instead. Keys are in bindings-file notation, alternatives
//! separated by spaces (`\40` is the space key). A line `%mode NAME` or
//! `%mode N` sets the key map for the placeholders after it, or several
//! (`%mode control readonly`) to bind them in each; the first map named is
//! the one new buffers start in (without one, map 0). Directive lines aren't
//! shown in help, nor are comments, lines that start with `//`, which aren't
//! read either; and nothing in a fenced code block is read.
//!
//! A table row whose last cell is empty takes the description of its command
//! from `bindings/reference.md`, which lists every command that can be bound.

use crate::bindings::{
    Action, Bindings, CursorShape, Exit, KnownFn, Lookup, MapSettings, Mode, NUM_MACROS, named_key,
    parse_notation,
};
use crate::help::{drop_empty, keys_text};
use crate::keys::{Base, Gesture, Key, Named};
use std::ops::Range;
use std::sync::OnceLock;

/// The bindings files built in, by name: `--bindings NAME` picks one, and
/// Zilch starts with the first.
pub const BUILT_IN: &[(&str, &str)] = &[("default", include_str!("../../../bindings/default.md"))];

/// A built-in bindings file by name.
pub fn built_in(name: &str) -> Option<&'static str> {
    BUILT_IN.iter().find(|(n, _)| *n == name).map(|(_, s)| *s)
}

/// Every command that can be bound, with its description.
pub const REFERENCE: &str = include_str!("../../../bindings/reference.md");

/// A section of the reference: its heading, any text before its table, and
/// its rows (names that share a description, and the description).
#[derive(Debug)]
pub struct RefSection {
    pub heading: String,
    pub intro: String,
    pub rows: Vec<(Vec<String>, String)>,
}

/// The reference, read once.
pub fn reference() -> &'static [RefSection] {
    static SECTIONS: OnceLock<Vec<RefSection>> = OnceLock::new();
    SECTIONS.get_or_init(|| parse_reference(REFERENCE))
}

fn parse_reference(text: &str) -> Vec<RefSection> {
    let mut sections: Vec<RefSection> = Vec::new();
    for line in text.lines() {
        if let Some(h) = line.strip_prefix("## ") {
            sections.push(RefSection {
                heading: h.trim().to_string(),
                intro: String::new(),
                rows: Vec::new(),
            });
            continue;
        }
        let Some(section) = sections.last_mut() else {
            continue;
        };
        if let Some(row) = line.strip_prefix("| `") {
            let Some((names, desc)) = row.split_once(" | ") else {
                continue;
            };
            let names = format!("`{names}")
                .split('`')
                .map(str::trim)
                .filter(|n| !n.is_empty())
                .map(String::from)
                .collect();
            let desc = desc.trim_end().trim_end_matches('|').trim_end();
            section.rows.push((names, desc.to_string()));
        } else if !line.starts_with('|') && section.rows.is_empty() && !line.trim().is_empty() {
            if !section.intro.is_empty() {
                section.intro.push('\n');
            }
            section.intro.push_str(line);
        }
    }
    sections
}

/// Whether a row's `udk_N` or `udk_replace_N` stands for `name`, the
/// same with a digit (`udk_3`).
fn stands_for(row: &str, name: &str) -> bool {
    let Some(prefix) = row.strip_suffix('N') else {
        return false;
    };
    matches!(row, "udk_N" | "udk_replace_N")
        && name
            .strip_prefix(prefix)
            .is_some_and(|d| d.len() == 1 && d.as_bytes()[0].is_ascii_digit())
}

/// A command's description in the reference.
pub fn description(name: &str) -> Option<String> {
    // `select_` with a movement: the movement's, extending the selection.
    if let Some(cmd) = crate::commands::selecting(name) {
        return description(cmd.name).map(|d| format!("{d} Extends the selection."));
    }
    reference()
        .iter()
        .flat_map(|s| &s.rows)
        .find(|(names, _)| names.iter().any(|n| n == name))
        .map(|(_, d)| d.clone())
}

/// A placeholder in a bindings file.
#[derive(Debug)]
struct Row {
    /// Line number, from 0.
    line: usize,
    /// Byte range of the placeholder in its line.
    range: Range<usize>,
    name: String,
    label: Option<String>,
    /// The sequences bound that still are at the end: those not bound again
    /// later, nor cut off by a longer binding.
    live: Vec<Vec<Key>>,
    /// Whether the placeholder named a command and bound keys.
    ok: bool,
    /// In a `%when` section, whose rows take keys bound before without an
    /// error: that's what they're for.
    in_when: bool,
}

/// A bindings file as loaded: its text, its placeholders and its errors.
#[derive(Debug)]
pub struct BindingsFile {
    pub file: String,
    source: String,
    rows: Vec<Row>,
    /// Lines that aren't shown in help (directives and comments), from 0.
    hidden: Vec<usize>,
    pub errors: Vec<String>,
    /// The keys that type a button's click, where some do (`Alt+Z` the
    /// `≡`'s): help writes its rows' keys with them.
    typed_clicks: Vec<(Key, Vec<Key>)>,
}

/// Loads a bindings file in Markdown into fresh bindings: nothing else is
/// bound. Errors are also put in the bindings' warnings.
pub fn load(file: &str, source: &str, known: KnownFn) -> (Bindings, BindingsFile) {
    load_with(file, source, known, &[])
}

/// `load`, with the options that are on: a `%when NAME` section counts only
/// if NAME is one of them, and help leaves it out otherwise.
pub fn load_with(
    file: &str,
    source: &str,
    known: KnownFn,
    options: &[String],
) -> (Bindings, BindingsFile) {
    let mut b = Bindings::default();
    let mut errors = Vec::new();
    let mut rows = Vec::new();
    let mut hidden = Vec::new();
    let mut modes = vec![Mode::Control];
    let mut first_mode = None;
    let mut fence: Option<&str> = None;
    // In a `%when` section: whether its option is on, and the modes it
    // began in, which it ends in too, whatever it says inside.
    let mut when: Option<(bool, Vec<Mode>)> = None;
    // Each placeholder that bound keys, once for each map: its row, the map,
    // whether there were several, the action, and the sequences with
    // whether each came from a range.
    type Bound = (usize, Mode, bool, Action, Vec<(Vec<Key>, bool)>);
    let mut bound: Vec<Bound> = Vec::new();
    for (i, line) in source.lines().enumerate() {
        let mut error = |msg: String| errors.push(format!("{file}:{}: {msg}", i + 1));
        let directive = line.strip_prefix("%when");
        if fence.is_none()
            && let Some(arg) = directive.filter(|a| a.is_empty() || a.starts_with([' ', '\t']))
        {
            hidden.push(i);
            let name = arg.trim();
            match (name.is_empty(), when.take()) {
                (true, Some((_, began))) => modes = began,
                (true, None) => error("%when ends only a %when NAME".into()),
                (false, Some(w)) => {
                    when = Some(w);
                    error("%when NAME inside another: end that with %when first".into());
                }
                (false, None) => when = Some((options.iter().any(|o| o == name), modes.clone())),
            }
            continue;
        }
        if when.as_ref().is_some_and(|(on, _)| !on) {
            hidden.push(i);
            continue;
        }
        let trimmed = line.trim_start();
        let marker = if trimmed.starts_with("```") {
            Some("```")
        } else if trimmed.starts_with("~~~") {
            Some("~~~")
        } else {
            None
        };
        match (fence, marker) {
            (Some(f), Some(m)) if f == m => {
                fence = None;
                continue;
            }
            (Some(_), _) => continue,
            (None, Some(m)) => {
                fence = Some(m);
                continue;
            }
            (None, None) => {}
        }
        if line.starts_with("//") {
            hidden.push(i);
            continue;
        }
        if let Some(directive) = line.strip_prefix('%') {
            hidden.push(i);
            let (name, arg) = directive.split_once([' ', '\t']).unwrap_or((directive, ""));
            match name {
                "mode" => {
                    let mut named = Vec::new();
                    for word in arg.split_whitespace() {
                        match b.mode_named(word) {
                            Some(m) if !named.contains(&m) => named.push(m),
                            Some(_) => {}
                            None => error(format!("unknown mode: {word}")),
                        }
                    }
                    if arg.trim().is_empty() {
                        error("%mode needs a mode".into());
                    }
                    if let Some(&m) = named.first() {
                        first_mode.get_or_insert(m);
                        modes = named;
                    }
                }
                // `%menu KEYS NAME`: what a menu calls keys that begin
                // longer sequences.
                "menu" => {
                    let (keys, name) = arg.trim().split_once([' ', '\t']).unwrap_or((arg, ""));
                    let parsed = parse_notation(keys);
                    if let Some(bad) = unknown_key_name(keys) {
                        error(format!("unknown key <{bad}> in %menu"));
                    } else if parsed.is_empty() || name.trim().is_empty() {
                        error("%menu needs keys and a name: %menu <A-x> Macros".into());
                    } else {
                        b.menu_places.push((parsed.clone(), b.log.len()));
                        b.menu_names.push((parsed, name.trim().to_string()));
                    }
                }
                // `%click KEY CLICK`: the key is that click, on the current
                // pane's button.
                "click" => {
                    let parsed = parse_notation(arg.trim());
                    let click = |k: &Key| matches!(k, Key::Named(Named::Mouse(a, Gesture::Click)) if a.is_button());
                    if let Some(bad) = unknown_key_name(arg) {
                        error(format!("unknown key <{bad}> in %click"));
                    } else if let [key, c] = parsed[..]
                        && click(&c)
                        && !key.is_mouse()
                    {
                        b.key_clicks.push((key, c));
                    } else {
                        error("%click needs a key and a button's click: %click <C-A-s> <ModifiedClick>".into());
                    }
                }
                "define" => match define(&b, arg) {
                    Ok((mode, settings)) => b.defined.push((mode, settings)),
                    Err(msg) => error(msg),
                },
                _ => error(format!("unknown directive: %{name}")),
            }
            continue;
        }
        for (range, inner) in placeholders(line) {
            let (spec, label) = match inner.split_once("\\|") {
                Some((s, l)) => (s, Some(l.trim().to_string())),
                None => (inner, None),
            };
            let spec = spec.trim();
            let (name, keys) = spec.split_once([' ', '\t']).unwrap_or((spec, ""));
            let keys = keys.trim();
            let mut row = Row {
                line: i,
                range,
                name: name.to_string(),
                label,
                live: Vec::new(),
                ok: false,
                in_when: when.is_some(),
            };
            // `{{macro KEYS = KEYS TYPED}}`: a keyboard macro, which has no
            // description in the reference, so its row needs its own.
            let (keys, action) = if name == "macro" {
                let Some((trigger, body)) = keys.split_once(" = ") else {
                    error("a macro is written {{macro KEYS = KEYS TYPED}}".into());
                    rows.push(row);
                    continue;
                };
                if let Some(bad) = unknown_key_name(body) {
                    error(format!("unknown key <{bad}> in a macro"));
                    rows.push(row);
                    continue;
                }
                if last_cell_empty(line) {
                    error("a macro's row needs a description".into());
                }
                let body = parse_notation(body);
                // Rows typing the same keys share a macro, so they're one
                // command, with each other's keys (in a menu, `F3`).
                let same = b.macros.iter().find(|(_, keys)| **keys == body);
                let free = same
                    .map(|(&n, _)| n)
                    .or_else(|| (0..NUM_MACROS).rev().find(|n| !b.macros.contains_key(n)));
                let action = match (body.is_empty(), free) {
                    (true, _) => {
                        error("a macro needs keys to type".into());
                        None
                    }
                    (false, None) => {
                        error("too many macros".into());
                        None
                    }
                    (false, Some(n)) => {
                        b.macros.insert(n, body);
                        Some(Action::Macro(n))
                    }
                };
                if action.is_none() {
                    rows.push(row);
                    continue;
                }
                (trigger.trim(), action)
            } else {
                (keys, Bindings::action_named(name, known))
            };
            match (&action, keys.is_empty()) {
                (None, _) => error(format!("unknown command: {name}")),
                (Some(_), true) => error(format!("no keys for {name}")),
                (Some(_), false) if unknown_key_name(keys).is_some() => {
                    let bad = unknown_key_name(keys).unwrap_or_default();
                    error(format!("unknown key <{bad}> for {name}"));
                }
                (Some(action), false) => {
                    for &mode in &modes {
                        let seqs = b.bind_written(mode, keys, action);
                        bound.push((rows.len(), mode, modes.len() > 1, action.clone(), seqs));
                    }
                    if action.is_from_key() && bound.last().is_some_and(|b| b.4.is_empty()) {
                        error(format!("{name} needs keys that end in a digit"));
                    }
                    row.ok = true;
                }
            }
            rows.push(row);
        }
    }
    if when.is_some() {
        errors.push(format!("{file}: a %when NAME has no %when to end it"));
    }
    // Commands that use an event's data are for that event's keys.
    for (r, _, _, action, seqs) in &bound {
        let Action::Command(name) = action else {
            continue;
        };
        let Some(needs) = needs_event(name) else {
            continue;
        };
        for (seq, _) in seqs {
            let named = match seq.as_slice() {
                [Key::Named(n)] | [Key::Mod(_, Base::Named(n))] => Some(*n),
                _ => None,
            };
            let fits = matches!(
                (needs, named),
                (Needs::Paste, Some(Named::Paste)) | (Needs::Mouse, Some(Named::Mouse(..)))
            );
            if !fits {
                let what = match needs {
                    Needs::Paste => "a paste (`<Paste>`)",
                    Needs::Mouse => "the mouse's events (`<Click>`)",
                };
                let msg = format!(
                    "{file}:{}: {name} is only for {what}, not {}",
                    rows[*r].line + 1,
                    keys_text(std::slice::from_ref(seq))
                );
                if !errors.contains(&msg) {
                    errors.push(msg);
                }
            }
        }
    }
    // A key bound twice: the later binding wins, and the earlier row loses
    // that key. A key that begins a longer binding is never reached. Both
    // are errors, except for a key from a range: "every key types itself,
    // but these do something else" is how the original's files were written.
    let mut live_modes: Vec<Mode> = Vec::new();
    // (A letter there is either case, as it is bound.)
    let fold = |seq: &[Key]| -> Vec<Key> {
        let lower = |k: &Key| match k {
            Key::Char(c) => Key::Char(c.to_ascii_lowercase()),
            k => *k,
        };
        seq.iter().map(lower).collect()
    };
    let taken: Vec<(Mode, Vec<Key>)> = bound
        .iter()
        .filter(|(r, ..)| rows[*r].in_when)
        .flat_map(|(_, mode, _, _, seqs)| seqs.iter().map(|(seq, _)| (*mode, fold(seq))))
        .collect();
    for (r, mode, several, action, seqs) in bound {
        for (seq, ranged) in seqs {
            let by_when = !rows[r].in_when && taken.contains(&(mode, fold(&seq)));
            match b.lookup(mode, &seq) {
                // A key written twice in one row is shown once.
                Lookup::Found(a) if Some(a) == action.for_keys(&seq).as_ref() => {
                    if !live_modes.contains(&mode) {
                        live_modes.push(mode);
                    }
                    if !rows[r].live.contains(&seq) {
                        rows[r].live.push(seq);
                    }
                }
                _ if ranged || by_when => {}
                found => {
                    let why = match found {
                        Lookup::Found(Action::Macro(_)) => "is bound again to a macro".into(),
                        Lookup::Found(other) => format!("is bound again to {}", other.name()),
                        _ => "begins a longer key sequence, so it's never reached".into(),
                    };
                    let map = if several {
                        format!(" in {}", mode.name())
                    } else {
                        String::new()
                    };
                    errors.push(format!(
                        "{file}:{}: {} for {}{map} {why}",
                        rows[r].line + 1,
                        keys_text(std::slice::from_ref(&seq)),
                        rows[r].name
                    ));
                }
            }
        }
    }
    // Prompts come whatever the file binds (even exit can ask a question);
    // query replace and the calculator only from their own commands.
    let binds = |name: &str| rows.iter().any(|r| r.name == name && !r.live.is_empty());
    let needs = [
        (
            Mode::Prompt,
            None,
            "prompts (`%mode prompt`): Zilch couldn't ask a question",
        ),
        (
            Mode::Running,
            None,
            "stopping what's running (`%mode running`): a long repeat or macro couldn't be interrupted",
        ),
        (
            Mode::Calc,
            Some("enter_calc_mode"),
            "the calculator (`%mode calc`), which enter_calc_mode starts: it couldn't be left",
        ),
    ];
    for (mode, starter, what) in needs {
        if !live_modes.contains(&mode) && starter.is_none_or(binds) {
            errors.push(format!("{file}: no keys for {what}"));
        }
    }
    // New buffers start in the first map named; Zilch enters prompts, query
    // replace and the calculator by itself.
    match first_mode {
        Some(m @ (Mode::Prompt | Mode::Calc | Mode::Running)) => errors.push(format!(
            "{file}: the first `%mode` is the map buffers start in, so it can't be {}",
            m.name()
        )),
        Some(m) => b.start = m,
        None => {}
    }
    b.warnings = errors.clone();
    let mut typed_clicks: Vec<(Key, Vec<Key>)> = Vec::new();
    for r in &rows {
        for &k in r.live.iter().filter_map(|l| l.first()) {
            if k.is_mouse()
                && !typed_clicks.iter().any(|(c, _)| *c == k)
                && let Some(keys) = b.keys_for_click(k)
            {
                typed_clicks.push((k, keys));
            }
        }
    }
    let f = BindingsFile {
        file: file.to_string(),
        source: source.to_string(),
        rows,
        hidden,
        errors,
        typed_clicks,
    };
    (b, f)
}

/// A `%define N NAME SETTING…` line: map N's name and settings. Settings
/// not given are plain ones, not the map's built-in ones, so a line says
/// all there is about its map.
fn define(b: &Bindings, arg: &str) -> Result<(Mode, MapSettings), String> {
    let mut words = arg.split_whitespace();
    let (Some(n), Some(name)) = (words.next(), words.next()) else {
        return Err("%define needs a map's number and its name".into());
    };
    let mode = n
        .parse::<u8>()
        .ok()
        .and_then(Mode::number)
        .ok_or_else(|| format!("%define: no map {n} (0 to 10)"))?;
    if b.defined.iter().any(|(m, _)| *m == mode) {
        return Err(format!("map {n} is defined twice"));
    }
    match mode {
        Mode::User(_) => {
            let fine = name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
            if !fine || name.parse::<u8>().is_ok() {
                return Err(format!("%define: {name} can't be a map's name"));
            }
            if b.mode_named(name).is_some() {
                return Err(format!("%define: {name} is another map's name"));
            }
        }
        _ if !name.eq_ignore_ascii_case(&mode.name()) => {
            return Err(format!("map {n} is called {}, not {name}", mode.name()));
        }
        _ => {}
    }
    let mut s = MapSettings::plain(mode);
    s.name = name.to_string();
    for word in words {
        // New: but its cursor (the user's, 2026-12-26: a question's answer
        // is edited as text is).
        if mode.is_fixed() && !word.starts_with("cursor=") {
            return Err(format!(
                "{name} takes no settings but cursor=: Zilch enters it by itself"
            ));
        }
        let (key, value) = word.split_once('=').unwrap_or((word, ""));
        let bad = || format!("%define: unknown setting {word}");
        match (key, value) {
            ("nowrite", "") => s.nowrite = true,
            ("write", "") => s.nowrite = false,
            // What they show can't be changed.
            ("views", "") => (s.views, s.nowrite) = (true, true),
            ("indicator", v) if word.contains('=') => s.indicator = v.to_string(),
            ("insert", "split") => s.split = true,
            ("insert", "nosplit") => s.split = false,
            ("line", "tint") => s.line_tint = true,
            ("line", "plain") => s.line_tint = false,
            ("cursor", "default") => s.cursor = CursorShape::Default,
            ("cursor", "block") => s.cursor = CursorShape::Block,
            ("cursor", "bar") => s.cursor = CursorShape::Bar,
            ("cursor", "underline") => s.cursor = CursorShape::Underline,
            ("cursor", "blinking-block") => s.cursor = CursorShape::BlinkingBlock,
            ("cursor", "blinking-bar") => s.cursor = CursorShape::BlinkingBar,
            ("cursor", "blinking-underline") => s.cursor = CursorShape::BlinkingUnderline,
            (what @ ("alt" | "ctrl"), _) => {
                return Err(format!(
                    "%define: {what}= is no more: a menu, `%menu`, has the commands instead"
                ));
            }
            ("menu", "") if !word.contains('=') => s.menu = true,
            ("menu", _) => {
                return Err("%define: menu takes no time: menus open at once".into());
            }
            ("exit", "previous") => s.exit = Exit::Previous,
            ("exit", to) if !to.is_empty() => {
                let target = (to.eq_ignore_ascii_case(name))
                    .then_some(mode)
                    .or_else(|| b.mode_named(to))
                    .ok_or_else(|| format!("%define: exit to an unknown map: {to}"))?;
                if target.is_fixed() || target == mode {
                    return Err(format!("%define: can't exit to {to}"));
                }
                s.exit = Exit::To(target);
            }
            _ => return Err(bad()),
        }
    }
    Ok((mode, s))
}

#[derive(Clone, Copy)]
enum Needs {
    Paste,
    Mouse,
}

/// Which event a command needs, for the data it uses.
fn needs_event(name: &str) -> Option<Needs> {
    match name {
        "paste" | "pr_paste" => Some(Needs::Paste),
        "move_to_pointer"
        | "move_mode_line"
        | "move_divider"
        | "delete_window_at_pointer"
        | "switch_to_window_at_pointer"
        | "scroll_up_at_pointer"
        | "scroll_down_at_pointer"
        | "scroll_left_at_pointer"
        | "scroll_right_at_pointer"
        | "select_to_pointer"
        | "select_word"
        | "select_line" => Some(Needs::Mouse),
        _ => None,
    }
}

/// The placeholders in a line: their byte ranges and what's inside.
fn placeholders(line: &str) -> Vec<(Range<usize>, &str)> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(start) = line[from..].find("{{").map(|s| s + from) {
        let Some(len) = line[start + 2..].find("}}") else {
            break;
        };
        let end = start + 2 + len + 2;
        out.push((start..end, &line[start + 2..end - 2]));
        from = end;
    }
    out
}

/// The first `<Name>` in keys that isn't a key's name, if any.
fn unknown_key_name(keys: &str) -> Option<String> {
    let chars = keys.char_indices();
    let mut escaped = false;
    for (i, c) in chars {
        if escaped {
            escaped = false;
            continue;
        }
        match c {
            '\\' => escaped = true,
            '<' => {
                let rest = &keys[i + 1..];
                if let Some(close) = rest.find('>') {
                    let name = &rest[..close];
                    if !name.is_empty()
                        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                        && named_key(rest).is_none()
                    {
                        return Some(name.to_string());
                    }
                }
            }
            _ => {}
        }
    }
    None
}

impl BindingsFile {
    /// Help: any errors, then the file with its keys and descriptions filled
    /// in, then the commands it doesn't bind.
    pub fn help_markdown(&self) -> String {
        let mut out = String::new();
        if !self.errors.is_empty() {
            out.push_str("## Errors\n\n");
            out.push_str(&format!("In the bindings file `{}`:\n\n", self.file));
            for e in &self.errors {
                out.push_str(&format!("- {}\n", escape(e)));
            }
            out.push('\n');
        }
        out.push_str(&self.text());
        out.push_str(&self.unbound());
        out
    }

    /// Sequences as they're typed: one that begins with a button's click
    /// begins with the keys for it, where some type it (`Alt+Z e u`).
    fn typed(&self, live: &[Vec<Key>]) -> Vec<Vec<Key>> {
        let typed = |keys: &Vec<Key>| {
            let first = keys.first()?;
            let (_, by) = self.typed_clicks.iter().find(|(c, _)| c == first)?;
            Some([by.as_slice(), &keys[1..]].concat())
        };
        live.iter()
            .map(|k| typed(k).unwrap_or_else(|| k.clone()))
            .collect()
    }

    /// The row binding `keys` to a command, as it can have several.
    fn row_for(&self, name: &str, keys: &[Key]) -> Option<&Row> {
        let folded = |k: &[Key]| k.iter().map(|k| k.folded()).collect::<Vec<_>>();
        let keys = folded(keys);
        self.rows.iter().find(|r| {
            // A macro's row for a macro only: `previous_screen` on Shift+Space
            // was given the description of the macro on it in another mode.
            let macro_row = r.name == "macro" && name.starts_with("macro_");
            (r.name == name || macro_row || stands_for(&r.name, name))
                && r.live.iter().any(|l| folded(l) == keys)
        })
    }

    /// What a command's row says it does, or the reference where the row
    /// leaves that to it, without Markdown's markup.
    pub fn describe(&self, name: &str, keys: &[Key]) -> Option<String> {
        let row = self.row_for(name, keys)?;
        let line = self.source.lines().nth(row.line)?;
        let text = if last_cell_empty(line) {
            description(name).or_else(|| description(&row.name))?
        } else {
            let cells = line.trim().strip_suffix('|')?;
            cells[cells.rfind('|')? + 1..].trim().to_string()
        };
        Some(text.replace(['\\', '`'], ""))
    }

    /// The heading its row is under.
    pub fn heading(&self, name: &str, keys: &[Key]) -> Option<&str> {
        let line = self.row_for(name, keys)?.line;
        let above = self.source.lines().take(line);
        let heading = above.filter_map(|l| l.strip_prefix("## ")).last()?;
        Some(heading.trim())
    }

    /// The file as help shows it.
    fn text(&self) -> String {
        let mut lines = Vec::new();
        'line: for (i, line) in self.source.lines().enumerate() {
            if self.hidden.contains(&i) {
                continue;
            }
            let rows: Vec<&Row> = self.rows.iter().filter(|r| r.line == i).collect();
            let mut out = String::new();
            let mut at = 0;
            for r in &rows {
                if r.live.is_empty() {
                    continue 'line;
                }
                out.push_str(&line[at..r.range.start]);
                match &r.label {
                    Some(l) => out.push_str(l),
                    None => out.push_str(&keys_text(&self.typed(&r.live))),
                }
                at = r.range.end;
            }
            out.push_str(&line[at..]);
            let names: Vec<&str> = rows.iter().map(|r| r.name.as_str()).collect();
            if let Some(filled) = fill_description(&out, &names) {
                out = filled;
            }
            // In a menu, `buffer` for one with no file.
            lines.push(out.replace("{file}", "file"));
        }
        drop_empty(lines)
    }

    /// The commands with no key, under the reference's headings.
    fn unbound(&self) -> String {
        let bound: Vec<&str> = self
            .rows
            .iter()
            .filter(|r| r.ok && !r.live.is_empty())
            .map(|r| r.name.as_str())
            .collect();
        let mut out = String::new();
        for s in reference() {
            let rows: Vec<String> = s
                .rows
                .iter()
                .filter_map(|(names, desc)| {
                    let names: Vec<String> = names
                        .iter()
                        .filter(|n| !bound.contains(&n.as_str()))
                        .map(|n| format!("`{n}`"))
                        .collect();
                    (!names.is_empty()).then(|| format!("| {} | {desc} |", names.join(" ")))
                })
                .collect();
            if rows.is_empty() {
                continue;
            }
            out.push_str(&format!("\n### {}\n\n", s.heading));
            if !s.intro.is_empty() {
                out.push_str(&s.intro);
                out.push_str("\n\n");
            }
            out.push_str("| Command | Description |\n|---|---|\n");
            for r in rows {
                out.push_str(&r);
                out.push('\n');
            }
        }
        if out.is_empty() {
            return out;
        }
        format!(
            "\n## Unbound commands\n\nNo key does these. To give one a key, bind it in a bindings file by the name shown (see `bindings/README.md`).\n{out}"
        )
    }
}

/// A table row with an empty last cell, given the description its commands
/// share in the reference (several commands share one there, such as
/// `udk_1` to `udk_9`). Commands with different descriptions leave it empty.
fn fill_description(row: &str, names: &[&str]) -> Option<String> {
    let t = row.trim_end();
    let body = t.strip_suffix('|')?;
    let cut = body.rfind('|')?;
    if !t.trim_start().starts_with('|') || !body[cut + 1..].trim().is_empty() || cut == 0 {
        return None;
    }
    // The `|` before the last cell mustn't be an escaped one.
    if body[..cut].ends_with('\\') {
        return None;
    }
    let (first, rest) = names.split_first()?;
    let desc = description(first)?;
    if rest.iter().any(|n| description(n).as_ref() != Some(&desc)) {
        return None;
    }
    Some(format!("{}| {desc} |", &body[..cut]))
}

/// Whether a line is a table row whose last cell is empty.
fn last_cell_empty(line: &str) -> bool {
    let t = line.trim();
    let Some(body) = t.strip_suffix('|') else {
        return false;
    };
    match body.rfind('|') {
        Some(cut) if t.starts_with('|') && cut > 0 => {
            !body[..cut].ends_with('\\') && body[cut + 1..].trim().is_empty()
        }
        _ => false,
    }
}

/// Text with nothing in it taken as Markdown.
fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_punctuation() {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::COMMANDS;
    use std::collections::HashMap;

    #[test]
    fn the_reference_lists_every_command_once() {
        let mut want: Vec<String> = COMMANDS.iter().map(|c| c.name.to_string()).collect();
        // udk_N and udk_replace_N stand for 1 to 9.
        want.extend(["udk_0", "udk_N", "udk_replace_0", "udk_replace_N"].map(String::from));
        want.extend((0..10).map(|n| format!("mode_{n}")));
        want.push("mode_10".to_string());
        // The pattern `select_` with a movement, in one row.
        want.push("select_".to_string());
        let mut count: HashMap<&str, usize> = HashMap::new();
        for s in reference() {
            assert!(!s.rows.is_empty(), "{} has no rows", s.heading);
            for (names, desc) in &s.rows {
                assert!(!desc.is_empty(), "{names:?} has no description");
                for n in names {
                    *count.entry(n).or_default() += 1;
                }
            }
        }
        let missing: Vec<&String> = want
            .iter()
            .filter(|n| !count.contains_key(n.as_str()))
            .collect();
        let extra: Vec<&&str> = count
            .keys()
            .filter(|n| !want.iter().any(|w| w == **n))
            .collect();
        let twice: Vec<(&&str, &usize)> = count.iter().filter(|(_, c)| **c > 1).collect();
        assert!(missing.is_empty(), "not in the reference: {missing:?}");
        assert!(extra.is_empty(), "not commands: {extra:?}");
        assert!(twice.is_empty(), "listed twice: {twice:?}");
    }

    fn known(name: &str) -> bool {
        crate::commands::known(name)
    }

    #[test]
    fn the_built_in_sets_load_without_errors() {
        for (name, source) in BUILT_IN {
            let (_, f) = load(name, source, &known);
            assert!(f.errors.is_empty(), "{name}: {:#?}", f.errors);
        }
    }

    #[test]
    fn macros_need_a_description_and_both_halves() {
        let source = "%mode prompt\n{{exit_prompt_mode ^M}}\n%mode control\n\
            | {{macro <F1> = \\\\^M}} | |\n\
            | {{macro <F2>}} | Two. |\n\
            | {{macro <F3> = }} | Three. |\n\
            | {{macro <F4> = <Nowhere>}} | Four. |\n\
            | {{macro <F5> = ab}} | Five. |\n";
        let (b, f) = load("m.md", source, &known);
        let errors = f.errors.join("\n");
        for e in [
            "m.md:4: a macro's row needs a description",
            "m.md:5: a macro is written {{macro KEYS = KEYS TYPED}}",
            "m.md:6: a macro is written",
            "m.md:7: unknown key <Nowhere> in a macro",
        ] {
            assert!(errors.contains(e), "{e}\nnot in\n{errors}");
        }
        let f5 = [Key::Named(crate::keys::Named::F(5))];
        let Lookup::Found(Action::Macro(n)) = b.lookup(Mode::Control, &f5) else {
            panic!("F5 isn't a macro");
        };
        assert_eq!(b.macros[n], [Key::Char('a'), Key::Char('b')]);
    }

    #[test]
    fn placeholders_and_key_names_are_found() {
        let line = "| {{a b}} | {{c d\\|Label}} |";
        let found: Vec<&str> = placeholders(line).into_iter().map(|(_, s)| s).collect();
        assert_eq!(found, ["a b", "c d\\|Label"]);
        assert_eq!(unknown_key_name("<Up> <F5> \\<x> a<b"), None);
        assert_eq!(unknown_key_name("j <Escape>"), Some("Escape".into()));
    }

    #[test]
    fn empty_descriptions_are_filled_in() {
        assert_eq!(
            fill_description("| `j` |  |", &["next_line"]).as_deref(),
            Some("| `j` | Down a line, to its start, past the rows a wrapped line goes on over. |")
        );
        assert_eq!(fill_description("| `j` | Mine. |", &["next_line"]), None);
        assert_eq!(fill_description("Not a row", &["next_line"]), None);
        // Commands that share a description, and ones that don't.
        assert_eq!(
            fill_description("| `x1` `x2` | |", &["mode_3", "mode_6"]).as_deref(),
            Some(
                "| `x1` `x2` | Nothing: prompts and the calculator start only from their own commands. |"
            )
        );
        assert_eq!(
            fill_description("| `<` `>` | |", &["set_mark1", "set_mark2"]),
            None
        );
    }
}
