//! Bindings files (`.BND`), read at start-up (plan section 3.6).
//!
//! The syntax is the original's (`WOOD/MAKEBIND.RAT`, `esc` and `bindit`):
//!
//! * A line starting in column 1 is `command keys…`. A command with no keys is
//!   declared but not bound.
//! * Spaces and tabs are ignored after the command name; `#` starts a comment.
//! * `^X` is a control key; `\ooo` is an octal character code; `\c` is the
//!   character `c` literally (needed for space, `#`, `-`, `^` and `\`).
//! * Letters match either case, unless escaped (`\a` matches only `a`).
//! * `a-z` binds a range of keys, one binding per key.
//! * Indented lines after `macro_N` or `macro_x` are the macro's keystrokes.
//!   Indented lines after other commands are Ratfor code from the original
//!   files; they are ignored with a warning.
//! * `%mode NAME`, `%include FILE`; `%keypad`, `%restart` and
//!   `%alternate_escape` are accepted and ignored.
//!
//! New: named keys in angle brackets, such as `<Up>`, `<F1>` and `<C-S-z>`.

use crate::keys::Key;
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
    /// User key maps `%mode 0` to `%mode 9`, entered with `mode_N` commands.
    User(u8),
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
            n => match n.parse::<u8>() {
                Ok(d) if d <= 9 => Mode::User(d),
                _ => return None,
            },
        })
    }
}

/// What a key sequence is bound to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// A built-in command, by lower-case name.
    Command(String),
    /// Run macro N.
    Macro(u8),
    /// Switch to user key map N.
    UserMode(u8),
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

#[derive(Debug, Default)]
pub struct Bindings {
    modes: HashMap<Mode, Node>,
    pub macros: BTreeMap<u8, Vec<Key>>,
    pub warnings: Vec<String>,
}

/// Supplies the text of `%include`d files.
pub type IncludeFn<'a> = &'a dyn Fn(&str) -> Option<String>;

/// Says whether a command name is built in.
pub type KnownFn<'a> = &'a dyn Fn(&str) -> bool;

impl Bindings {
    pub fn lookup(&self, mode: Mode, keys: &[Key]) -> Lookup<'_> {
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

    /// Loads a bindings file on top of what is already loaded.
    pub fn load(&mut self, file: &str, source: &str, include: IncludeFn, known: KnownFn) {
        let mut loader = Loader {
            b: self,
            include,
            known,
            mode: Mode::Control,
            depth: 0,
        };
        loader.load(file, source);
    }
}

struct Loader<'a, 'b> {
    b: &'a mut Bindings,
    include: IncludeFn<'b>,
    known: KnownFn<'b>,
    mode: Mode,
    depth: usize,
}

/// What indented lines that follow belong to.
enum Body {
    None,
    Macro(u8),
    Code,
}

impl Loader<'_, '_> {
    fn warn(&mut self, file: &str, line_no: usize, msg: impl std::fmt::Display) {
        self.b.warnings.push(format!("{file}:{line_no}: {msg}"));
    }

    fn load(&mut self, file: &str, source: &str) {
        let mut body = Body::None;
        let mut code_lines = 0;
        for (i, line) in source.lines().enumerate() {
            let line_no = i + 1;
            if line.trim().is_empty() {
                continue;
            }
            if line.starts_with([' ', '\t']) {
                match body {
                    Body::Macro(n) => {
                        let keys = parse_keys(line, false).into_iter().map(|t| match t {
                            Token::Key(k) => k.key,
                            Token::Range => Key::Char('-'),
                        });
                        self.b.macros.entry(n).or_default().extend(keys);
                    }
                    _ if line.trim_start().starts_with('#') => {}
                    Body::Code | Body::None => code_lines += 1,
                }
                continue;
            }
            body = self.command_line(file, line_no, line);
        }
        if code_lines > 0 {
            self.b.warnings.push(format!(
                "{file}: ignored {code_lines} lines of Ratfor code (commands are built in)"
            ));
        }
    }

    fn command_line(&mut self, file: &str, line_no: usize, line: &str) -> Body {
        let (name, rest) = split_name(line);
        let name = name.to_ascii_lowercase();
        if name.is_empty() {
            return Body::None;
        }
        if let Some(directive) = name.strip_prefix('%') {
            self.directive(file, line_no, directive, strip_comment(rest).trim());
            return Body::None;
        }
        let tokens = parse_keys(rest, true);
        let (action, body) = match self.action_for(&name) {
            Ok(x) => x,
            Err(msg) => {
                self.warn(file, line_no, msg);
                return Body::Code;
            }
        };
        for keys in expand_ranges(&tokens) {
            if !keys.is_empty() {
                self.b
                    .modes
                    .entry(self.mode)
                    .or_default()
                    .bind(&keys, action.clone());
            }
        }
        body
    }

    fn action_for(&mut self, name: &str) -> Result<(Action, Body), String> {
        let number = |prefix: &str, limit: u8| -> Option<Result<u8, String>> {
            let digits = name.strip_prefix(prefix)?;
            Some(match digits.parse::<u8>() {
                Ok(n) if n < limit => Ok(n),
                _ => Err(format!("illegal number in {name}")),
            })
        };
        if name == "macro_x" {
            // The highest unused macro number, as in the original.
            let n = (0..NUM_MACROS)
                .rev()
                .find(|n| !self.b.macros.contains_key(n))
                .ok_or("too many macros")?;
            self.b.macros.insert(n, Vec::new());
            return Ok((Action::Macro(n), Body::Macro(n)));
        }
        if let Some(n) = number("macro_", NUM_MACROS) {
            let n = n?;
            // The first definition of a macro wins; later bodies are ignored.
            let body = match self.b.macros.entry(n) {
                std::collections::btree_map::Entry::Occupied(_) => Body::Code,
                std::collections::btree_map::Entry::Vacant(v) => {
                    v.insert(Vec::new());
                    Body::Macro(n)
                }
            };
            return Ok((Action::Macro(n), body));
        }
        if let Some(n) = number("mode_", 10) {
            return Ok((Action::UserMode(n?), Body::None));
        }
        if let Some(n) = number("udk_replace_", 10) {
            return Ok((Action::UdkReplace(n?), Body::None));
        }
        if let Some(n) = number("udk_", 10) {
            return Ok((Action::Udk(n?), Body::None));
        }
        if (self.known)(name) {
            Ok((Action::Command(name.into()), Body::Code))
        } else {
            Err(format!("unrecognized function: {name}"))
        }
    }

    fn directive(&mut self, file: &str, line_no: usize, directive: &str, arg: &str) {
        match directive {
            "mode" => match Mode::from_name(arg) {
                Some(m) => self.mode = m,
                None => self.warn(file, line_no, format!("illegal mode: {arg}")),
            },
            "include" => {
                if self.depth >= 8 {
                    self.warn(file, line_no, "%include nested too deeply");
                    return;
                }
                match (self.include)(arg) {
                    Some(source) => {
                        self.depth += 1;
                        let mode = self.mode;
                        self.load(arg, &source);
                        self.mode = mode;
                        self.depth -= 1;
                    }
                    None => self.warn(file, line_no, format!("can't open {arg}")),
                }
            }
            "keypad" | "restart" | "alternate_escape" => {}
            _ => self.warn(file, line_no, format!("unknown directive %{directive}")),
        }
    }
}

/// Splits a command line into the name and the rest, at the first space or tab.
fn split_name(line: &str) -> (&str, &str) {
    let line = strip_comment(line);
    match line.find([' ', '\t']) {
        Some(i) => (&line[..i], &line[i..]),
        None => (line, ""),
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

/// Removes a `#` comment, respecting `\#`.
fn strip_comment(s: &str) -> &str {
    let mut escaped = false;
    for (i, c) in s.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '#' => return &s[..i],
            _ => {}
        }
    }
    s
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
                let close = chars[i..].iter().position(|&c| c == '>');
                let named = close.and_then(|len| {
                    let name: String = chars[i..i + len].iter().collect();
                    Key::from_name(&name).map(|k| (k, len))
                });
                match named {
                    Some((key, len)) => {
                        push(&mut out, key, true);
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
    let (Key::Char(lo), Key::Char(hi)) = (low.key, high.key) else {
        return vec![keys_only(tokens)];
    };
    let before = keys_only(&tokens[..r - 1]);
    let after = keys_only(&tokens[r + 2..]);
    (lo..=hi)
        .map(|c| {
            let mut keys = before.clone();
            keys.push(BindKey {
                key: Key::Char(c),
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

    fn load(src: &str) -> Bindings {
        let mut b = Bindings::default();
        b.load("test.bnd", src, &|_| None, &|name| {
            !name.starts_with("bogus")
        });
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
    fn macros_and_code_bodies() {
        let src = "macro_x\t\\40\t# Space\n\t^[\\40\t# Enter insert, space\nnext_line j\n\tcall scroll_next_line\nmacro_3 q\n\tab-c\n";
        let b = load(src);
        assert_eq!(
            b.lookup(Mode::Control, &[Key::Char(' ')]),
            Lookup::Found(&Action::Macro(99))
        );
        assert_eq!(b.macros[&99], vec![ESC, Key::Char(' ')]);
        assert_eq!(b.macros[&3], keys("ab-c"));
        assert_eq!(b.warnings.len(), 1);
        assert!(b.warnings[0].contains("ignored 1 lines"));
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
            Key::CtrlShift('z'),
        ];
        assert_eq!(parse_notation(&to_notation(&keys)), keys);
    }

    #[test]
    fn named_keys_and_literal_angle_brackets() {
        let b = load("redo <C-S-z>\nup <Up>\nset_mark1 <\nset_mark2 >\n");
        assert_eq!(
            b.lookup(Mode::Control, &[Key::CtrlShift('z')]),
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

    #[test]
    fn includes() {
        let mut b = Bindings::default();
        b.load(
            "main.bnd",
            "%include other\n%mode insert\nx y\n",
            &|name| (name == "other").then(|| "%mode control\nz z\n".to_string()),
            &|_| true,
        );
        assert_eq!(
            b.lookup(Mode::Control, &keys("z")),
            Lookup::Found(&cmd("z"))
        );
        assert_eq!(b.lookup(Mode::Insert, &keys("y")), Lookup::Found(&cmd("x")));
    }
}
