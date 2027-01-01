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

use crate::keys::{Base, Key, Mods};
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
    /// Prompts, query replace, the calculator and `running`: Zilch enters them by itself, and their roles are fixed.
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
    /// Whether a key that begins longer sequences opens a menu of those
    /// that can follow, at once (`menu`).
    pub menu: bool,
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
            menu: false,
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

fn main() {
    let mut count = 0u32;

    println!("Let's count until infinity!");

    // Infinite loop
    loop {
        count += 1;

        if count == 3 {
            println!("three");

            // Skip the rest of this iteration
            continue;
        }

        println!("{}", count);

        if count == 5 {
            println!("OK, that's enough");

            // Exit this loop
            break;
        }
    }
}