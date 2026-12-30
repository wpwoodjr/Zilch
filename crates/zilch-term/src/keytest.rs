//! `zilch --test-keys FILE`: asks for each key in turn and records whether
//! it arrives, as terminals and systems keep some for themselves and send
//! others as something else. Keys are read just as the editor reads them.
//! For each key the bindings use that doesn't work, the report says which
//! other keys do what it does there, and sums up what's left with none;
//! `zilch --update-key-report FILE...` writes reports again for the
//! bindings as they are now, keeping their results.

use crate::input::{self, Reports};
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind};
use crossterm::style::{Attribute, Print, SetAttribute};
use crossterm::terminal::{Clear, ClearType};
use crossterm::{cursor, queue};
use std::io::{self, Write};
use std::path::Path;
use std::time::{Duration, Instant};
use zilch_core::help::{KeyUse, key_label};
use zilch_core::{Base, Editor, Key, Mods, Named};

const HEADING: &str = "# Zilch's key test";

/// The line a report brought up to date has, after the terminal's.
const UPDATED: &str =
    "Brought up to date with the bindings since: the results are from the run on this terminal";

/// How many of the last things received the results keep.
const LOG: usize = 100;

/// What came of pressing a key.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Outcome {
    Works,
    Nothing,
    /// As what, and what the terminal library made of it.
    Other(String, String),
}

struct Item {
    key: Key,
    name: String,
    /// What the bindings use it for, if they do.
    used: Option<String>,
    outcome: Option<Outcome>,
}

impl Item {
    fn group(&self) -> (bool, Group) {
        (self.used.is_none(), group(self.key))
    }
}

/// The keys are asked for in groups, so each is quick to go through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Group {
    Ctrl,
    AltLetter,
    AltShiftLetter,
    AltSymbol,
    CtrlAlt,
    CtrlShift,
    Named,
    Function,
    Focus,
}

impl Group {
    fn title(self) -> &'static str {
        match self {
            Group::Ctrl => "Ctrl with a character",
            Group::AltLetter => "Alt with a letter",
            Group::AltShiftLetter => "Alt+Shift with a letter",
            Group::AltSymbol => "Alt with a digit or symbol",
            Group::CtrlAlt => "Ctrl+Alt with a character",
            Group::CtrlShift => "Ctrl+Shift with a character",
            Group::Named => "Arrows, Home, End and the like",
            Group::Function => "Function keys",
            Group::Focus => "The terminal's focus",
        }
    }
}

fn group(key: Key) -> Group {
    match key {
        Key::Char('\r' | '\t' | '\x7f' | '\x1b') => Group::Named,
        Key::Char(_) => Group::Ctrl,
        Key::Named(Named::F(_)) | Key::Mod(_, Base::Named(Named::F(_))) => Group::Function,
        Key::Named(Named::FocusGained | Named::FocusLost) => Group::Focus,
        Key::Named(_) | Key::Mod(_, Base::Named(_)) => Group::Named,
        Key::Mod(_, Base::Char('\r' | '\t' | '\x7f' | '\x1b' | ' ')) => Group::Named,
        Key::Mod(m, Base::Char(c)) if m.has(Mods::CTRL) => {
            match (m.has(Mods::ALT), c.is_control()) {
                (false, false) if !m.has(Mods::SHIFT) => Group::Ctrl,
                (false, _) => Group::CtrlShift,
                _ => Group::CtrlAlt,
            }
        }
        Key::Mod(_, Base::Char(c)) => match c {
            c if c.is_control() => Group::CtrlAlt,
            c if c.is_ascii_lowercase() => Group::AltLetter,
            c if c.is_ascii_uppercase() => Group::AltShiftLetter,
            _ => Group::AltSymbol,
        },
    }
}

/// Whether it's the terminal's focus, which is switched, not pressed.
fn is_focus(key: Key) -> bool {
    group(key) == Group::Focus
}

/// A key as you'd press it: `Ctrl+A`, where help says `^A`.
fn name(key: Key) -> String {
    match key {
        Key::Char('\0') => "Ctrl+Space".into(),
        Key::Char(c) if c.is_control() && group(key) == Group::Ctrl => {
            format!("Ctrl+{}", char::from(c as u8 + 0x40))
        }
        k => key_label(&k),
    }
}

/// The keys to ask for, besides those the bindings use. Not those known to
/// log you out, close the window or leave it (Ctrl+Alt+Delete, Alt+F4,
/// Alt+Tab), nor Ctrl+I, M and `[`, which are Tab, Return and Esc.
fn candidates() -> Vec<Key> {
    const C: u8 = Mods::CTRL;
    const A: u8 = Mods::ALT;
    const S: u8 = Mods::SHIFT;
    let mut keys = Vec::new();
    let mut add = |mods: u8, base: Base| keys.extend(Key::with(Mods(mods), base));
    for c in ('a'..='z').filter(|c| !"im".contains(*c)) {
        if let Some(Key::Char(k)) = Key::control_char(c) {
            add(0, Base::Char(k));
        }
        add(C | A, Base::Char(c));
    }
    for k in ['\0', '\x1c', '\x1d', '\x1e', '\x1f'] {
        add(0, Base::Char(k));
    }
    for c in 'a'..='z' {
        add(A, Base::Char(c));
        add(A, Base::Char(c.to_ascii_uppercase()));
        add(C | S, Base::Char(c));
    }
    for c in "1234567890-=[]\\;',./`!@#$%^&*()_+{}|:\"<>?~ ".chars() {
        add(A, Base::Char(c));
    }
    // Ctrl and Ctrl+Alt with the unshifted digits and symbols (not `[`:
    // Ctrl+[ is Esc); those that are control characters (Ctrl+\) once.
    for c in "1234567890-=]\\;',./`".chars() {
        add(C, Base::Char(c));
        add(C | A, Base::Char(c));
    }
    let named = [
        Base::Named(Named::Up),
        Base::Named(Named::Down),
        Base::Named(Named::Left),
        Base::Named(Named::Right),
        Base::Named(Named::Home),
        Base::Named(Named::End),
        Base::Named(Named::PageUp),
        Base::Named(Named::PageDown),
        Base::Named(Named::Insert),
        Base::Named(Named::Delete),
        Base::Char('\x7f'),
        Base::Char('\r'),
        Base::Char('\t'),
    ];
    for mods in [0, S, C, A, C | S, A | S, C | A] {
        for base in named {
            let deletes = [Base::Named(Named::Delete), Base::Char('\x7f')].contains(&base);
            let leaves = base == Base::Char('\t') && mods & A != 0;
            if !(leaves || mods == C | A && deletes) {
                add(mods, base);
            }
        }
    }
    for mods in [0, S, C] {
        for n in (1..=12).filter(|n| (mods, *n) != (C, 4)) {
            add(mods, Base::Named(Named::F(n)));
        }
    }
    // Losing focus first, as switching away does.
    keys.extend([Named::FocusLost, Named::FocusGained].map(Key::Named));
    keys
}

/// The test: the keys, and the one asked for.
struct Test {
    items: Vec<Item>,
    at: usize,
    /// After going back: the key gone back from. Those up to it are asked
    /// for again, though they've been answered.
    redo_to: usize,
    bindings: String,
    /// The system and terminal, a line each.
    about: Vec<String>,
    /// What came of the last key, or a word at the start.
    note: String,
    /// What was received, as it came, for working out what went on.
    log: Vec<String>,
    /// Each key the bindings use by itself, in each mode, and what for: to
    /// find the other keys that do what one that doesn't work does.
    uses: Vec<KeyUse>,
    /// Written again for the bindings as they are, not run here.
    updated: bool,
    /// Rows of an earlier report for keys no longer asked for, kept as
    /// they were when it's written again.
    gone: Vec<String>,
}

/// What a key that doesn't work does in some modes, and the other keys
/// that do it there.
struct Cover {
    text: String,
    /// Those that work, wherever it does it.
    keys: Vec<String>,
    /// The modes where none does.
    missing: Vec<String>,
    /// Those not tried here.
    untried: Vec<String>,
    /// How many modes it does it in.
    modes: usize,
}

impl Cover {
    /// "Alt+Shift+H works", "no other key".
    fn said(&self) -> String {
        let keys = match self.keys.as_slice() {
            [] => String::new(),
            [one] => format!("{one} works"),
            [some @ .., last] => format!("{} and {last} work", some.join(", ")),
        };
        let modes = self.missing.join(", ");
        let mut out = match (keys.is_empty(), self.missing.len() == self.modes) {
            (true, _) => "no other key".to_string(),
            (false, true) => keys,
            (false, false) if self.missing.is_empty() => keys,
            (false, false) => format!("{keys}, but no key in {modes} mode"),
        };
        if !self.untried.is_empty() {
            out += &format!(" ({} not tried)", self.untried.join(", "));
        }
        out
    }
}

/// What an answer does.
#[derive(Debug, PartialEq, Eq)]
enum Next {
    Ask,
    Stop,
}

impl Test {
    /// Those the bindings use come first, then the others, by group.
    fn new(used: Vec<(Key, String)>, bindings: &str, about: Vec<String>) -> Test {
        let mut items: Vec<Item> = Vec::new();
        for key in candidates().into_iter().chain(used.iter().map(|(k, _)| *k)) {
            if !items.iter().any(|i| i.key == key) {
                items.push(Item {
                    key,
                    name: name(key),
                    used: used.iter().find(|(k, _)| *k == key).map(|(_, t)| t.clone()),
                    outcome: None,
                });
            }
        }
        items.sort_by_key(Item::group);
        Test {
            items,
            at: 0,
            redo_to: 0,
            bindings: bindings.into(),
            about,
            note: String::new(),
            log: Vec::new(),
            uses: Vec::new(),
            updated: false,
            gone: Vec::new(),
        }
    }

    /// Whether a key works here; None if it wasn't tried. Plain characters
    /// always arrive.
    fn works(&self, key: Key) -> Option<bool> {
        if matches!(key, Key::Char(c) if !c.is_control()) {
            return Some(true);
        }
        let item = self.items.iter().find(|i| i.key == key)?;
        item.outcome.as_ref().map(|o| *o == Outcome::Works)
    }

    /// For a key that doesn't work: each thing it does, and the other keys
    /// that do it, mode by mode. Menus are left out: what's reached by
    /// going through one isn't a key of its own.
    fn cover(&self, key: Key) -> Vec<Cover> {
        let mine: Vec<&KeyUse> = self.uses.iter().filter(|u| u.key == key).collect();
        let mut out: Vec<Cover> = Vec::new();
        let mut seen: Vec<&str> = Vec::new();
        for u in &mine {
            if seen.contains(&u.does.as_str()) {
                continue;
            }
            seen.push(&u.does);
            let mut cover = Cover {
                text: u.text.clone(),
                keys: Vec::new(),
                missing: Vec::new(),
                untried: Vec::new(),
                modes: 0,
            };
            for m in mine.iter().filter(|m| m.does == u.does) {
                cover.modes += 1;
                let others = self
                    .uses
                    .iter()
                    .filter(|o| o.key != key && o.mode == m.mode && o.does == u.does);
                let mut any = false;
                for o in others {
                    let name = name(o.key);
                    match self.works(o.key) {
                        Some(true) => {
                            any = true;
                            if !cover.keys.contains(&name) {
                                cover.keys.push(name);
                            }
                        }
                        Some(false) => {}
                        None if !cover.untried.contains(&name) => cover.untried.push(name),
                        None => {}
                    }
                }
                if !any {
                    cover.missing.push(m.mode.clone());
                }
            }
            out.push(cover);
        }
        out
    }

    /// Notes what's been received, and how long after what came before it.
    fn received(&mut self, what: &str, after: Duration) {
        let asked = self.items.get(self.at).map_or("", |i| i.name.as_str());
        let ms = after.as_millis();
        self.log
            .push(format!("asked for {asked}, after {ms} ms: {what}"));
        if self.log.len() > LOG {
            self.log.remove(0);
        }
    }

    fn finished(&self) -> bool {
        self.at >= self.items.len()
    }

    /// Goes to the first key not answered for.
    fn find_next(&mut self, from: usize) {
        let open = |i: &Item| i.outcome.is_none();
        let n = self.items.len();
        self.at = self.items[from.min(n)..]
            .iter()
            .position(open)
            .map(|i| i + from)
            .unwrap_or(n);
    }

    fn answer(&mut self, outcome: Outcome) {
        let Some(item) = self.items.get_mut(self.at) else {
            return;
        };
        self.note = format!("{} {}", item.name, said(&outcome));
        let sent = match &outcome {
            Outcome::Other(what, _) => Some(what.clone()),
            _ => None,
        };
        item.outcome = Some(outcome);
        // It may be so, or the key did nothing and they went on to the next,
        // and all after it would be one out.
        if let Some(next) = self.items.get(self.at + 1)
            && sent.as_ref() == Some(&next.name)
        {
            let [back, ..] = own_keys(next.key);
            self.note += &format!("\nIf it did nothing and you went on: {back}, then Space.");
        }
        if self.at + 1 < self.redo_to {
            self.at += 1;
        } else {
            self.find_next(self.at + 1);
        }
    }

    /// The terminal reported its focus changing: the answer, if that's
    /// what's asked for; else it's only in the log (switching away for a
    /// moment while keys are asked for).
    fn focus(&mut self, key: Key) {
        if self.items.get(self.at).is_some_and(|i| i.key == key) {
            self.answer(Outcome::Works);
        }
    }

    /// The keys one press sent: the one asked for, something else, or one of
    /// the test's own.
    fn pressed(&mut self, events: &[KeyEvent], reports: Reports) -> Next {
        let Some(item) = self.items.get(self.at) else {
            return Next::Stop;
        };
        let asked = item.key;
        let [back, skip, stop] = own_keys(asked);
        let own = match events {
            [e] if e.modifiers.is_empty() => Some(e.code),
            _ => None,
        };
        match own {
            Some(KeyCode::Char(' ')) => self.answer(Outcome::Nothing),
            Some(code) if code == stop => return Next::Stop,
            Some(code) if code == back => {
                self.redo_to = self.redo_to.max(self.at);
                self.at = self.at.saturating_sub(1);
                let item = &self.items[self.at];
                let was = item.outcome.as_ref().map(said);
                let was = was.map_or(String::new(), |s| format!(", which {s}"));
                self.note = format!("Back to {}{was}", item.name);
            }
            Some(code) if code == skip && self.at < self.redo_to => {
                self.at = self.redo_to;
                self.note = String::new();
            }
            Some(code) if code == skip => {
                let group = item.group();
                let same = self.items[self.at..]
                    .iter()
                    .take_while(|i| i.group() == group);
                let next = self.at + same.count();
                self.find_next(next);
                self.note = "Left the rest of that group for another time.".into();
            }
            _ => {
                let keys: Vec<Key> = events
                    .iter()
                    .flat_map(|e| input::convert(*e, reports))
                    .collect();
                let outcome = if keys == [asked] {
                    Outcome::Works
                } else if keys.is_empty() {
                    Outcome::Other("a key Zilch ignores".into(), raw(events))
                } else {
                    let names: Vec<String> = keys.iter().map(|k| name(*k)).collect();
                    Outcome::Other(names.join(" then "), raw(events))
                };
                self.answer(outcome);
            }
        }
        if self.finished() {
            Next::Stop
        } else {
            Next::Ask
        }
    }

    /// The results as Markdown, which [`Test::read`] reads back.
    fn report(&self) -> String {
        let mut out = format!("{HEADING}\n\n");
        for line in &self.about {
            out += &format!("- {line}\n");
        }
        if self.updated {
            out += &format!("- {UPDATED}\n");
        }
        out += &format!("- Bindings: {}\n\n", self.bindings);
        out += &self.summary();
        let mut last = None;
        for i in &self.items {
            let Some(outcome) = &i.outcome else {
                continue;
            };
            if last != Some(i.group()) {
                last = Some(i.group());
                out += &format!("\n## {}\n\n", self.title(i));
                out += "| Key | | Terminal sent | Used for |\n|---|---|---|---|\n";
            }
            let sent = match outcome {
                Outcome::Other(_, raw) => raw.as_str(),
                _ => "",
            };
            let used = i.used.as_deref().unwrap_or_default();
            let cells = [&i.name, &said(outcome), sent, used].map(|c| c.replace('|', "\\|"));
            out += &format!("| {} |\n", cells.join(" | "));
        }
        if self.updated && !self.gone.is_empty() {
            out += "\n## Keys no longer asked for\n\n";
            out += "| Key | | Terminal sent | Used for then |\n|---|---|---|---|\n";
            for line in &self.gone {
                out += &format!("{line}\n");
            }
        }
        if !self.log.is_empty() {
            out += "\n## The last things received\n\n";
            for line in &self.log {
                out += &format!("- {line}\n");
            }
        }
        out
    }

    fn title(&self, item: &Item) -> String {
        let whose = match item.used {
            Some(_) => format!("Keys `{}` uses", self.bindings),
            None => "Other keys".into(),
        };
        format!("{whose}: {}", group(item.key).title())
    }

    /// How many work, and the keys the bindings use that don't.
    fn summary(&self) -> String {
        let count = |used: bool| {
            let of = || self.items.iter().filter(move |i| i.used.is_some() == used);
            let works = of().filter(|i| i.outcome == Some(Outcome::Works)).count();
            let tried = of().filter(|i| i.outcome.is_some()).count();
            format!(
                "{works} work, of {tried} tried (there are {})",
                of().count()
            )
        };
        let mut out = format!(
            "Keys `{}` uses: {}.\nOther keys: {}.\n",
            self.bindings,
            count(true),
            count(false)
        );
        let bad: Vec<(&Item, &String, &Outcome, Vec<Cover>)> = self
            .items
            .iter()
            .filter_map(|i| match (&i.used, &i.outcome) {
                (Some(used), Some(o)) if *o != Outcome::Works => {
                    Some((i, used, o, self.cover(i.key)))
                }
                _ => None,
            })
            .collect();
        if self.updated {
            let untried: Vec<&str> = self
                .items
                .iter()
                .filter(|i| i.used.is_some() && i.outcome.is_none())
                .map(|i| i.name.as_str())
                .collect();
            if !untried.is_empty() {
                out += &format!(
                    "\nNot tried here, as they weren't used then: {}.\n",
                    untried.join(", ")
                );
            }
        }
        if bad.is_empty() {
            return out;
        }
        // The tally: what's left with no key that works, menus aside.
        let keyed: Vec<_> = bad.iter().filter(|b| !b.3.is_empty()).collect();
        let covered = keyed
            .iter()
            .filter(|b| b.3.iter().all(|c| c.missing.is_empty()));
        out += &format!(
            "\nOf the {} keys it uses that don't work here, {} have another that does \
             what they do, wherever they do it (going through a menu doesn't count).\n",
            keyed.len(),
            covered.count()
        );
        let lost: Vec<String> = keyed
            .iter()
            .flat_map(|(i, _, outcome, covers)| {
                covers
                    .iter()
                    .filter(|c| !c.missing.is_empty())
                    .map(move |c| {
                        let modes = match c.missing.len() == c.modes {
                            true => String::new(),
                            false => format!(", in {} mode", c.missing.join(", ")),
                        };
                        format!("- {} ({} {}{modes})\n", c.text, i.name, said(outcome))
                    })
            })
            .collect();
        if !lost.is_empty() {
            out += &format!(
                "\nWith no key that works here, {}:\n\n{}",
                match lost.len() {
                    1 => "one thing".to_string(),
                    n => format!("{n} things"),
                },
                lost.concat()
            );
        }
        let instead: Vec<String> = bad
            .iter()
            .filter_map(|(i, _, outcome, _)| match outcome {
                Outcome::Other(what, _) => Some(format!("{} (as {what})", i.name)),
                _ => None,
            })
            .collect();
        if !instead.is_empty() {
            out += &format!(
                "\nThese do what another key does instead, as they arrive as it: {}.\n",
                instead.join(", ")
            );
        }
        out += "\nThese it uses don't work here, and the keys that do what they do:\n\n";
        for (i, used, outcome, covers) in &bad {
            let same = covers.windows(2).all(|w| w[0].said() == w[1].said());
            let covered = match covers.as_slice() {
                [] => String::new(),
                [one, ..] if same => format!(": {}", one.said()),
                [first, rest @ ..] => {
                    let rest = rest.iter().map(|c| format!("; {}: {}", c.text, c.said()));
                    format!(": {}{}", first.said(), rest.collect::<String>())
                }
            };
            out += &format!("- {} {} ({used}){covered}\n", i.name, said(outcome));
        }
        out
    }

    /// Takes the answers from an earlier report. An error if the file isn't
    /// one, or is another terminal's.
    fn read(&mut self, text: &str) -> Result<(), String> {
        if !text.starts_with(HEADING) {
            return Err("isn't a key test's results; name another file".into());
        }
        let about: Vec<&str> = text.lines().filter_map(|l| l.strip_prefix("- ")).collect();
        if !self.about.iter().all(|l| about.contains(&l.as_str())) {
            return Err("has the results for another terminal or system; name another file".into());
        }
        for line in text.lines() {
            let cells = cells(line);
            let [key, outcome, sent, ..] = cells.as_slice() else {
                continue;
            };
            let outcome = match outcome.as_str() {
                "works" => Outcome::Works,
                "sends nothing" => Outcome::Nothing,
                o => match o.strip_prefix("arrives as ") {
                    Some(o) => Outcome::Other(o.into(), sent.clone()),
                    None => continue,
                },
            };
            match self.items.iter_mut().find(|i| i.name == *key) {
                Some(i) => i.outcome = Some(outcome),
                None if !self.gone.contains(&line.to_string()) => self.gone.push(line.into()),
                None => {}
            }
        }
        self.find_next(0);
        if let Some(i) = self.items.get(self.at)
            && self.items.iter().any(|i| i.outcome.is_some())
        {
            self.note = format!(
                "Going on from last time. If {} closed the terminal then, press Space.",
                i.name
            );
        }
        Ok(())
    }

    /// The screen: what to press, and how the group is going.
    fn lines(&self, width: usize, height: usize) -> Vec<(String, bool)> {
        let Some(item) = self.items.get(self.at) else {
            return Vec::new();
        };
        let group = item.group();
        let first = self.items.iter().position(|i| i.group() == group);
        let first = first.unwrap_or(self.at);
        let [back, skip, stop] = own_keys(item.key).map(|k| k.to_string());
        let onward = match self.items.get(self.redo_to) {
            Some(i) if self.at < self.redo_to => format!("on to {}", i.name),
            _ => "next group".into(),
        };
        let of: Vec<&Item> = self.items.iter().filter(|i| i.group() == group).collect();
        let part: Vec<&Item> = self
            .items
            .iter()
            .filter(|i| i.used.is_some() == item.used.is_some())
            .collect();
        let done = part.iter().filter(|i| i.outcome.is_some()).count();
        let mut note = self.note.lines();
        let mut out = vec![
            (
                format!("{} ({done} of {} done)", self.title(item), part.len()),
                false,
            ),
            (String::new(), false),
            (
                match is_focus(item.key) {
                    true => format!(
                        "Switch to another window or app, then come back: {}",
                        item.name
                    ),
                    false => format!("Press {}", item.name),
                },
                true,
            ),
            (item.used.clone().unwrap_or_default(), false),
            (String::new(), false),
            (note.next().unwrap_or_default().into(), false),
            (note.next().unwrap_or_default().into(), true),
        ];
        // The group: the rows around the key asked for, if it doesn't fit.
        let cell = of.iter().map(|i| i.name.chars().count()).max().unwrap_or(0) + 4;
        let across = (width / cell).max(1);
        let row = |(r, items): (usize, &[&Item])| {
            let cells = items.iter().enumerate().map(|(c, i)| {
                let mark = match &i.outcome {
                    _ if first + r * across + c == self.at => '>',
                    None => ' ',
                    Some(Outcome::Works) => '✓',
                    Some(Outcome::Nothing) => '✗',
                    Some(Outcome::Other(..)) => '≠',
                };
                format!("{mark} {:<1$}", i.name, cell - 2)
            });
            (cells.collect::<String>().trim_end().to_string(), false)
        };
        let rows: Vec<_> = of.chunks(across).enumerate().map(row).collect();
        let room = height.saturating_sub(out.len() + 4).max(1);
        let here = (self.at - first) / across;
        let from = here
            .saturating_sub(room / 2)
            .min(rows.len().saturating_sub(room));
        out.extend(rows.into_iter().skip(from).take(room));
        out.push((String::new(), false));
        out.push((
            "✓ works   ✗ sends nothing   ≠ arrives as something else".into(),
            false,
        ));
        out.push(("If nothing happens, press Space.".into(), false));
        out.push((
            format!("{back}: back a key   {skip}: {onward}   {stop}: stop (it's all kept)"),
            false,
        ));
        out.truncate(height);
        for (line, _) in &mut out {
            *line = line.chars().take(width).collect();
        }
        out
    }
}

/// The test's own keys, to go back, on to the next group, and stop, while
/// `asked` is asked for: Backspace, Tab and Esc, or where what's asked for
/// is one of those or may be sent as it, a letter in its place.
fn own_keys(asked: Key) -> [KeyCode; 3] {
    let base = match asked {
        Key::Char(c) | Key::Mod(_, Base::Char(c)) => c,
        Key::Mod(_, Base::Named(Named::BackTab)) | Key::Named(Named::BackTab) => '\t',
        _ => '\0',
    };
    let unless = |taken: bool, code, letter| match taken {
        true => KeyCode::Char(letter),
        false => code,
    };
    [
        unless(['\x7f', '\x08'].contains(&base), KeyCode::Backspace, 'b'),
        unless(base == '\t', KeyCode::Tab, 'n'),
        unless(base == '\x1b', KeyCode::Esc, 'q'),
    ]
}

fn said(outcome: &Outcome) -> String {
    match outcome {
        Outcome::Works => "works".into(),
        Outcome::Nothing => "sends nothing".into(),
        Outcome::Other(what, _) => format!("arrives as {what}"),
    }
}

/// The events as the terminal library gives them, to see what went wrong.
fn raw(events: &[KeyEvent]) -> String {
    let one = |e: &KeyEvent| match e.modifiers.is_empty() {
        true => format!("{:?}", e.code),
        false => format!("{:?} with {}", e.code, e.modifiers),
    };
    events.iter().map(one).collect::<Vec<_>>().join(", ")
}

/// An event for the log.
fn what(event: &Event) -> String {
    match event {
        Event::Key(e) if e.kind == KeyEventKind::Press => raw(&[*e]),
        Event::Key(e) => format!("{} ({:?})", raw(&[*e]), e.kind),
        Event::Paste(text) => format!("a paste of {} characters", text.chars().count()),
        e => format!("{e:?}"),
    }
}

/// The cells of a row of a table, in which `\|` is a `|`. Only spaces are
/// trimmed: a key can arrive as a no-break space (Alt+Space on the Mac).
fn cells(line: &str) -> Vec<String> {
    let Some(line) = line.strip_prefix("| ").and_then(|l| l.strip_suffix(" |")) else {
        return Vec::new();
    };
    let cells = line.split(" | ");
    cells
        .map(|c| c.trim_matches(' ').replace("\\|", "|"))
        .collect()
}

/// The system and terminal, as far as they say: no names of people or
/// machines.
fn about(reports: Reports) -> Vec<String> {
    let var = |v: &str| std::env::var(v).ok().filter(|s| !s.is_empty());
    let mut terminal: Vec<String> = ["TERM_PROGRAM", "TERM_PROGRAM_VERSION", "TERM"]
        .into_iter()
        .filter_map(var)
        .collect();
    for (v, name) in [
        ("WT_SESSION", "Windows Terminal"),
        ("TMUX", "in tmux"),
        ("SSH_CONNECTION", "over ssh"),
    ] {
        if var(v).is_some() {
            terminal.push(name.into());
        }
    }
    if terminal.is_empty() {
        terminal.push("unknown".into());
    }
    let keys = match reports {
        Reports::Bytes => "control characters and escape sequences",
        Reports::Keys => "the kitty protocol",
        Reports::Console => "the Windows console",
    };
    vec![
        format!(
            "System: {} {}",
            std::env::consts::OS,
            std::env::consts::ARCH
        ),
        format!("Terminal: {}", terminal.join(", ")),
        format!("Keys come by: {keys}"),
    ]
}

/// New: `--update-key-report`: writes a report again for the bindings as
/// they are, keeping its terminal's results, its lines about the terminal
/// and what it received (the user's, 2026-12-29). Returns what to say.
pub fn update(editor: &Editor, bindings: &str, path: &Path) -> Result<String, String> {
    let shown = path.display();
    let text = std::fs::read_to_string(path).map_err(|e| format!("can't read {shown}: {e}"))?;
    let report = updated(editor, bindings, &text).map_err(|e| format!("{shown} {e}"))?;
    std::fs::write(path, &report).map_err(|e| format!("can't write {shown}: {e}"))?;
    let lost = report
        .lines()
        .find(|l| l.starts_with("With no key that works here"));
    let lost = lost.map_or("every key has another that works".into(), |l| {
        l.trim_end_matches(':').to_string()
    });
    Ok(format!("{shown}: {lost}."))
}

/// A report written again for the bindings as they are.
fn updated(editor: &Editor, bindings: &str, text: &str) -> Result<String, String> {
    if !text.starts_with(HEADING) {
        return Err("isn't a key test's results".into());
    }
    // The lines about the terminal: the list after the heading, but the
    // bindings', which are these now.
    let head = text.lines().skip(1).skip_while(|l| l.is_empty());
    let about: Vec<String> = head
        .map_while(|l| l.strip_prefix("- "))
        .filter(|l| !l.starts_with("Bindings: ") && *l != UPDATED)
        .map(String::from)
        .collect();
    let mut test = Test::new(editor.keys_used(), bindings, about);
    test.uses = editor.key_uses();
    test.updated = true;
    test.read(text)?;
    test.log = received(text);
    Ok(test.report())
}

/// The last things received, as a report has them.
fn received(text: &str) -> Vec<String> {
    let section = text.split("\n## The last things received\n").nth(1);
    let lines = section.into_iter().flat_map(|s| s.lines());
    lines
        .filter_map(|l| l.strip_prefix("- "))
        .map(String::from)
        .collect()
}

/// Runs the test on a terminal that's set up, keeping the results in `path`
/// after every key, as one may close the terminal. Returns what to say after.
pub fn run(
    editor: &Editor,
    bindings: &str,
    path: &Path,
    reports: Reports,
) -> Result<String, String> {
    let mut test = Test::new(editor.keys_used(), bindings, about(reports));
    test.uses = editor.key_uses();
    let shown = path.display();
    match std::fs::read_to_string(path) {
        Ok(text) => test.read(&text).map_err(|e| format!("{shown} {e}"))?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("can't read {shown}: {e}")),
    }
    let save = |test: &Test| {
        std::fs::write(path, test.report()).map_err(|e| format!("can't write {shown}: {e}"))
    };
    // Better now than after the first key.
    save(&test)?;
    if !test.finished() {
        ask(&mut test, reports, save)?;
    }
    Ok(format!("{}\nThe results are in {shown}.", test.summary()))
}

fn ask(
    test: &mut Test,
    reports: Reports,
    save: impl Fn(&Test) -> Result<(), String>,
) -> Result<(), String> {
    let failed = |e: io::Error| e.to_string();
    let mut last = Instant::now();
    let mut since = || {
        let before = std::mem::replace(&mut last, Instant::now());
        before.elapsed()
    };
    let mut keys = input::Events::default();
    loop {
        draw(test).map_err(failed)?;
        let event = keys.read(reports).map_err(failed)?;
        test.received(&what(&event), since());
        match event {
            // A key held down isn't an answer to the next.
            Event::Key(e) if e.kind == KeyEventKind::Press => {
                let mut events = vec![e];
                // One key can arrive as several: Esc, then the rest.
                while keys.poll(Duration::from_millis(50)).map_err(failed)? {
                    let event = keys.read(reports).map_err(failed)?;
                    test.received(&what(&event), since());
                    if let Event::Key(e) = event
                        && e.kind == KeyEventKind::Press
                    {
                        events.push(e);
                    }
                }
                let next = test.pressed(&events, reports);
                save(test)?;
                if next == Next::Stop {
                    return Ok(());
                }
            }
            Event::FocusGained | Event::FocusLost => {
                let named = match event {
                    Event::FocusGained => Named::FocusGained,
                    _ => Named::FocusLost,
                };
                test.focus(Key::Named(named));
                save(test)?;
                if test.finished() {
                    return Ok(());
                }
            }
            Event::Paste(_) => {
                test.answer(Outcome::Other("a paste".into(), "Paste".into()));
                save(test)?;
                if test.finished() {
                    return Ok(());
                }
            }
            _ => {}
        }
    }
}

fn draw(test: &Test) -> io::Result<()> {
    let (width, height) = crossterm::terminal::size().unwrap_or((80, 24));
    let mut out = io::stdout();
    queue!(out, cursor::Hide, Clear(ClearType::All))?;
    let lines = test.lines(width as usize, height as usize);
    for (row, (line, bold)) in lines.iter().enumerate() {
        queue!(out, cursor::MoveTo(0, row as u16))?;
        if *bold {
            queue!(out, SetAttribute(Attribute::Bold))?;
        }
        queue!(out, Print(line), SetAttribute(Attribute::Reset))?;
    }
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyModifiers;

    fn test() -> Test {
        let used = [
            ("<A-z>", "Windows"),
            ("^H", "Delete a word"),
            ("<A-k>", "Up"),
        ];
        let key = |s: &str| zilch_core::bindings::parse_notation(s)[0];
        let used = used.map(|(k, t)| (key(k), t.to_string())).to_vec();
        Test::new(used, "new", vec!["Terminal: this".into()])
    }

    fn press(t: &mut Test, code: KeyCode, mods: KeyModifiers) -> Next {
        t.pressed(&[KeyEvent::new(code, mods)], Reports::Bytes)
    }

    const NONE: KeyModifiers = KeyModifiers::NONE;
    const ALT: KeyModifiers = KeyModifiers::ALT;

    #[test]
    fn keys_have_names_of_their_own() {
        // The report is read back by them.
        let t = test();
        for (n, i) in t.items.iter().enumerate() {
            assert!(
                t.items[n + 1..].iter().all(|j| j.name != i.name),
                "{}",
                i.name
            );
        }
        let names: Vec<&str> = t.items.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(names[..4], ["Ctrl+H", "Alt+K", "Alt+Z", "Ctrl+A"]);
        for n in [
            "Ctrl+Space",
            "Ctrl+\\",
            "Alt+Shift+K",
            "Ctrl+Alt+C",
            "Alt+|",
            "Shift+Tab",
        ] {
            assert!(names.contains(&n), "{n}");
        }
        for n in [
            "Ctrl+Alt+Delete",
            "Alt+F4",
            "Ctrl+F4",
            "Alt+Tab",
            "Esc",
            "Ctrl+M",
        ] {
            assert!(!names.contains(&n), "{n}");
        }
    }

    #[test]
    fn presses_are_recorded() {
        let mut t = test();
        // Ctrl+H often is Backspace, so here that's an answer.
        press(&mut t, KeyCode::Backspace, NONE);
        assert_eq!(t.note, "Ctrl+H arrives as Backspace");
        press(&mut t, KeyCode::Char(' '), NONE);
        assert_eq!(t.note, "Alt+K sends nothing");
        // Here it goes back.
        press(&mut t, KeyCode::Backspace, NONE);
        assert_eq!(t.items[t.at].name, "Alt+K");
        press(&mut t, KeyCode::Char('k'), ALT);
        assert_eq!(t.note, "Alt+K works");
        // A terminal that splits it.
        let esc = KeyEvent::new(KeyCode::Esc, NONE);
        let z = KeyEvent::new(KeyCode::Char('z'), NONE);
        assert_eq!(t.pressed(&[esc, z], Reports::Bytes), Next::Ask);
        assert_eq!(t.note, "Alt+Z arrives as Esc then z");
        assert_eq!(t.items[t.at].name, "Ctrl+A");
        press(&mut t, KeyCode::Tab, NONE);
        assert_eq!(t.items[t.at].name, "Alt+A");
        assert_eq!(press(&mut t, KeyCode::Esc, NONE), Next::Stop);
        let summary = t.summary();
        assert!(summary.starts_with("Keys `new` uses: 1 work, of 3 tried (there are 3)."));
        assert!(
            summary.contains("- Alt+Z arrives as Esc then z (Windows)\n"),
            "{summary}"
        );
        assert!(!summary.contains("Alt+K"), "{summary}");
    }

    #[test]
    fn every_key_can_be_gone_back_from() {
        let mut t = test();
        for at in 1..t.items.len() {
            (t.at, t.redo_to) = (at, 0);
            let help = t.lines(80, 24).pop().unwrap().0;
            let [back, skip, stop] = own_keys(t.items[at].key);
            let keys = format!("{back}: back a key   {skip}: next group   {stop}: stop");
            assert!(help.starts_with(&keys), "{help}");
            press(&mut t, back, NONE);
            assert_eq!(t.at, at - 1);
        }
        // Backspace asked for, and pressed, is the answer.
        let at = t.items.iter().position(|i| i.name == "Backspace").unwrap();
        t.at = at;
        press(&mut t, KeyCode::Backspace, NONE);
        assert_eq!(t.note, "Backspace works");
        // `b` goes back past it.
        t.at = at;
        press(&mut t, KeyCode::Char('b'), NONE);
        assert_eq!(t.at, at - 1);
        let tab = t.items.iter().position(|i| i.name == "Tab").unwrap();
        assert_eq!(own_keys(t.items[tab].key)[1], KeyCode::Char('n'));
    }

    #[test]
    fn keys_gone_back_over_are_asked_for_again() {
        let mut t = test();
        let at = |t: &Test| t.items[t.at].name.clone();
        for _ in 0..8 {
            press(&mut t, KeyCode::Char(' '), NONE);
        }
        assert_eq!(at(&t), "Ctrl+F");
        for _ in 0..4 {
            press(&mut t, KeyCode::Backspace, NONE);
        }
        assert_eq!(at(&t), "Ctrl+B");
        assert_eq!(t.note, "Back to Ctrl+B, which sends nothing");
        let ctrl = KeyModifiers::CONTROL;
        for (c, next) in [
            ('b', "Ctrl+C"),
            ('c', "Ctrl+D"),
            ('d', "Ctrl+E"),
            ('e', "Ctrl+F"),
        ] {
            press(&mut t, KeyCode::Char(c), ctrl);
            assert_eq!(at(&t), next);
        }
        // Or only some of them.
        for _ in 0..3 {
            press(&mut t, KeyCode::Backspace, NONE);
        }
        press(&mut t, KeyCode::Char('c'), ctrl);
        assert_eq!(at(&t), "Ctrl+D");
        let help = t.lines(80, 24).pop().unwrap().0;
        assert!(help.contains("Tab: on to Ctrl+F "), "{help}");
        press(&mut t, KeyCode::Tab, NONE);
        assert_eq!(at(&t), "Ctrl+F");
        assert!(t.items[t.at - 1].outcome == Some(Outcome::Works));
        // Then it's the next group again.
        assert!(t.lines(80, 24).pop().unwrap().0.contains("Tab: next group"));
    }

    /// Focus answers only when it's asked for, losing it then gaining it;
    /// while keys are asked for, switching away is only logged.
    #[test]
    fn focus_is_asked_for_by_switching_away_and_back() {
        let mut t = test();
        let lost = Key::Named(Named::FocusLost);
        let gained = Key::Named(Named::FocusGained);
        t.focus(lost);
        assert!(t.items.iter().all(|i| i.outcome.is_none()));
        t.at = t.items.iter().position(|i| i.key == lost).unwrap();
        assert_eq!(t.items[t.at + 1].key, gained);
        let screen = t.lines(80, 24);
        assert_eq!(
            screen[2].0,
            "Switch to another window or app, then come back: The terminal losing focus"
        );
        t.focus(lost);
        assert_eq!(t.items[t.at].key, gained);
        // Switching away again before coming back.
        t.focus(lost);
        assert_eq!(t.items[t.at].key, gained);
        t.focus(gained);
        let outcome = |k| t.items.iter().find(|i| i.key == k).unwrap().outcome.clone();
        assert_eq!(outcome(lost), Some(Outcome::Works));
        assert_eq!(outcome(gained), Some(Outcome::Works));
        // Where the terminal doesn't say, Space: sends nothing.
        let mut t = test();
        t.at = t.items.iter().position(|i| i.key == lost).unwrap();
        press(&mut t, KeyCode::Char(' '), NONE);
        assert_eq!(t.items[t.at - 1].outcome, Some(Outcome::Nothing));
        assert!(
            t.report()
                .contains("| The terminal losing focus | sends nothing |")
        );
    }

    #[test]
    fn going_on_past_a_key_that_did_nothing_is_pointed_out() {
        let mut t = test();
        t.at = t.items.iter().position(|i| i.name == "Alt+.").unwrap();
        press(&mut t, KeyCode::Char('/'), ALT);
        // Backspace as crossterm names it: Delete on a Mac, as its key says.
        let back = KeyCode::Backspace;
        assert_eq!(
            t.note,
            format!(
                "Alt+. arrives as Alt+/\nIf it did nothing and you went on: {back}, then Space."
            )
        );
        let lines = t.lines(80, 24);
        assert!(
            lines
                .iter()
                .any(|(l, _)| l.starts_with("If it did nothing and"))
        );
        // Something else is just recorded.
        press(&mut t, KeyCode::Char('x'), ALT);
        assert_eq!(t.note, "Alt+/ arrives as Alt+X");
    }

    #[test]
    fn a_report_is_gone_on_with() {
        let mut t = test();
        let bar = t.items.iter().position(|i| i.name == "Alt+|").unwrap();
        t.at = bar;
        press(&mut t, KeyCode::Char('|'), NONE);
        t.at = 0;
        press(&mut t, KeyCode::Char(' '), NONE);
        let report = t.report();
        t.received("Char('a') with Alt", Duration::from_millis(7));
        let log = t.report();
        assert!(log.ends_with("- asked for Alt+K, after 7 ms: Char('a') with Alt\n"));
        assert!(test().read(&log).is_ok());
        let mut again = test();
        again.read(&report).unwrap();
        assert_eq!(again.report(), report);
        assert_eq!(again.items[again.at].name, "Alt+K");
        assert!(
            again.note.contains("If Alt+K closed the terminal"),
            "{}",
            again.note
        );
        // With other bindings, the answers still count.
        let mut other = Test::new(Vec::new(), "mine", vec!["Terminal: this".into()]);
        other.read(&report).unwrap();
        assert_eq!(other.items[bar].outcome, t.items[bar].outcome);
        // Not over something else.
        assert!(again.read("# My notes\n").is_err());
        let mut elsewhere = Test::new(Vec::new(), "new", vec!["Terminal: that".into()]);
        assert!(elsewhere.read(&report).is_err());
    }

    #[test]
    fn the_screen_fits() {
        let mut t = test();
        for at in 0..t.items.len() {
            t.at = at;
            for (w, h) in [(80, 24), (40, 16)] {
                let lines = t.lines(w, h);
                assert!(lines.len() <= h);
                let name = &t.items[at].name;
                assert!(
                    lines.iter().any(|(l, _)| l.contains(&format!("> {name}"))),
                    "{name}"
                );
                assert!(lines[lines.len() - 1].0.contains(": back a key"));
            }
        }
    }

    /// The test with `default`'s keys, these answered.
    fn of_default(answers: &[(&str, Outcome)]) -> Test {
        let mut e = Editor::new(80, 24);
        let source = zilch_core::md_bindings::built_in("default").unwrap();
        e.load_markdown_bindings("default", source);
        let about = vec!["Terminal: this".into()];
        let mut t = Test::new(e.keys_used(), "default", about);
        t.uses = e.key_uses();
        for i in &mut t.items {
            let answer = answers.iter().find(|(n, _)| *n == i.name);
            i.outcome = Some(answer.map_or(Outcome::Works, |(_, o)| o.clone()));
        }
        t
    }

    /// A key that doesn't work says which keys do what it does there, and
    /// the summary counts what's left with none, menus aside (the user's,
    /// 2026-12-29).
    #[test]
    fn keys_that_don_t_work_name_those_that_do_the_same() {
        let page_down = Outcome::Other("Page Down".into(), "PageDown".into());
        let t = of_default(&[
            ("Ctrl+Shift+Home", Outcome::Nothing),
            ("Ctrl+Up", Outcome::Nothing),
            ("Alt+Z", Outcome::Nothing),
            ("Alt+Shift+Z", Outcome::Nothing),
            ("Alt+=", Outcome::Nothing),
            ("Ctrl+Shift+K", page_down),
        ]);
        let s = t.summary();
        let has = |line: &str| assert!(s.contains(line), "{line}\n\n{s}");
        has("- Ctrl+Shift+Home sends nothing (Select: top of the file): Alt+Shift+H works\n");
        // Menus aside: Ctrl+Up's is in the Move menu.
        has("- Ctrl+Up sends nothing (Scroll the text down one line): no other key\n");
        // Another key that stands for it, and control mode's letter.
        has("- Alt+Z sends nothing (Opens a menu: Zilch): z and Alt+X work\n");
        // Covered in some modes only.
        has("(Save the current location): = works, but no key in insert mode\n");
        // Alt+Shift+Z is Alt+Z's click too.
        has("- Alt+Shift+Z sends nothing (This menu): z and Alt+X work\n");
        has("- Ctrl+Shift+K arrives as Page Down (Delete the line): Ctrl+D works\n");
        has("Of the 6 keys it uses that don't work here, 4 have another");
        has("With no key that works here, 2 things:\n\n");
        has("- Scroll the text down one line (Ctrl+Up sends nothing)\n");
        has("- Save the current location (Alt+= sends nothing, in insert mode)\n");
        has("as they arrive as it: Ctrl+Shift+K (as Page Down).\n");
    }

    /// A report brought up to date keeps the terminal's lines, results and
    /// what it received, and says which keys used now weren't tried.
    #[test]
    fn a_report_is_brought_up_to_date() {
        let mut t = of_default(&[("Ctrl+Up", Outcome::Nothing)]);
        t.uses.clear();
        let alt_n = t.items.iter().position(|i| i.name == "Alt+N").unwrap();
        t.items[alt_n].outcome = None;
        t.received("Char('a') with Alt", Duration::from_millis(7));
        // A key no longer asked for.
        let row = "| Ctrl+Shift+2 | arrives as Ctrl+Space | Char(' ') with Control |  |";
        let old = t.report().replace("Terminal: this", "Terminal: that");
        let old = old.replace("\n## The last", &format!("{row}\n\n## The last"));
        let mut e = Editor::new(80, 24);
        let source = zilch_core::md_bindings::built_in("default").unwrap();
        e.load_markdown_bindings("default", source);
        let new = updated(&e, "default", &old).unwrap();
        assert!(new.contains("- Terminal: that\n"), "{new}");
        assert!(new.contains(&format!("- {UPDATED}\n- Bindings: default\n")));
        assert!(new.contains("Ctrl+Up sends nothing (Scroll the text down one line): no other"));
        assert!(new.contains("\nNot tried here, as they weren't used then: Alt+N.\n"));
        assert!(new.ends_with("after 7 ms: Char('a') with Alt\n"), "{new}");
        assert!(
            new.contains(&format!("## Keys no longer asked for\n\n| Key | | Terminal sent | Used for then |\n|---|---|---|---|\n{row}\n")),
            "{new}"
        );
        // Again, the same.
        assert_eq!(updated(&e, "default", &new).unwrap(), new);
        // A key that arrived as a no-break space keeps it.
        let cells = cells("| Alt+Space | arrives as \u{a0} | Char('\\u{a0}') |  |");
        assert_eq!(cells[1], "arrives as \u{a0}");
        assert!(updated(&e, "default", "# Notes\n").is_err());
    }

    #[test]
    fn the_built_in_set_s_keys_are_found() {
        for (name, some) in [("default", "Alt+Shift+E"), ("default", "Ctrl+S")] {
            let mut e = Editor::new(80, 24);
            let source = zilch_core::md_bindings::built_in(name).unwrap();
            e.load_markdown_bindings(name, source);
            let t = Test::new(e.keys_used(), name, Vec::new());
            let of_it = |i: &&Item| i.used.is_some();
            assert!(
                t.items.iter().filter(of_it).any(|i| i.name == some),
                "{name}"
            );
            assert!(
                t.items
                    .iter()
                    .filter(of_it)
                    .all(|i| !i.name.contains("lick"))
            );
        }
    }
}
