//! Key bindings: key maps, and the notation keys are written in (plan
//! section 3.6). The files themselves are Markdown, read by `md_bindings`.
//!
//! The notation is the original's (`WOOD/MAKEBIND.RAT`, `esc` and `bindit`):
//!
//! * `^X` is a control key; `\ooo` is an octal character code; `\c` is the
//!   character `c` literally (needed for space, `#`, `-`, `^` and `\`).
//! * Letters match either case, unless escaped (`\a` matches only `a`).
//! * `a-z` binds a range of keys, one binding per key.
//! * Key maps are numbered as in the original (`BIND.SYM`): 0 control, 1
//!   insert, 2 overstrike, 3 prompt, 4 change, 6 calc, and 7-9 free. New: 5
//!   (the original's sequence editor) is readonly. `mode_N` switches to
//!   map N.
//!
//! New: named keys in angle brackets, such as `<Up>`, `<F1>` and `<C-S-z>`.
//! `<A-x>` matches either case, as a letter does; `<A-X>` only the capital.

use crate::keys::{Base, Key, Mods, char_key_name};
use std::collections::{BTreeMap, HashMap};

pub const NUM_MACROS: u8 = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    Control,
    Insert,
    Overstrike,
    Prompt,
    Change,
    Calc,
    /// New: map 5, for looking without changing (the original's was the
    /// sequence editor, never written).
    ReadOnly,
    /// The key maps with no name: `%mode 7` to `%mode 9`.
    User(u8),
    /// New: keys that act the moment they arrive while something is running
    /// (a repeat, a macro, type-ahead, a shell command), ahead of the keys
    /// waiting: the interrupt key. Map 10; `mode_10` can't switch to it.
    Running,
}

impl Mode {
    pub fn from_name(name: &str) -> Option<Mode> {
        Some(match name.to_ascii_lowercase().as_str() {
            "control" => Mode::Control,
            "insert" => Mode::Insert,
            "overstrike" => Mode::Overstrike,
            "prompt" => Mode::Prompt,
            "change" => Mode::Change,
            "calc" => Mode::Calc,
            "readonly" => Mode::ReadOnly,
            "running" => Mode::Running,
            n => return n.parse::<u8>().ok().and_then(Mode::number),
        })
    }

    /// The name `%mode` knows it by: a word, or 7 to 9.
    pub fn name(self) -> String {
        match self {
            Mode::Control => "control".into(),
            Mode::Insert => "insert".into(),
            Mode::Overstrike => "overstrike".into(),
            Mode::Prompt => "prompt".into(),
            Mode::Change => "change".into(),
            Mode::Calc => "calc".into(),
            Mode::ReadOnly => "readonly".into(),
            Mode::Running => "running".into(),
            Mode::User(n) => n.to_string(),
        }
    }

    /// Key map N, numbered as in the original (`BIND.SYM:3-9`): the named
    /// modes are 0 to 6 (5, readonly, is new: the original's was the
    /// sequence editor); 7 to 9 have no name; 10, running, is new.
    pub fn number(n: u8) -> Option<Mode> {
        Some(match n {
            0 => Mode::Control,
            1 => Mode::Insert,
            2 => Mode::Overstrike,
            3 => Mode::Prompt,
            4 => Mode::Change,
            5 => Mode::ReadOnly,
            6 => Mode::Calc,
            7..=9 => Mode::User(n),
            10 => Mode::Running,
            _ => return None,
        })
    }
}

impl Mode {
    /// Prompts, query replace, the calculator and `running`: Zilch enters
    /// them by itself, and their roles are fixed.
    pub fn is_fixed(self) -> bool {
        matches!(
            self,
            Mode::Prompt | Mode::Change | Mode::Calc | Mode::Running
        )
    }
}

/// The terminal's cursor in a map (`cursor=`), where it can be changed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CursorShape {
    /// Whatever the terminal's is.
    #[default]
    Default,
    Block,
    Bar,
    Underline,
    BlinkingBlock,
    BlinkingBar,
    BlinkingUnderline,
}

/// Where leaving a map goes (`exit=`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Exit {
    /// The map the buffer came from; if it began in this one, nowhere.
    #[default]
    Previous,
    To(Mode),
}

/// What a `%define` line says about a map (plan section 3.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapSettings {
    pub name: String,
    /// Commands can't change the text of a buffer in this map.
    pub nowrite: bool,
    /// The buffer list and help start in this map (`views`).
    pub views: bool,
    /// Shown before the buffer's name on the mode line of every window
    /// showing a buffer in this map.
    pub indicator: String,
    /// Inserting shows the rest of the line on the next row (`insert=split`,
    /// the original's insert mode).
    pub split: bool,
    pub exit: Exit,
    pub cursor: CursorShape,
    /// A key after which the next is as if held with Alt (`alt=^K`), for
    /// where Alt doesn't reach Zilch.
    pub alt: Option<Key>,
    /// The same for Ctrl (`ctrl=<C-A-c>`).
    pub ctrl: Option<Key>,
    /// How long after a key that begins longer sequences the menu of those
    /// that can follow pops up, in milliseconds (`menu=500`); else never.
    pub menu: Option<u64>,
}

impl MapSettings {
    /// A map's settings with nothing said but its name.
    pub fn plain(mode: Mode) -> MapSettings {
        MapSettings {
            name: mode.name(),
            nowrite: false,
            views: false,
            indicator: String::new(),
            split: false,
            exit: Exit::Previous,
            cursor: CursorShape::Default,
            alt: None,
            ctrl: None,
            menu: None,
        }
    }

    /// A map's settings when its file has no `%define` for it: the
    /// original's for its maps, and readonly's.
    pub fn built_in(mode: Mode) -> MapSettings {
        let plain = MapSettings::plain(mode);
        match mode {
            Mode::Insert => MapSettings {
                indicator: "I".into(),
                split: true,
                exit: Exit::To(Mode::Control),
                ..plain
            },
            Mode::Overstrike => MapSettings {
                indicator: "O".into(),
                exit: Exit::To(Mode::Control),
                ..plain
            },
            Mode::ReadOnly => MapSettings {
                nowrite: true,
                ..plain
            },
            _ => plain,
        }
    }
}

/// What a key sequence is bound to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// A built-in command, by lower-case name.
    Command(String),
    /// Run macro N.
    Macro(u8),
    /// Switch to key map N (`mode_N`).
    SwitchMode(u8),
    /// Run keyboard macro N (`udk_N`).
    Udk(u8),
    /// Rename the keyboard macro to N (`udk_replace_N`).
    UdkReplace(u8),
}

/// A key in a binding: exact, or matching either case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BindKey {
    key: Key,
    exact: bool,
}

#[derive(Debug, Default)]
struct Node {
    action: Option<Action>,
    exact: HashMap<Key, Node>,
    folded: HashMap<Key, Node>,
}

impl Node {
    fn is_prefix(&self) -> bool {
        !self.exact.is_empty() || !self.folded.is_empty()
    }

    fn child(&self, key: Key) -> Option<&Node> {
        self.exact
            .get(&key)
            .or_else(|| self.folded.get(&key.folded()))
    }

    fn bind(&mut self, keys: &[BindKey], action: Action) {
        let Some((first, rest)) = keys.split_first() else {
            // As in the original, a shorter binding never overwrites a longer
            // one that uses this sequence as a prefix.
            if !self.is_prefix() {
                self.action = Some(action);
            }
            return;
        };
        self.action = None;
        let node = if first.exact {
            self.exact.entry(first.key).or_default()
        } else {
            self.folded.entry(first.key.folded()).or_default()
        };
        node.bind(rest, action);
    }
}

/// Result of looking up the keys typed so far.
#[derive(Debug, PartialEq, Eq)]
pub enum Lookup<'a> {
    Found(&'a Action),
    /// The keys so far begin a longer binding: wait for more.
    Prefix,
    Unbound,
}

#[derive(Debug)]
pub struct Bindings {
    modes: HashMap<Mode, Node>,
    /// The map new buffers start in: the file's first `%mode`.
    pub start: Mode,
    pub macros: BTreeMap<u8, Vec<Key>>,
    pub warnings: Vec<String>,
    /// Every binding made, in the order made (later ones may have replaced
    /// earlier ones): for help, which lists keys as the files do.
    pub log: Vec<(Mode, Vec<Key>, Action)>,
    /// The maps the file defines (`%define`), in its order.
    pub defined: Vec<(Mode, MapSettings)>,
    /// What keys that begin longer sequences are for, in their menus
    /// (`%menu`).
    pub menu_names: Vec<(Vec<Key>, String)>,
    /// Keys that are a click on a button of the current pane's mode line
    /// (`%click`), and the click.
    pub key_clicks: Vec<(Key, Key)>,
}

/// Says whether a command name is built in.
pub type KnownFn<'a> = &'a dyn Fn(&str) -> bool;

impl Default for Bindings {
    fn default() -> Self {
        Bindings {
            modes: HashMap::new(),
            start: Mode::Control,
            macros: BTreeMap::new(),
            warnings: Vec::new(),
            log: Vec::new(),
            defined: Vec::new(),
            menu_names: Vec::new(),
            key_clicks: Vec::new(),
        }
    }
}

impl Bindings {
    /// A map's settings: as the file defines it, else built in.
    pub fn settings(&self, mode: Mode) -> MapSettings {
        self.defined
            .iter()
            .find(|(m, _)| *m == mode)
            .map_or_else(|| MapSettings::built_in(mode), |(_, s)| s.clone())
    }

    /// A map by the name `%mode` and `exit=` know it by: one the file
    /// defined (7 to 9 can be named), else built in.
    pub fn mode_named(&self, name: &str) -> Option<Mode> {
        self.defined
            .iter()
            .find(|(_, s)| s.name.eq_ignore_ascii_case(name))
            .map(|(m, _)| *m)
            .or_else(|| Mode::from_name(name))
    }

    /// The map readonly files and previews start in: the first `nowrite`
    /// map with keys, those defined first, that isn't for the buffer list
    /// and help.
    pub fn nowrite_start(&self) -> Option<Mode> {
        self.first_map(|s| s.nowrite && !s.views)
    }

    /// The map the buffer list and help start in: the one said to be
    /// theirs, else as readonly files.
    pub fn views_start(&self) -> Option<Mode> {
        self.first_map(|s| s.views).or_else(|| self.nowrite_start())
    }

    fn first_map(&self, is: impl Fn(&MapSettings) -> bool) -> Option<Mode> {
        let defined = self.defined.iter().map(|(m, _)| *m);
        let rest = (0..=10)
            .filter_map(Mode::number)
            .filter(|m| !self.defined.iter().any(|(d, _)| d == m));
        defined
            .chain(rest)
            .find(|&m| !m.is_fixed() && self.has_mode(m) && is(&self.settings(m)))
    }

    /// Whether the file binds any keys in `mode`.
    pub fn has_mode(&self, mode: Mode) -> bool {
        self.modes.contains_key(&mode)
    }

    /// The first keys the file binds to a command in `mode`, if they still
    /// are: keys, not a click (a menu's), if there are any.
    pub fn keys_for(&self, mode: Mode, command: &str) -> Option<&[Key]> {
        let typed = |keys: &&[Key]| !keys.first().is_some_and(Key::is_mouse);
        let mut all = self.all_keys_for(mode, command);
        let first = all.next()?;
        Some(
            std::iter::once(first)
                .chain(all)
                .find(typed)
                .unwrap_or(first),
        )
    }

    /// All the keys it binds to a command in `mode`, in its order.
    pub fn all_keys_for<'a>(
        &'a self,
        mode: Mode,
        command: &str,
    ) -> impl Iterator<Item = &'a [Key]> {
        let is = move |a: &Action| matches!(a, Action::Command(name) if name == command);
        self.log
            .iter()
            .filter(move |(m, _, a)| *m == mode && is(a))
            .map(|(_, keys, _)| keys.as_slice())
            .filter(move |keys| matches!(self.lookup(mode, keys), Lookup::Found(a) if is(a)))
    }

    /// The keys it binds to an action in `mode`, in its order.
    pub fn keys_for_action<'a>(
        &'a self,
        mode: Mode,
        action: &'a Action,
    ) -> impl Iterator<Item = &'a [Key]> {
        self.log
            .iter()
            .filter(move |(m, _, a)| *m == mode && a == action)
            .map(|(_, keys, _)| keys.as_slice())
            .filter(move |keys| matches!(self.lookup(mode, keys), Lookup::Found(a) if a == action))
    }

    /// The click a key is (`%click`), if it's one.
    pub fn click_for(&self, key: Key) -> Option<Key> {
        let found = self
            .key_clicks
            .iter()
            .find(|(k, _)| k.folded() == key.folded());
        found.map(|&(_, click)| click)
    }

    /// The key that's a click (`%click`), if there is one.
    pub fn key_for_click(&self, click: Key) -> Option<Key> {
        self.key_clicks
            .iter()
            .find(|&&(_, c)| c == click)
            .map(|&(k, _)| k)
    }

    /// The name `%menu` gives keys that begin longer sequences, if any.
    pub fn menu_name(&self, mode: Mode, keys: &[Key]) -> Option<&str> {
        let folded = |k: &[Key]| k.iter().map(|k| k.folded()).collect::<Vec<_>>();
        let keys = folded(&self.as_bound(mode, keys));
        let named = self.menu_names.iter().find(|(k, _)| folded(k) == keys);
        named.map(|(_, name)| name.as_str())
    }

    /// The map's `alt=` key.
    pub fn alt_key(&self, mode: Mode) -> Option<Key> {
        self.defined.iter().find(|(m, _)| *m == mode)?.1.alt
    }

    /// Whether `key` is the map's `alt=` key, in either case if it's a
    /// letter with Alt.
    pub fn is_alt_key(&self, mode: Mode, key: Key) -> bool {
        self.alt_key(mode)
            .is_some_and(|k| k.folded() == key.folded())
    }

    /// The map's `ctrl=` key.
    pub fn ctrl_key(&self, mode: Mode) -> Option<Key> {
        self.defined.iter().find(|(m, _)| *m == mode)?.1.ctrl
    }

    /// Whether `key` is the map's `ctrl=` key.
    pub fn is_ctrl_key(&self, mode: Mode, key: Key) -> bool {
        self.ctrl_key(mode)
            .is_some_and(|k| k.folded() == key.folded())
    }

    /// The keys as bound: with the map's `alt=` key and the next, that with
    /// Alt; then with its `ctrl=` key and the next, that with Ctrl. Keys
    /// without them are as they were.
    pub fn as_bound(&self, mode: Mode, keys: &[Key]) -> Vec<Key> {
        let mut keys = keys.to_vec();
        for (is_it, with) in [
            (
                Self::is_alt_key as fn(&Self, Mode, Key) -> bool,
                with_alt as fn(Key) -> Option<Key>,
            ),
            (Self::is_ctrl_key, with_ctrl),
        ] {
            if let [first, second, ..] = keys[..]
                && is_it(self, mode, first)
                && self.lookup_exactly(mode, &keys[..1]) == Lookup::Unbound
                && let Some(held) = with(second)
            {
                keys.splice(..2, [held]);
            }
        }
        keys
    }

    /// What can follow `prefix` in `mode`, in the order the file binds them:
    /// the next key, any after it, and what they do.
    pub fn following(&self, mode: Mode, prefix: &[Key]) -> Vec<(Key, Vec<Key>, &Action)> {
        let prefix = self.as_bound(mode, prefix);
        // The `alt=` or `ctrl=` key alone: everything on Alt, or on Ctrl.
        let unbound = self.lookup_exactly(mode, &prefix) == Lookup::Unbound;
        let alone = |is_it: fn(&Self, Mode, Key) -> bool| {
            unbound && matches!(prefix[..], [k] if is_it(self, mode, k))
        };
        let (on_alt, on_ctrl) = (alone(Self::is_alt_key), alone(Self::is_ctrl_key));
        let n = prefix.len();
        let begins = |keys: &[Key]| {
            let same = |(a, b): (&Key, &Key)| a == b || a.folded() == b.folded();
            keys.len() > n && keys.iter().zip(&prefix).all(same)
        };
        let mut out: Vec<(Key, Vec<Key>, &Action)> = Vec::new();
        for (_, keys, action) in self.log.iter().filter(|(m, _, _)| *m == mode) {
            let (next, typed) = if on_ctrl {
                match keys.first().and_then(|k| without_ctrl(*k)) {
                    Some(k) => (k, keys.clone()),
                    None => continue,
                }
            } else if on_alt {
                match keys.first() {
                    Some(&Key::Mod(mods, base)) if mods.has(Mods::ALT) => {
                        match Key::with(Mods(mods.0 & !Mods::ALT), base) {
                            Some(k) => (k, keys.clone()),
                            None => continue,
                        }
                    }
                    _ => continue,
                }
            } else if begins(keys) {
                (keys[n], [prefix.as_slice(), &keys[n..]].concat())
            } else {
                continue;
            };
            // Only if a later binding didn't replace it.
            let live = self.lookup_exactly(mode, &typed) == Lookup::Found(action);
            let rest = if on_alt || on_ctrl {
                &keys[1..]
            } else {
                &keys[n + 1..]
            };
            let entry = (next, rest.to_vec(), action);
            if live && !out.contains(&entry) {
                out.push(entry);
            }
        }
        // The `ctrl=` key's on Alt itself, if it has Alt in it.
        if on_alt
            && let Some(ctrl) = self.ctrl_key(mode)
            && let Key::Mod(mods, base) = ctrl
            && mods.has(Mods::ALT)
            && let Some(next) = Key::with(Mods(mods.0 & !Mods::ALT), base)
        {
            for (k, rest, action) in self.following(mode, &[ctrl]) {
                out.push((next, [&[k], rest.as_slice()].concat(), action));
            }
        }
        out
    }

    /// What the keys typed so far do in `mode`. Where nothing is bound to
    /// them as they are, the map's `alt=` key and the next are that with Alt,
    /// and its `ctrl=` key and the next that with Ctrl.
    pub fn lookup(&self, mode: Mode, keys: &[Key]) -> Lookup<'_> {
        let found = self.lookup_exactly(mode, keys);
        if found != Lookup::Unbound {
            return found;
        }
        let keys = self.as_bound(mode, keys);
        match self.lookup_exactly(mode, &keys) {
            Lookup::Unbound if matches!(keys[..], [k] if self.is_alt_key(mode, k) || self.is_ctrl_key(mode, k)) => {
                Lookup::Prefix
            }
            found => found,
        }
    }

    fn lookup_exactly(&self, mode: Mode, keys: &[Key]) -> Lookup<'_> {
        let Some(mut node) = self.modes.get(&mode) else {
            return Lookup::Unbound;
        };
        for &k in keys {
            match node.child(k) {
                Some(n) => node = n,
                None => return Lookup::Unbound,
            }
        }
        match (&node.action, node.is_prefix()) {
            (_, true) => Lookup::Prefix,
            (Some(a), false) => Lookup::Found(a),
            (None, false) => Lookup::Unbound,
        }
    }

    /// The action a name in a bindings file stands for, other than a
    /// keyboard macro (`macro_x`, `macro_N`): a built-in command if `known`
    /// says so, `udk_N`, `udk_replace_N` or `mode_N`.
    pub fn action_named(name: &str, known: KnownFn) -> Option<Action> {
        let number = |prefix: &str| name.strip_prefix(prefix)?.parse::<u8>().ok();
        if let Some(n) = number("udk_replace_").filter(|&n| n < 10) {
            return Some(Action::UdkReplace(n));
        }
        if let Some(n) = number("udk_").filter(|&n| n < 10) {
            return Some(Action::Udk(n));
        }
        if let Some(n) = number("mode_").filter(|&n| n <= 10) {
            return Some(Action::SwitchMode(n));
        }
        known(name).then(|| Action::Command(name.to_string()))
    }

    /// Binds key sequences written in bindings-file notation to `action` in
    /// `mode`: alternatives separated by spaces (`\40` or `\ ` is the space
    /// key), each perhaps a range (`\40-~`). Returns the sequences bound,
    /// each with whether it came from a range.
    pub(crate) fn bind_written(
        &mut self,
        mode: Mode,
        written: &str,
        action: &Action,
    ) -> Vec<(Vec<Key>, bool)> {
        let mut bound = Vec::new();
        for alternative in split_alternatives(written) {
            let expanded = expand_ranges(&parse_keys(alternative, true));
            let ranged = expanded.len() > 1;
            for keys in expanded {
                if keys.is_empty() {
                    continue;
                }
                self.modes
                    .entry(mode)
                    .or_default()
                    .bind(&keys, action.clone());
                let typed: Vec<Key> = keys.iter().map(|k| k.key).collect();
                self.log.push((mode, typed.clone(), action.clone()));
                bound.push((typed, ranged));
            }
        }
        bound
    }
}

/// A key as if held with Alt, if it can be.
fn with_alt(key: Key) -> Option<Key> {
    let base = match key {
        Key::Char(c) => Base::Char(c),
        Key::Named(n) if !n.is_event() => Base::Named(n),
        // Shift+Up, say, for Alt+Shift+Up.
        Key::Mod(mods, base) if !mods.has(Mods::ALT) => {
            return Key::with(Mods(mods.0 | Mods::ALT), base);
        }
        _ => return None,
    };
    Key::with(Mods(Mods::ALT), base)
}

/// A key as if held with Ctrl, if it can be; a control character is already.
fn with_ctrl(key: Key) -> Option<Key> {
    match key {
        Key::Char(c) if char_key_name(c).is_some() => Key::with(Mods(Mods::CTRL), Base::Char(c)),
        Key::Char(c) if c.is_control() => Some(key),
        Key::Char(c) => Key::control_char(c).or_else(|| Key::with(Mods(Mods::CTRL), Base::Char(c))),
        Key::Named(n) if !n.is_event() => Key::with(Mods(Mods::CTRL), Base::Named(n)),
        Key::Mod(mods, base) if mods.0 == Mods::SHIFT => Key::with(Mods(mods.0 | Mods::CTRL), base),
        _ => None,
    }
}

/// The key that [`with_ctrl`] makes `key` of, if there is one.
fn without_ctrl(key: Key) -> Option<Key> {
    let plain = match key {
        Key::Char(c) if char_key_name(c).is_none() && (c as u32) < 32 => {
            Key::Char(char::from(c as u8 + 0x40).to_ascii_lowercase())
        }
        Key::Mod(mods, base) if mods.has(Mods::CTRL) && !mods.has(Mods::ALT) => {
            Key::with(Mods(mods.0 & !Mods::CTRL), base)?
        }
        _ => return None,
    };
    (with_ctrl(plain) == Some(key)).then_some(plain)
}

/// Splits keys written in notation at spaces and tabs that aren't escaped.
pub(crate) fn split_alternatives(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = None;
    let mut escaped = false;
    for (i, c) in s.char_indices() {
        if !escaped && (c == ' ' || c == '\t') {
            if let Some(st) = start.take() {
                out.push(&s[st..i]);
            }
        } else if start.is_none() {
            start = Some(i);
        }
        escaped = !escaped && c == '\\';
    }
    if let Some(st) = start {
        out.push(&s[st..]);
    }
    out
}

impl Action {
    /// The name a bindings file uses for it.
    pub fn name(&self) -> String {
        match self {
            Action::Command(n) => n.clone(),
            Action::Macro(n) => format!("macro_{n}"),
            Action::SwitchMode(n) => format!("mode_{n}"),
            Action::Udk(n) => format!("udk_{n}"),
            Action::UdkReplace(n) => format!("udk_replace_{n}"),
        }
    }
}

/// Keys written in bindings-file notation that [`parse_notation`] reads
/// back exactly (for keyboard macros in sessions).
pub fn to_notation(keys: &[Key]) -> String {
    keys.iter()
        .map(|k| match k {
            Key::Char(c @ ('\\' | '^' | '#' | '<')) => format!("\\{c}"),
            k => k.to_string(),
        })
        .collect()
}

/// Reads keys written by [`to_notation`].
pub fn parse_notation(s: &str) -> Vec<Key> {
    parse_keys(s, false)
        .into_iter()
        .filter_map(|t| match t {
            Token::Key(k) => Some(k.key),
            Token::Range => None,
        })
        .collect()
}

/// Removes a `#` comment, respecting `\#` and key names (`<A-#>`).
fn strip_comment(s: &str) -> &str {
    let mut escaped = false;
    let mut name_end = 0;
    for (i, c) in s.char_indices() {
        match c {
            _ if i < name_end => {}
            _ if escaped => escaped = false,
            '<' => {
                if let Some((_, len)) = named_key(&s[i + 1..]) {
                    name_end = i + len + 2;
                }
            }
            '\\' => escaped = true,
            '#' => return &s[..i],
            _ => {}
        }
    }
    s
}

/// The key whose name starts `s`, which comes after a `<`, and the length of
/// the name, up to its `>`; which can be in the name too (`<A->>`).
pub(crate) fn named_key(s: &str) -> Option<(Key, usize)> {
    let close = s.find('>')?;
    let up_to = |len: usize| Key::from_name(&s[..len]).map(|k| (k, len));
    up_to(close).or_else(|| {
        let another = s[close + 1..].starts_with('>');
        another.then(|| up_to(close + 1)).flatten()
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Token {
    Key(BindKey),
    /// A `-` between two keys.
    Range,
}

/// Parses key notation. With `ranges`, an unescaped `-` marks a range, and
/// unescaped letters match either case (command lines). Without it, `-` is a
/// key and every key is exact (macro bodies).
fn parse_keys(s: &str, ranges: bool) -> Vec<Token> {
    let s = strip_comment(s);
    let chars: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    let push = |out: &mut Vec<Token>, key, exact| out.push(Token::Key(BindKey { key, exact }));
    while i < chars.len() {
        let c = chars[i];
        i += 1;
        match c {
            ' ' | '\t' => {}
            '-' if ranges => out.push(Token::Range),
            '^' if i < chars.len() => {
                push(&mut out, Key::ctrl(chars[i]), true);
                i += 1;
            }
            '\\' if i < chars.len() => {
                if chars[i].is_digit(8) {
                    let mut n = 0u32;
                    while i < chars.len() && chars[i].is_digit(8) {
                        n = n * 8 + chars[i].to_digit(8).unwrap_or(0);
                        i += 1;
                    }
                    let c = char::from_u32(n).unwrap_or('\0');
                    push(&mut out, Key::Char(c), true);
                } else {
                    push(&mut out, Key::Char(chars[i]), true);
                    i += 1;
                }
            }
            '<' => {
                let rest: String = chars[i..].iter().collect();
                match named_key(&rest) {
                    Some((key, len)) => {
                        let len = rest[..len].chars().count();
                        // `<A-x>` matches either case, as `x` does.
                        let letter = matches!(key, Key::Mod(Mods(Mods::ALT), Base::Char(c))
                            if c.is_ascii_lowercase());
                        push(&mut out, key, !ranges || !letter);
                        i += len + 1;
                    }
                    None => push(&mut out, Key::Char('<'), !ranges),
                }
            }
            c => push(&mut out, Key::Char(c), !ranges || !c.is_ascii_alphabetic()),
        }
    }
    out
}

/// Expands the first range in a key list into one key list per key.
fn expand_ranges(tokens: &[Token]) -> Vec<Vec<BindKey>> {
    let keys_only = |ts: &[Token]| -> Vec<BindKey> {
        ts.iter()
            .filter_map(|t| match t {
                Token::Key(k) => Some(*k),
                Token::Range => None,
            })
            .collect()
    };
    let range_at = tokens.iter().position(|t| *t == Token::Range);
    let (Some(r), true) = (
        range_at,
        range_at.is_some_and(|r| r > 0 && r + 1 < tokens.len()),
    ) else {
        return vec![keys_only(tokens)];
    };
    let (Token::Key(low), Token::Key(high)) = (tokens[r - 1], tokens[r + 1]) else {
        return vec![keys_only(tokens)];
    };
    // Both plain characters, or both with the same keys held.
    let held = |k: Key| match k {
        Key::Char(c) => Some((None, c)),
        Key::Mod(m, Base::Char(c)) => Some((Some(m), c)),
        _ => None,
    };
    let (Some((mods, lo)), Some((mods2, hi))) = (held(low.key), held(high.key)) else {
        return vec![keys_only(tokens)];
    };
    if mods != mods2 {
        return vec![keys_only(tokens)];
    }
    let before = keys_only(&tokens[..r - 1]);
    let after = keys_only(&tokens[r + 2..]);
    (lo..=hi)
        .map(|c| {
            let mut keys = before.clone();
            keys.push(BindKey {
                key: match mods {
                    Some(m) => Key::Mod(m, Base::Char(c)),
                    None => Key::Char(c),
                },
                exact: low.exact && high.exact || !c.is_ascii_alphabetic(),
            });
            keys.extend_from_slice(&after);
            keys
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::{ESC, RUBOUT};

    #[test]
    fn modes_are_numbered_as_in_the_original() {
        let n = |s| Mode::from_name(s);
        assert_eq!(n("0"), Some(Mode::Control));
        assert_eq!(n("1"), Some(Mode::Insert));
        assert_eq!(n("2"), Some(Mode::Overstrike));
        assert_eq!(n("3"), Some(Mode::Prompt));
        assert_eq!(n("4"), Some(Mode::Change));
        assert_eq!(n("5"), Some(Mode::ReadOnly));
        assert_eq!(n("readonly"), Some(Mode::ReadOnly));
        assert_eq!(n("6"), Some(Mode::Calc));
        assert_eq!(n("9"), Some(Mode::User(9)));
        assert_eq!(n("10"), Some(Mode::Running));
        assert_eq!(n("running"), Some(Mode::Running));
        assert_eq!(n("11"), None);
        // `%mode 0` and `%mode control` are one key map.
        let b = load("%mode 0\nredraw <F6>\n");
        assert_eq!(
            b.lookup(Mode::Control, &[Key::Named(crate::keys::Named::F(6))]),
            Lookup::Found(&Action::Command("redraw".into()))
        );
    }

    /// Bindings from lines of `command keys` and `%mode` (written as
    /// placeholders, one per line, for the Markdown loader), leaving out the
    /// error for having no prompt keys.
    fn load(src: &str) -> Bindings {
        let md: String = src
            .lines()
            .map(|l| match l.starts_with('%') {
                true => format!("{l}\n"),
                false => format!("{{{{{}}}}}\n", strip_comment(l).trim()),
            })
            .collect();
        let (mut b, _) =
            crate::md_bindings::load("test.md", &md, &|name| !name.starts_with("bogus"));
        b.warnings
            .retain(|w| !w.contains("no keys for prompts") && !w.contains("no keys for stopping"));
        b
    }

    fn keys(s: &str) -> Vec<Key> {
        s.chars().map(Key::Char).collect()
    }

    fn cmd(name: &str) -> Action {
        Action::Command(name.into())
    }

    #[test]
    fn simple_bindings_and_case() {
        let b = load("%mode control\nnext_line\t\t\tj\nexit ^M # Carriage return\n");
        assert_eq!(
            b.lookup(Mode::Control, &keys("j")),
            Lookup::Found(&cmd("next_line"))
        );
        assert_eq!(
            b.lookup(Mode::Control, &keys("J")),
            Lookup::Found(&cmd("next_line"))
        );
        assert_eq!(
            b.lookup(Mode::Control, &[Key::ctrl('m')]),
            Lookup::Found(&cmd("exit"))
        );
        assert_eq!(b.lookup(Mode::Insert, &keys("j")), Lookup::Unbound);
        assert!(b.warnings.is_empty(), "{:?}", b.warnings);
    }

    #[test]
    fn prefixes_and_escapes() {
        let b = load(
            "visit_file wv\nprevious_page \\-\nswitch_to_page \\#\nchange_case x\\^\nsearch_reverse \\\\\nrubout \\177\n",
        );
        assert_eq!(b.lookup(Mode::Control, &keys("w")), Lookup::Prefix);
        assert_eq!(
            b.lookup(Mode::Control, &keys("WV")),
            Lookup::Found(&cmd("visit_file"))
        );
        assert_eq!(
            b.lookup(Mode::Control, &keys("-")),
            Lookup::Found(&cmd("previous_page"))
        );
        assert_eq!(
            b.lookup(Mode::Control, &keys("#")),
            Lookup::Found(&cmd("switch_to_page"))
        );
        assert_eq!(
            b.lookup(Mode::Control, &keys("x^")),
            Lookup::Found(&cmd("change_case"))
        );
        assert_eq!(
            b.lookup(Mode::Control, &keys("\\")),
            Lookup::Found(&cmd("search_reverse"))
        );
        assert_eq!(
            b.lookup(Mode::Control, &[RUBOUT]),
            Lookup::Found(&cmd("rubout"))
        );
    }

    #[test]
    fn ranges() {
        let b = load("repeat_count 0-9\n%mode insert\nin_self_insert \\ -~\n");
        assert_eq!(
            b.lookup(Mode::Control, &keys("7")),
            Lookup::Found(&cmd("repeat_count"))
        );
        for c in [' ', 'a', 'Z', '~'] {
            assert_eq!(
                b.lookup(Mode::Insert, &[Key::Char(c)]),
                Lookup::Found(&cmd("in_self_insert"))
            );
        }
        assert_eq!(
            b.lookup(Mode::Insert, &[Key::Char('\x7f')]),
            Lookup::Unbound
        );
    }

    #[test]
    fn shorter_binding_never_overwrites_longer() {
        let b = load("long ab\nshort a\n");
        assert_eq!(b.lookup(Mode::Control, &keys("a")), Lookup::Prefix);
        let b = load("short a\nlong ab\n");
        assert_eq!(
            b.lookup(Mode::Control, &keys("ab")),
            Lookup::Found(&cmd("long"))
        );
    }

    #[test]
    fn macros() {
        let b = load("macro \\40 = ^[\\40\nmacro q = ab-c\n");
        assert_eq!(
            b.lookup(Mode::Control, &[Key::Char(' ')]),
            Lookup::Found(&Action::Macro(99))
        );
        assert_eq!(b.macros[&99], vec![ESC, Key::Char(' ')]);
        assert_eq!(b.macros[&98], keys("ab-c"));
    }

    #[test]
    fn unknown_commands_warn() {
        let b = load("bogus_command z\n%mode nowhere\n");
        assert_eq!(b.warnings.len(), 2);
        assert_eq!(b.lookup(Mode::Control, &keys("z")), Lookup::Unbound);
    }

    #[test]
    fn notation_round_trips() {
        use crate::keys::Named;
        let keys = [
            Key::Char('\\'),
            Key::Char('^'),
            Key::Char('#'),
            Key::Char('<'),
            Key::Char(' '),
            Key::Char('-'),
            Key::Char('\t'),
            Key::Char('\x7f'),
            Key::Char('é'),
            Key::Char('文'),
            Key::ctrl('A'),
            Key::Named(Named::PageDown),
            Key::Named(Named::F(3)),
            Key::Mod(
                crate::keys::Mods(crate::keys::Mods::ALT),
                crate::keys::Base::Char('x'),
            ),
            Key::Mod(
                crate::keys::Mods(crate::keys::Mods::ALT),
                crate::keys::Base::Char('>'),
            ),
            Key::Mod(
                crate::keys::Mods(crate::keys::Mods::ALT),
                crate::keys::Base::Char('<'),
            ),
            Key::Char('>'),
            Key::Mod(
                crate::keys::Mods(crate::keys::Mods::SHIFT),
                crate::keys::Base::Named(Named::Up),
            ),
            Key::Mod(
                crate::keys::Mods(crate::keys::Mods::CTRL | crate::keys::Mods::SHIFT),
                crate::keys::Base::Char('z'),
            ),
        ];
        assert_eq!(parse_notation(&to_notation(&keys)), keys);
    }

    #[test]
    fn named_keys_and_literal_angle_brackets() {
        let b = load("redo <C-S-z>\nup <Up>\nset_mark1 <\nset_mark2 >\n");
        assert_eq!(
            b.lookup(
                Mode::Control,
                &[Key::Mod(
                    crate::keys::Mods(crate::keys::Mods::CTRL | crate::keys::Mods::SHIFT),
                    crate::keys::Base::Char('z')
                )]
            ),
            Lookup::Found(&cmd("redo"))
        );
        assert_eq!(
            b.lookup(Mode::Control, &[Key::Named(crate::keys::Named::Up)]),
            Lookup::Found(&cmd("up"))
        );
        assert_eq!(
            b.lookup(Mode::Control, &keys("<")),
            Lookup::Found(&cmd("set_mark1"))
        );
        assert_eq!(
            b.lookup(Mode::Control, &keys(">")),
            Lookup::Found(&cmd("set_mark2"))
        );
    }
}
