//! The menu of keys (new): while a key that begins longer sequences waits
//! for the next (`Alt+W`), a list of those that can follow pops up after the
//! time the map's `menu=` says, or at once if a macro typed the key. It
//! floats over the windows, next to the cursor or the click. The
//! next key works as it does without it; or one is picked with the arrow
//! keys and Return, or the mouse (plan section 3.8). A question's answers can
//! have one too, and files' names theirs (`file_list`).

mod file_list;

use crate::bindings::{Action, Lookup};
use crate::editor::{Editor, Input, Origin};
use crate::help::{key_label, sequence};
use crate::keys::{Area, Key, Mods, Named};
use crate::mouse::{Button, Mouse, MouseKind};
use crate::screen::{Row, Style, lay_over, row_of};
use file_list::FileList;
use unicode_width::UnicodeWidthStr;

/// The narrowest a column of the menu gets, if there's more than one, and
/// the widest its descriptions do.
const COLUMN: usize = 36;
const TEXT: usize = 48;
/// The widest keys get by sharing a line, as that narrows the descriptions
/// of them all.
const KEYS: usize = 12;
/// Something that can come next.
#[derive(Debug, Clone)]
struct Entry {
    /// The keys that do it; the first is the one picked.
    keys: Vec<Key>,
    label: String,
    /// What it does, in full; the menu shows the first sentence.
    text: String,
    /// In a button's menu, a key that does it without the menu, shown at
    /// the end: F4, ^S.
    shortcut: String,
    /// New (the user's, 2026-12-24): every such key, for the message line
    /// when there's more than the one shown.
    every: Vec<String>,
    /// A capital that selects what it moves by, which a Shift+click picks:
    /// "(shift selects)" (the user's, 2026-12-30).
    shifted: Option<Key>,
}

impl Entry {
    /// Its keys, as many as fit in `room` columns, in order, for the
    /// menu's right edge: "Alt++, Alt+Page Up".
    fn keys_fitting(&self, room: usize) -> String {
        let mut out = String::new();
        for k in &self.every {
            let next = match out.is_empty() {
                true => k.clone(),
                false => format!("{out}, {k}"),
            };
            if next.width() > room {
                break;
            }
            out = next;
        }
        out
    }

    /// Whether it leads to a menu of its own (`m…`).
    fn leads_on(&self) -> bool {
        self.label.ends_with('…')
    }
}

#[derive(Debug)]
pub(crate) struct Menu {
    /// The keys typed so far, as help writes them.
    title: String,
    entries: Vec<Entry>,
    selected: usize,
    /// None is yet: it's from a click that does nothing a second time, while
    /// the first of the others' is what theirs does.
    unselected: bool,
    /// Where the click that opened it was.
    clicked: Option<(usize, usize)>,
    /// The place in it (row and column) the pointer was last on, if it was:
    /// only moving to another selects, so the wheel isn't undone by the
    /// pointer drifting.
    hovered: Option<(usize, usize)>,
    place: Place,
    /// For a menu of the answers to a question.
    choices: Option<Choices>,
}

/// A menu's entry that opened another menu: Left from that one's first level
/// goes back to it, with the entry selected (the user's, 2026-12-29).
#[derive(Debug)]
pub(crate) struct MenuFrom {
    /// The keys of the entry, the menu's and its own.
    keys: Vec<Key>,
    /// The first key of the menu it opened, once a click's (`%click`).
    opened: Key,
    /// Where the click that opened the first menu was.
    clicked: Option<(usize, usize)>,
    /// In a macro being remembered, how much there was with the entry's key.
    recorded: Option<usize>,
}

/// A menu of the answers to the question at the prompt, which stays there:
/// what's typed goes in it, and selects the first answer it begins.
#[derive(Debug)]
struct Choices {
    /// What was typed when the selection last followed it.
    typed: String,
    /// It begins none of them, so none is selected.
    no_match: bool,
    /// In a macro being remembered, where the keys that asked start and end.
    asked: (usize, usize),
    /// It's a list of files, or of buffers: what's typed narrows it, and it
    /// puts what's picked in the prompt, rather than answering.
    files: Option<FileList>,
    /// New: it's `\?`'s menu of characters, with no question.
    characters: Option<Characters>,
}

/// New: `\?`'s menu of characters (characters.rs; the user's,
/// 2027-01-01), in insert mode or at a prompt: what's typed is its own,
/// narrowing it to those whose names have each word, and what's picked is
/// typed where `\?` was.
#[derive(Debug)]
struct Characters {
    typed: String,
    all: Vec<Entry>,
}

/// The menu of characters' title, before what's typed.
const CHARACTERS: &str = "Character";

/// The title of the menu after insert-mode `\`.
const TEMPLATES: &str = "Template (\\)";

/// Where the menu is, inside its border: the entries go down the first
/// column, then the next.
#[derive(Clone, Copy, Debug, Default)]
struct Place {
    top: usize,
    left: usize,
    rows: usize,
    columns: usize,
    /// The width of a column.
    width: usize,
}

impl Place {
    fn holds(&self) -> usize {
        (self.rows * self.columns).max(1)
    }

    /// The width, with the border.
    fn across(&self) -> usize {
        self.width * self.columns + 2
    }
}

impl Editor {
    /// Whether menus pop up by themselves, in maps that have them (`menu`):
    /// the command line's choice. If not, only when asked for, by a click.
    pub fn set_menus_pop_up(&mut self, on: bool) {
        self.menus_pop_up = on;
    }

    /// After each key: a sequence begun by a typed key has its menu, at
    /// once, or if the menu is up already, changed to what follows now.
    pub(crate) fn prefix_changed(&mut self, typed: bool) {
        // A menu of answers is the prompt's, and goes with it.
        if self.menu.as_ref().is_some_and(|m| m.choices.is_some()) {
            return;
        }
        let up = self.menu.take();
        self.menu_clicked = up.as_ref().and_then(|m| m.clicked);
        if typed && !self.prefix.is_empty() && self.bindings.settings(self.mode).menu {
            match up {
                Some(menu) => self.open_menu(menu.clicked),
                // A button's key has its menu by the button.
                None if self.menus_pop_up => {
                    let at = self.clicked.filter(|_| begun_by_click(&self.prefix));
                    self.open_menu(at);
                }
                None => {}
            }
        }
    }

    /// A macro has ended partway through a command (`<A-w>`): the keys are
    /// as good as typed, and their menu opens without a wait.
    pub(crate) fn macro_left_prefix(&mut self) {
        self.prefix_typed = true;
        // A macro being remembered has no clicks in it, so it gets the keys.
        if let (Some(rec), Some(_)) = (&mut self.recording, self.clicked) {
            self.recorded_before = rec.len();
            rec.extend(self.prefix.iter().map(|&k| Input::Key(k, Origin::Typed)));
        }
        // With `--no-popup-menu`, only from a click, or a menu that's up.
        let wanted = self.menus_pop_up || self.clicked.is_some() || self.menu_from.is_some();
        if self.bindings.settings(self.mode).menu && wanted {
            // A button's menu, from its key in the macro, by the button, if
            // a click opened the menu it's from; else by the cursor (the
            // user's, 2027-01-01).
            let button = match self.prefix.first() {
                Some(&Key::Named(Named::Mouse(area, _))) if self.menu_clicked.is_some() => {
                    self.button_place(area)
                }
                _ => None,
            };
            self.open_menu(self.clicked.or(button));
        }
    }

    /// Forgets the keys of a sequence half typed, in a macro being
    /// remembered too.
    pub(crate) fn cancel_prefix(&mut self) {
        if self.prefix.is_empty() {
            return;
        }
        if let Some(rec) = &mut self.recording {
            rec.truncate(self.recorded_before);
        }
        self.menu_from = None;
        self.prefix.clear();
        self.prefix_changed(false);
    }

    /// For the action the keys typed (`Alt+Z w`) are bound to: if they're a
    /// menu's entry and it's a macro that opens a menu, the way back.
    pub(crate) fn menu_entry_opens(&self, action: &Action) -> Option<MenuFrom> {
        if self.prefix.len() < 2 || !self.menu_of_keys_up() {
            return None;
        }
        self.opens_menu(action)?;
        let Action::Macro(n) = action else {
            return None;
        };
        let first = *self.bindings.macros.get(n)?.first()?;
        Some(MenuFrom {
            keys: self.prefix.clone(),
            opened: self.bindings.click_for(first).unwrap_or(first),
            clicked: self.menu.as_ref().and_then(|m| m.clicked),
            recorded: self.recording.as_ref().map(Vec::len),
        })
    }

    /// Left from the first level of a menu an entry opened: back to the
    /// entry's menu, with the entry selected, as if its key hadn't been typed.
    fn menu_return(&mut self) -> bool {
        let Some(from) = self
            .menu_from
            .take_if(|f| self.prefix.first() == Some(&f.opened))
        else {
            return false;
        };
        let Some((&key, menu)) = from.keys.split_last() else {
            return false;
        };
        if let (Some(rec), Some(n)) = (&mut self.recording, from.recorded) {
            rec.truncate(n.saturating_sub(1));
        }
        self.prefix = menu.to_vec();
        self.prefix_typed = true;
        self.prefix_changed(false);
        self.open_menu(from.clicked);
        if let Some(menu) = &mut self.menu {
            let from = |e: &Entry| e.keys.iter().any(|k| k.folded() == key.folded());
            menu.selected = menu.entries.iter().position(from).unwrap_or(0);
            menu.unselected = false;
        }
        true
    }

    /// Whether a menu of keys is up, not a prompt's list of answers.
    pub(crate) fn menu_of_keys_up(&self) -> bool {
        self.menu.as_ref().is_some_and(|m| m.choices.is_none())
    }

    pub(crate) fn open_menu(&mut self, clicked: Option<(usize, usize)>) {
        // After `r` in the Macros menu, only a digit: no menu.
        let mut following = self
            .bindings
            .following(self.mode, &self.prefix)
            .into_iter()
            .peekable();
        let renaming = following.peek().is_some()
            && following.all(|(_, _, a)| matches!(a, Action::UdkReplace(_)));
        if renaming {
            self.menu = None;
            self.message = "Rename macro 0 to which, 1 to 9?".into();
            return;
        }
        let entries = self.menu_entries();
        let typed = &self.prefix;
        let title = match self.bindings.menu_name(&self.prefix) {
            Some(name) if begun_by_click(&self.prefix) => {
                let several = self.panes_of(self.current).len() > 1;
                let name = name.replace("{window}", if several { "pane" } else { "window" });
                let name = name.replace("{file}", self.file_or_buffer());
                // With the keys that open it too: the click's, then any
                // after it, for a menu within it.
                match self.bindings.keys_for_click(self.prefix[0]) {
                    Some(keys) => {
                        let keys = [&keys, &self.prefix[1..]].concat();
                        format!("{name} ({})", sequence(&keys))
                    }
                    None => name,
                }
            }
            Some(name) => format!("{name} ({})", sequence(typed)),
            None => sequence(typed),
        };
        // Nothing's selected, so Return does nothing, unless its key or
        // click again does something: then that's selected, the first.
        let unselected = !self.second_click_does();
        self.menu = (!entries.is_empty()).then(|| Menu {
            title,
            entries,
            selected: 0,
            unselected,
            clicked,
            hovered: None,
            place: Place::default(),
            choices: None,
        });
        self.place_menu();
    }

    /// Once there's no more input: the menu of answers, if the question at
    /// the prompt has them, its selection following what's typed. So a macro
    /// that gives the answer itself shows none.
    pub(crate) fn offer_choices(&mut self) {
        // The menu of characters has no question.
        if self.characters_up() {
            return;
        }
        let listed = self.prompt.as_ref().and_then(|p| p.folder.as_ref());
        if listed.is_some_and(|f| f.entries.is_some()) {
            self.offer_files();
            return;
        }
        let up = self.menu.as_ref().is_some_and(|m| m.choices.is_some());
        let Some(p) = self.prompt.as_ref().filter(|p| !p.choices.is_empty()) else {
            if up {
                self.menu = None;
            }
            return;
        };
        if !self.input.is_empty() {
            return;
        }
        let (typed, current, anywhere) = (p.answer(), p.current, p.anywhere);
        if !up {
            let entry = |text: &String| Entry {
                keys: Vec::new(),
                label: String::new(),
                text: text.clone(),
                shortcut: String::new(),
                every: Vec::new(),
                shifted: None,
            };
            let end = self.recording.as_ref().map_or(0, |r| r.len());
            // A click isn't in the macro.
            let start = match self.clicked {
                Some(_) => end,
                None => self.recorded_before.min(end),
            };
            self.menu = Some(Menu {
                title: p.label.split(" [").next().unwrap_or_default().to_string(),
                entries: p.choices.iter().map(entry).collect(),
                selected: p.current,
                unselected: false,
                clicked: self.clicked.or(self.menu_clicked),
                hovered: None,
                place: Place::default(),
                choices: Some(Choices {
                    typed: String::new(),
                    no_match: false,
                    asked: (start, end),
                    files: None,
                    characters: None,
                }),
            });
            self.place_menu();
        }
        let Some(menu) = &mut self.menu else {
            return;
        };
        let Some(choices) = &mut menu.choices else {
            return;
        };
        if choices.typed == typed {
            return;
        }
        let wanted = typed.trim().to_lowercase();
        let begins = |e: &Entry| e.text.to_lowercase().starts_with(&wanted);
        let words: Vec<&str> = wanted.split_whitespace().collect();
        let has = |e: &Entry| {
            let text = e.text.to_lowercase();
            words.iter().all(|w| text.contains(w))
        };
        let found = match wanted.is_empty() {
            true => Some(current),
            false if !anywhere => menu.entries.iter().position(begins),
            false if crate::preview::commits_back(&wanted).is_some() => None,
            false => menu.entries.iter().position(has),
        };
        choices.typed = typed;
        choices.no_match = found.is_none();
        menu.selected = found.unwrap_or(menu.selected);
    }

    /// Closes the menu of answers, and the question with it, quietly; a
    /// macro being remembered forgets it was asked.
    fn cancel_choices(&mut self) {
        let asked = self.menu.take().and_then(|m| m.choices).map(|c| c.asked);
        if let (Some(rec), Some((start, _))) = (&mut self.recording, asked) {
            rec.truncate(start);
        }
        if let Some(p) = self.prompt.take() {
            self.mode = p.return_mode;
        }
    }

    /// New: `\?`, in insert mode or at a prompt: the menu of characters.
    pub(crate) fn open_characters(&mut self) -> crate::commands::CommandResult {
        let entry = |c: &crate::characters::Character| Entry {
            keys: Vec::new(),
            label: String::new(),
            text: c.shown(),
            shortcut: String::new(),
            every: Vec::new(),
            shifted: None,
        };
        let all: Vec<Entry> = self.characters.iter().map(entry).collect();
        if all.is_empty() {
            return Err(crate::commands::CommandError::bell());
        }
        let end = self.recording.as_ref().map_or(0, |r| r.len());
        self.menu = Some(Menu {
            title: CHARACTERS.to_string(),
            entries: all.iter().map(Entry::clone).collect(),
            selected: 0,
            unselected: false,
            clicked: None,
            hovered: None,
            place: Place::default(),
            choices: Some(Choices {
                typed: String::new(),
                no_match: false,
                asked: (end, end),
                files: None,
                characters: Some(Characters {
                    typed: String::new(),
                    all,
                }),
            }),
        });
        self.place_menu();
        Ok(())
    }

    /// New (the user's, 2027-01-01): after insert-mode `\`, as a key that
    /// begins longer sequences has, a menu of what can follow: a backslash,
    /// the menu of characters, one by its code, and the language's
    /// templates, each by its first line.
    pub(crate) fn open_templates(&mut self) {
        if !(self.prefix_typed && self.menus_pop_up && self.bindings.settings(self.mode).menu) {
            return;
        }
        let entry = |key: char, text: String| Entry {
            keys: vec![Key::Char(key)],
            label: key_label(&Key::Char(key)),
            text,
            shortcut: String::new(),
            every: Vec::new(),
            shifted: None,
        };
        let mut entries = vec![
            entry('\\', "A backslash.".into()),
            entry('?', "A character from a menu of them.".into()),
            entry('0', "A character by its octal code: 0351 for é.".into()),
        ];
        let lang = self.language();
        for &k in &lang.template_keys {
            // Its first line as it is, not cut at a sentence's end (`1. …`).
            let line = crate::mappings::first_line(&lang.templates[&k]);
            entries.push(entry(k, line.replace(". ", ".\u{a0}")));
        }
        self.menu = Some(Menu {
            title: TEMPLATES.to_string(),
            entries,
            selected: 0,
            unselected: true,
            clicked: None,
            hovered: None,
            place: Place::default(),
            choices: None,
        });
        self.place_menu();
    }

    /// Whether the menu after insert-mode `\` is up.
    pub(crate) fn templates_up(&self) -> bool {
        (self.menu.as_ref()).is_some_and(|m| m.choices.is_none() && m.title == TEMPLATES)
    }

    /// Whether the menu of characters is up.
    pub(crate) fn characters_up(&self) -> bool {
        (self.menu.as_ref())
            .is_some_and(|m| m.choices.as_ref().is_some_and(|c| c.characters.is_some()))
    }

    /// A key while the menu of characters is up: all of them are its.
    pub(crate) fn character_key(&mut self, key: Key) -> bool {
        let Some(menu) = &mut self.menu else {
            return false;
        };
        let Some(chars) = menu.choices.as_mut().and_then(|c| c.characters.as_mut()) else {
            return false;
        };
        match key {
            Key::Char('\x1b') => self.menu = None,
            Key::Char('\r') => {
                let at = menu.selected;
                if at < menu.entries.len() {
                    self.pick_character(at);
                }
            }
            Key::Char('\x7f') => {
                chars.typed.pop();
                menu.narrow_characters();
            }
            Key::Char(c) if !c.is_control() => {
                chars.typed.push(c);
                menu.narrow_characters();
            }
            // With none listed, nothing to move to.
            _ if menu.entries.is_empty() => {}
            _ => {
                if let Some(to) = menu.moved(key) {
                    menu.selected = to;
                }
            }
        }
        true
    }

    /// The character of the entry `at` typed where `\?` was, as if typed
    /// there; in a macro being remembered, instead of the `\?`.
    fn pick_character(&mut self, at: usize) {
        let Some(menu) = self.menu.take() else {
            return;
        };
        let Some(c) = menu.entries.get(at).and_then(|e| e.text.chars().next()) else {
            return;
        };
        if let Some(rec) = &mut self.recording {
            let asked = [Key::Char('\\'), Key::Char('?')];
            let ends = rec.len() >= 2
                && (rec[rec.len() - 2..].iter())
                    .zip(asked)
                    .all(|(i, k)| matches!(i, Input::Key(key, _) if *key == k));
            if ends {
                rec.truncate(rec.len() - 2);
            }
        }
        self.input
            .push_back(Input::Key(Key::Char(c), Origin::Typed));
        self.process_input();
    }

    /// A key typed while a menu of answers is up, if it's the menu's.
    fn choice_key(&mut self, key: Key) -> bool {
        if self.characters_up() {
            return self.character_key(key);
        }
        if self.files_listed() {
            return self.file_key(key);
        }
        let Some(menu) = &mut self.menu else {
            return false;
        };
        let Some(choices) = &mut menu.choices else {
            return false;
        };
        match key {
            Key::Char('\x1b') => self.cancel_choices(),
            // An answer that isn't one of them is the prompt's to refuse.
            Key::Char('\r') if choices.no_match => return false,
            Key::Char('\r') => {
                let at = menu.selected;
                self.pick(at);
            }
            // Left out of the first column closes it, but not while there's
            // an answer to move back in.
            Key::Named(Named::Left) if menu.selected < menu.place.rows => {
                if !choices.typed.is_empty() {
                    return false;
                }
                self.cancel_choices();
            }
            _ => {
                let Some(to) = menu.moved(key) else {
                    return false;
                };
                menu.selected = to;
                self.forget_typed();
            }
        }
        true
    }

    /// The selection has been moved, so it's no longer what was typed.
    fn forget_typed(&mut self) {
        if let Some(choices) = self.menu.as_mut().and_then(|m| m.choices.as_mut()) {
            choices.typed.clear();
            choices.no_match = false;
            if let Some(p) = &mut self.prompt {
                p.end();
                p.kill_to_beginning();
            }
        }
    }

    /// What can follow, in the bindings file's order.
    fn menu_entries(&self) -> Vec<Entry> {
        // Each key, with the commands it leads to: one, unless it begins
        // longer sequences itself.
        type Found<'a> = (Key, bool, Vec<(&'a Action, Vec<Key>)>);
        let mut found: Vec<Found> = Vec::new();
        for (key, rest, action) in self.bindings.following(self.mode, &self.prefix) {
            // Nor is there any use in picking a key that's bound only to say
            // it can't do anything in readonly mode.
            if action.name() == "say_readonly" {
                continue;
            }
            // In the menu a click opens: not the click again, nor a preview
            // of what has none, nor Save as for a buffer with no file or a
            // preview, whose Save asks for a name, nor the language of a
            // preview, nor a diff of what has no file, nor git's.
            let left_out = match action.name().as_str() {
                "preview" => !self.can_preview(),
                // Of a file: this one's, or a diff's or a preview's.
                "diff_with_file" | "diff_with_git" => (self.source_of(self.buffer_id()))
                    .is_none_or(|s| self.buffers[s].path.is_none()),
                // With a diff here or beside it.
                "toggle_diff_view" | "reread_diff" | "next_change" | "previous_change"
                | "swap_diffs" => self.diff_window_for(self.current).is_none(),
                // Not of help, nor another text built in.
                "compare_with_file" | "compare_with_buffer" => {
                    self.source_of(self.buffer_id()).is_none()
                }
                "change_mappings" => self.in_preview(),
                // A diff's is its file's (the user's, 2026-12-31).
                "toggle_wrap" => self.in_preview() && !self.is_diff_window(self.current),
                // Only the one that changes something.
                "ogz_keys_on" => self.binding_option("ogz"),
                "ogz_keys_off" => !self.binding_option("ogz"),
                // Closing a pane, from a window with others; or a window, where
                // its `×` could.
                "delete_window" | "delete_other_panes" => self.panes_of(self.current).len() < 2,
                "delete_other_windows" => self.window_order.len() < 2,
                "delete_whole_window" => !self.window_closes(self.current),
                // What can't be made writable.
                "exit_readonly_mode" => self.in_preview() || self.in_special(),
                "write_named_file" | "revert_buffer" => {
                    self.in_preview() || self.buffers[self.buffer_id()].path.is_none()
                }
                _ => false,
            };
            if begun_by_click(&self.prefix) && (key.is_mouse() || left_out) {
                continue;
            }
            let keys = [self.prefix.as_slice(), &[key], &rest].concat();
            let command = (action, keys);
            match found.iter_mut().find(|(k, more, _)| *more && *k == key) {
                Some((_, _, commands)) => commands.push(command),
                None => found.push((key, !rest.is_empty(), vec![command])),
            }
        }
        // A menu within it where its `%menu` line puts it (the Zilch menu's
        // Editing and Macros, after the buttons' menus).
        let place = |key: Key| {
            let keys = [self.prefix.as_slice(), &[key]].concat();
            self.bindings.place_of(self.mode, &keys)
        };
        found.sort_by_key(|&(key, _, _)| place(key));
        let mut entries: Vec<Entry> = Vec::new();
        let mut last = None;
        let mut listed = Vec::new();
        // Macros 1 to 9, run and renamed, each one line, `1-9`; macro 0 has
        // its own, with F4 (the user's, 2026-12-27: those run were listed
        // only once they were made).
        let (mut runs, mut renames): (Option<usize>, Option<usize>) = (None, None);
        for (key, more, commands) in found {
            // Renaming macro 0, `r` and a digit: one line here, `r1-9`, and
            // no menu of its own (the user's, 2026-12-27).
            let digits = |c: &(&Action, Vec<Key>)| c.1.last().copied();
            if more
                && commands
                    .iter()
                    .all(|(a, _)| matches!(a, Action::UdkReplace(_)))
            {
                let (from, to) = (digits(&commands[0]), commands.last().and_then(digits));
                let range = match (from, to) {
                    (Some(a), Some(b)) => format!("{}-{}", key_label(&a), key_label(&b)),
                    _ => String::new(),
                };
                entries.push(Entry {
                    keys: vec![key],
                    label: format!("{}{range}", key_label(&key)),
                    text: self.menu_text(commands[0].0, &commands[0].1),
                    shortcut: String::new(),
                    every: Vec::new(),
                    shifted: None,
                });
                last = None;
                continue;
            }
            if more {
                let text = self.menu_group(key, &commands);
                let label = format!("{}…", key_label(&key));
                let keys = vec![key];
                let shortcut = String::new();
                entries.push(Entry {
                    keys,
                    label,
                    text,
                    shortcut,
                    every: Vec::new(),
                    shifted: None,
                });
                last = None;
                continue;
            }
            let (action, keys) = &commands[0];
            if let Action::Udk(1..) | Action::UdkReplace(_) = action {
                let line = match action {
                    Action::Udk(_) => &mut runs,
                    _ => &mut renames,
                };
                if let Some(e) = line.and_then(|i| entries.get_mut(i)) {
                    e.keys.push(key);
                    e.label = format!("{}-{}", key_label(&e.keys[0]), key_label(&key));
                    if let Action::Udk(_) = action {
                        e.text = format!("Run macro {}.", e.label.replace('-', " to "));
                    }
                    continue;
                }
                *line = Some(entries.len());
                let text = match action {
                    Action::Udk(n) => format!("Run macro {n}."),
                    _ => self.menu_text(action, keys),
                };
                entries.push(Entry {
                    keys: vec![key],
                    label: key_label(&key),
                    text,
                    shortcut: String::new(),
                    every: Vec::new(),
                    shifted: None,
                });
                last = None;
                continue;
            }
            // Keys in a row for one command share a line, if they're short.
            if last == Some(*action)
                && let Some(e) = entries.last_mut()
            {
                let keys = [e.keys.as_slice(), &[key]].concat();
                let shared = label(&keys);
                if shared.width() <= KEYS {
                    (e.keys, e.label) = (keys, shared);
                }
                continue;
            }
            // A capital that selects what the letter before it moves by goes
            // on its line, whose description says so (the original Zilch's
            // `h` and `H`, "shift selects").
            if let (Some(prev), Some(e)) = (last, entries.last_mut())
                && action.name() == format!("select_{}", prev.name())
                && let ([Key::Char(lower)], Key::Char(upper)) = (e.keys.as_slice(), key)
                && lower.is_ascii_lowercase()
                && lower.to_ascii_uppercase() == upper
            {
                e.shifted = Some(key);
                continue;
            }
            // Nor a second line for a command already on one (`Alt+Up` and
            // `Alt+Shift+Up`): the help has all its keys.
            if listed.contains(action) {
                continue;
            }
            listed.push(*action);
            last = Some(*action);
            let text = self.menu_text(action, keys);
            // A macro that opens a menu (the Editing menu's key, in the
            // Zilch menu's) leads to it, as a menu of its own does.
            if let Some(opens) = self.opens_menu(action) {
                entries.push(Entry {
                    keys: vec![key],
                    label: format!("{}…", key_label(&key)),
                    text,
                    // On the message line: too wide for the column. Not a
                    // button's click (`Alt+Z w`, the `—`'s), which is no key.
                    shortcut: String::new(),
                    every: opens.into_iter().collect(),
                    shifted: None,
                });
                continue;
            }
            let every = self.shortcuts(action);
            entries.push(Entry {
                keys: vec![key],
                label: key_label(&key),
                text,
                shortcut: every.first().cloned().unwrap_or_default(),
                every,
                shifted: None,
            });
        }
        entries
    }

    /// If a macro opens a menu, by its keys or the click they are
    /// (`%click`), the keys to say for it: none for a click.
    fn opens_menu(&self, action: &Action) -> Option<Option<String>> {
        let Action::Macro(n) = action else {
            return None;
        };
        let b = &self.bindings;
        let body = b.macros.get(n)?;
        let clicked: Vec<Key> = body.iter().map(|&k| b.click_for(k).unwrap_or(k)).collect();
        let opens = |keys: &[Key]| b.lookup(self.mode, keys) == Lookup::Prefix;
        let said = (!body.first().is_some_and(Key::is_mouse)).then(|| sequence(body));
        (opens(body) || opens(&clicked)).then_some(said)
    }

    /// The keys bound to the action that are typed and don't open a menu
    /// themselves, as help writes them; the first is shown in the menu.
    fn shortcuts(&self, action: &Action) -> Vec<String> {
        let b = &self.bindings;
        let menu = self.prefix.first();
        let typed = |keys: &&[Key]| {
            keys.first()
                .is_some_and(|k| !k.is_mouse() && b.click_for(*k).is_none() && Some(k) != menu)
        };
        let keys = b.keys_for_action(self.mode, action);
        let mut every: Vec<String> = Vec::new();
        for k in keys.filter(typed).map(sequence) {
            if !every.contains(&k) {
                every.push(k);
            }
        }
        every
    }

    fn menu_text(&self, action: &Action, keys: &[Key]) -> String {
        let name = action.name();
        // So do the diff's view and the Session log (the user's,
        // 2026-12-31).
        match name.as_str() {
            "toggle_diff_view" => {
                let side = (self.diff_window_for(self.current))
                    .is_some_and(|d| self.is_side_by_side(self.windows[d].buffer));
                return match side {
                    true => "Show the diff inline.".into(),
                    false => "Show the diff side by side.".into(),
                };
            }
            "toggle_session_shell" => {
                return match self.can_close_log() {
                    true => "Back from the Session log.".into(),
                    false => "Go to the Session log and its shell.".into(),
                };
            }
            _ => {}
        }
        // A toggle says which way it goes (the user's, 2026-12-31).
        if let Some((what, on, everywhere)) = self.toggle_state(&name) {
            let to = if on { "off" } else { "on" };
            let every = if everywhere { ", in every window" } else { "" };
            return format!("Turn {what} {to}{every}.");
        }
        let file = self.bindings_file.as_ref();
        let text = file.and_then(|f| f.describe(&name, keys));
        let text = text.unwrap_or_else(|| name.clone());
        let text = text.replace("{file}", self.file_or_buffer());
        // Short, on a click's menu; redoing says which (the user's,
        // 2026-12-31).
        if name == "preview" && begun_by_click(&self.prefix) {
            return "Open a preview.".into();
        }
        if name == "reread_diff" && begun_by_click(&self.prefix) {
            return match self.is_diff_window(self.current) {
                true => "Redo this diff.".into(),
                false => "Redo all diffs.".into(),
            };
        }
        // Shift+Left's says at its end that it selects, which the menu
        // hasn't room for.
        if name.starts_with("select_") && text.ends_with("Extends the selection.") {
            let mut rest = text.chars();
            let first = rest.next().map(|c| c.to_ascii_lowercase());
            return format!("Select: {}{}", String::from_iter(first), rest.as_str());
        }
        text
    }

    /// What a toggle turns on or off, whether it's on, and whether in every
    /// window.
    fn toggle_state(&self, name: &str) -> Option<(&'static str, bool, bool)> {
        let b = self.buffer_id();
        Some(match name {
            "toggle_line_numbers" => ("line numbers", self.line_numbers, true),
            "toggle_change_marks" => ("change marks", self.change_marks, true),
            // Only the current window's shows, and there's no room.
            "toggle_insert_line" => ("the insert line's highlight", self.insert_line, false),
            // A diff's is its file's.
            "toggle_wrap" => {
                let b = match self.is_diff_window(self.current) {
                    true => self.preview_source(b).unwrap_or(b),
                    false => b,
                };
                ("wrapping", self.buffers[b].wrap, false)
            }
            "toggle_buffer_case" => ("upper case", self.buffers[b].upper_case, false),
            "toggle_true_colour" => ("true colour", self.true_colour(), false),
            // Two commands, the one that changes something shown.
            "ogz_keys_on" | "ogz_keys_off" => (
                "OG Zilch control mode keys",
                self.binding_option("ogz"),
                false,
            ),
            _ => return None,
        })
    }

    /// What a key that leads to several commands is for: its name from
    /// `%menu`, or the description they share, or else the headings they're
    /// under, the one with the most first.
    fn menu_group(&self, key: Key, commands: &[(&Action, Vec<Key>)]) -> String {
        let keys = [self.prefix.as_slice(), &[key]].concat();
        if let Some(name) = self.bindings.menu_name(&keys) {
            return name.to_string();
        }
        let text = |(a, k): &(&Action, Vec<Key>)| self.menu_text(a, k);
        let first = text(&commands[0]);
        if commands.iter().all(|c| text(c) == first) {
            return first;
        }
        let mut headings: Vec<(&str, usize)> = Vec::new();
        for (action, keys) in commands {
            let file = self.bindings_file.as_ref();
            let Some(h) = file.and_then(|f| f.heading(&action.name(), keys)) else {
                continue;
            };
            match headings.iter_mut().find(|(x, _)| *x == h) {
                Some((_, n)) => *n += 1,
                None => headings.push((h, 1)),
            }
        }
        headings.sort_by_key(|&(_, n)| std::cmp::Reverse(n));
        let names: Vec<&str> = headings.iter().map(|&(h, _)| h).collect();
        names.join("; ")
    }

    /// A key typed while the menu is up, if it's one for moving in it,
    /// picking or closing it.
    pub(crate) fn menu_key(&mut self, key: Key) -> bool {
        if self.menu.as_ref().is_some_and(|m| m.choices.is_some()) {
            return self.choice_key(key);
        }
        // Esc, Enter with nothing selected, or Left from the first column
        // closes the menu after `\`, and the `\` is forgotten.
        let (unselected, first) = (self.menu.as_ref()).map_or((false, false), |m| {
            (m.unselected, m.selected < m.place.rows)
        });
        let closes = match key {
            Key::Char('\x1b') => true,
            Key::Char('\r') => unselected,
            Key::Named(Named::Left) => first,
            _ => false,
        };
        if self.templates_up() && closes {
            self.menu = None;
            self.read_next = None;
            return true;
        }
        if self.switch_menu(key) {
            return true;
        }
        let Some(menu) = &mut self.menu else {
            return false;
        };
        let (at, rows) = (menu.selected, menu.place.rows);
        match key {
            // From the first column, back to the menu this one came from,
            // or from the first menu, out, as Esc.
            Key::Named(Named::Left) if at < rows => {
                if self.prefix.len() > 1 {
                    self.menu_back();
                } else if !self.menu_return() {
                    self.cancel_prefix();
                }
            }
            Key::Char('\r') if !menu.unselected => self.pick(at),
            // Into the menu the entry leads to, as Return goes.
            Key::Named(Named::Right) if !menu.unselected && menu.entries[at].leads_on() => {
                self.pick(at)
            }
            Key::Char('\r' | '\x1b') => self.cancel_prefix(),
            _ => match menu.moved(key) {
                Some(to) => {
                    menu.selected = to;
                    menu.unselected = false;
                }
                None => return false,
            },
        }
        true
    }

    /// A key that doesn't go on with the keys typed, but begins longer
    /// sequences itself (`Ctrl+Alt+W` in the Editing menu): instead of them,
    /// at once, the menu of what can follow it.
    fn switch_menu(&mut self, key: Key) -> bool {
        let keys = [self.prefix.as_slice(), &[key]].concat();
        let ours = matches!(
            key,
            Key::Named(Named::Up | Named::Down | Named::Left | Named::Right)
                | Key::Named(Named::Home | Named::End | Named::PageUp | Named::PageDown)
                | Key::Char('\r' | '\x1b')
        );
        let alone = self.bindings.lookup(self.mode, &[key]) == Lookup::Prefix;
        if ours || !alone || self.bindings.lookup(self.mode, &keys) != Lookup::Unbound {
            return false;
        }
        // Its own key again closes it, as a button's does.
        if self.prefix == [key] {
            self.cancel_prefix();
            return true;
        }
        let clicked = self.menu.as_ref().and_then(|m| m.clicked);
        self.cancel_prefix();
        self.input.push_back(Input::Key(key, Origin::Typed));
        self.process_input();
        if !self.prefix.is_empty() {
            self.open_menu(clicked);
        }
        true
    }

    /// Forgets the last key typed, going back to the menu of what could
    /// follow those before it, with that key's entry selected.
    fn menu_back(&mut self) {
        let Some(key) = self.prefix.pop() else {
            return;
        };
        if let Some(rec) = &mut self.recording {
            rec.truncate(self.recorded_before);
            rec.extend(self.prefix.iter().map(|&k| Input::Key(k, Origin::Typed)));
        }
        self.open_menu(self.menu.as_ref().and_then(|m| m.clicked));
        if let Some(menu) = &mut self.menu {
            let from = |e: &Entry| e.keys.iter().any(|k| k.folded() == key.folded());
            menu.selected = menu.entries.iter().position(from).unwrap_or(0);
            menu.unselected = false;
        }
    }

    /// Goes on as if the entry's key had been typed.
    /// A Shift+click on an entry that selects with Shift: its capital, as
    /// if typed. Whether it had one.
    fn pick_shifted(&mut self, entry: usize) -> bool {
        let shifted = self
            .menu
            .as_ref()
            .and_then(|m| m.entries.get(entry)?.shifted);
        let Some(key) = shifted else {
            return false;
        };
        self.input.push_back(Input::Key(key, Origin::Typed));
        self.process_input();
        true
    }

    fn pick(&mut self, entry: usize) {
        if self.characters_up() {
            self.pick_character(entry);
            return;
        }
        if self.files_listed() {
            self.click_file(entry);
            return;
        }
        // An answer goes in the prompt, and in a macro being remembered, in
        // full, and then Return.
        if let Some(menu) = self.menu.take_if(|m| m.choices.is_some()) {
            let asked = menu.choices.map(|c| c.asked);
            if let (Some(e), Some(p)) = (menu.entries.get(entry), &mut self.prompt) {
                p.set_answer(&e.text);
                if let (Some(rec), Some((_, end))) = (&mut self.recording, asked) {
                    rec.truncate(end);
                    let keys = e.text.chars().map(Key::Char);
                    rec.extend(keys.map(|k| Input::Key(k, Origin::Typed)));
                }
                self.input
                    .push_back(Input::Key(Key::Char('\r'), Origin::Typed));
                self.process_input();
            }
            return;
        }
        if let Some(e) = self.menu.as_ref().and_then(|m| m.entries.get(entry)) {
            // Macros 1 to 9's line: which one is the next key (the user's,
            // 2026-12-27), as after `r`.
            if e.keys.len() > 1 && e.keys.iter().all(|k| matches!(k, Key::Char('1'..='9'))) {
                self.menu = None;
                self.message = "Run which macro, 1 to 9?".into();
                return;
            }
            self.input.push_back(Input::Key(e.keys[0], Origin::Typed));
            self.process_input();
        }
    }

    /// While the menu is up, a press on something else with a menu: this one
    /// closes, and that one opens at the same click.
    pub(crate) fn menu_for_another(&mut self, m: Mouse) -> bool {
        let Some(menu) = &self.menu else {
            return false;
        };
        let (row, col) = (m.row as usize, m.col as usize);
        if (m.kind, m.button) != (MouseKind::Press, Button::Left)
            || menu.choices.is_some()
            || self.prompt.is_some()
            || menu.covers(row, col)
        {
            return false;
        }
        let opened_by = match self.prefix.first() {
            Some(&Key::Named(Named::Mouse(area, _))) => Some((area, self.current)),
            _ => menu.clicked.map(|_| (Area::Menu, self.current)),
        };
        // The button it was opened from: that closes it, or clicks again.
        let at = self.menu_at(m.row, m.col);
        if at.is_some() && at == opened_by {
            return false;
        }
        // Anywhere else, it closes, and the click does what it does there
        // (the user's, 2026-12-31: it was lost, so it took another click
        // to go to another window); but a button with no menu, such as a
        // `×`, isn't pressed by a click that only meant to close it.
        let mut p = crate::mouse::Pointer {
            row,
            col,
            ..Default::default()
        };
        let area = self.hit(&mut p);
        self.last_press = None;
        self.cancel_prefix();
        at.is_some() || !area.is_button()
    }

    /// The mouse while the menu is up: the pointer selects, a click picks,
    /// and one elsewhere closes the menu and does nothing more, but on what
    /// has another menu (`menu_for_another`).
    pub(crate) fn menu_mouse(&mut self, m: Mouse) {
        let Some(menu) = &mut self.menu else {
            return;
        };
        let entry = menu.entry_at(m.row as usize, m.col as usize);
        match m.kind {
            MouseKind::Press => {
                // Not the first of a double-click on what's underneath.
                self.last_press = None;
                self.drag = None;
                if entry.is_none() && self.clicked_again(m) {
                    return;
                }
                let Some(menu) = &self.menu else {
                    return;
                };
                match entry {
                    Some(i) if m.button == Button::Left => {
                        if m.mods.has(Mods::CTRL) && self.add_file(i) {
                            self.process_input();
                        } else if !(m.mods.has(Mods::SHIFT) && self.pick_shifted(i)) {
                            self.pick(i);
                        }
                    }
                    _ if menu.choices.is_some() => self.cancel_choices(),
                    _ => self.cancel_prefix(),
                }
            }
            MouseKind::Move => {
                let at = menu.place_at(m.row as usize, m.col as usize);
                if at != menu.hovered
                    && let Some(i) = entry
                {
                    menu.selected = i;
                    menu.unselected = false;
                    menu.hovered = at;
                    // A list of files only shows where it is.
                    if menu.files().is_none() {
                        self.forget_typed();
                    }
                } else {
                    menu.hovered = at;
                }
            }
            MouseKind::ScrollUp | MouseKind::ScrollDown => {
                let last = menu.entries.len() - 1;
                let unselected = std::mem::take(&mut menu.unselected);
                menu.selected = match m.kind {
                    _ if unselected => 0,
                    MouseKind::ScrollUp => menu.selected.saturating_sub(1),
                    _ => (menu.selected + 1).min(last),
                };
                // The pointer is on what it was, not on what it's moving
                // away from.
                menu.hovered = menu.place_at(m.row as usize, m.col as usize);
                if menu.files().is_some() {
                    let at = menu.selected;
                    self.choose_file(at);
                } else {
                    self.forget_typed();
                }
            }
            _ => {}
        }
    }

    /// In the menu a click opened, the same click again, if that's bound to
    /// something.
    fn clicked_again(&mut self, m: Mouse) -> bool {
        let &[key @ Key::Named(Named::Mouse(area, _))] = &self.prefix[..] else {
            return false;
        };
        let again = m.button == Button::Left
            && self.second_click_does()
            && self.menu_at(m.row, m.col) == Some((area, self.current));
        if again {
            self.input.push_back(Input::Key(key, Origin::Typed));
            self.process_input();
        }
        again
    }

    /// Whether a second click does something, in the menu a click opened.
    fn second_click_does(&self) -> bool {
        matches!(self.prefix[..], [key] if matches!(
            self.bindings.lookup(self.mode, &[key, key]),
            Lookup::Found(_)
        ))
    }

    /// What the current buffer is called in a menu: `file`, or `buffer` if
    /// it has none, as previews, diffs, help and the buffer list are too
    /// (the user's, 2026-12-30: they were called that).
    fn file_or_buffer(&self) -> &'static str {
        match self.buffers[self.buffer_id()].path {
            Some(_) => "file",
            None => "buffer",
        }
    }

    /// Whether the current buffer has a preview, or is one.
    fn can_preview(&self) -> bool {
        let source = self.source_of(self.buffer_id());
        source.is_some_and(|s| self.languages[self.buffers[s].language].preview)
    }

    /// Works out where the menu goes: with all its entries showing, if they
    /// fit; then next to where you are, the click that opened it or else
    /// the cursor, just below its row or else just above, from its column,
    /// and not over that row if it can help it; then in the columns that cut
    /// the least off the descriptions; then covering as little as can be of
    /// the current window and its mode line.
    pub(crate) fn place_menu(&mut self) {
        if self.menu.is_none() {
            return;
        }
        let (cursor_col, cursor_row) = self.render_windows().1;
        let (first, height) = self.rows_of(self.current);
        let window = first..first + height + 1;
        let across = self.width as usize;
        // Not over the message line, and with a border of a row each way.
        let below = (self.height as usize).saturating_sub(1);
        let room = below.saturating_sub(2).max(1);
        // A list of files sits just above the question, its names under
        // the answer.
        let answer_at = self.prompt.as_ref().map(|p| p.label.width());
        let Some(menu) = &mut self.menu else {
            return;
        };
        let files = menu.files().is_some();
        let (row, col) = match answer_at {
            Some(at) if files => (below, at.saturating_sub(2)),
            _ => menu
                .clicked
                .unwrap_or((cursor_row as usize, cursor_col as usize)),
        };
        let n = menu.entries.len();
        let text = |e: &Entry| first_sentence(&e.text).width().min(TEXT);
        let longest = menu.entries.iter().map(text).max().unwrap_or(0);
        // Answers have no keys, and room for the title, and a list of files
        // for its hint.
        let listed = menu.files();
        let hint = listed.map_or(0, |f| f.hint_width(n) + 1);
        // A list of files that scrolls says which part shows in its title.
        let part = match listed {
            Some(_) if n > room => format!(" ({n}–{n} of {n})").width(),
            Some(f) => f.count(n).width(),
            None => 0,
        };
        let natural = match &menu.choices {
            Some(_) => longest.max(menu.title.width() + part + 2).max(hint) + 2,
            None => menu.keys_width() + longest + 4 + menu.shortcuts_width(),
        };
        // A menu of one column is wide enough for its title, which says the
        // keys that open it; one of more is wide anyway.
        let titled = menu.title.width() + 4;
        let inside = across.saturating_sub(2);
        // How much of the descriptions doesn't fit in a column this wide.
        let cut = |width: usize| -> usize {
            let room = width.saturating_sub(natural - longest);
            let over = |e: &Entry| text(e).saturating_sub(room);
            menu.entries.iter().map(over).sum()
        };
        // A button's menu never covers the button, which a second click
        // may be for: it scrolls instead.
        let button = menu.clicked.is_some() && !files;
        type Cost = (bool, bool, bool, usize, usize, usize, bool);
        let mut best: Option<(Cost, Place)> = None;
        // A list of files is one column, read down, scrolling if it must.
        let most = match files {
            true => 1,
            false => (inside / COLUMN).max(1),
        };
        // Its heights: all of it, as much as the room allows; for a
        // button's, also what fits above the button, and below.
        let heights = |columns: usize| {
            let all = n.div_ceil(columns).min(room);
            let above = row.saturating_sub(2);
            let under = below.saturating_sub(row + 3);
            let more = [above, under].into_iter();
            let more = more.filter(move |&r| button && r > 0 && r < all);
            std::iter::once(all).chain(more)
        };
        for (columns, rows) in (1..=most).flat_map(|c| heights(c).map(move |r| (c, r))) {
            let mut place = Place {
                rows,
                columns,
                width: match columns {
                    1 => natural.max(titled),
                    _ => natural,
                }
                .min(inside / columns),
                ..Place::default()
            };
            place.left = col.min(across.saturating_sub(place.across()));
            for top in 0..=below.saturating_sub(rows + 2) {
                place.top = top;
                let end = top + rows + 2;
                let over = end.min(window.end).saturating_sub(top.max(window.start));
                let (on_row, away) = if row < top {
                    (false, top - row - 1)
                } else if end <= row {
                    (false, row - end)
                } else {
                    (true, 0)
                };
                let cost = (
                    button && on_row,
                    rows * columns < n,
                    on_row,
                    away,
                    cut(place.width),
                    over * place.across(),
                    end <= row,
                );
                if best.is_none_or(|(b, _)| cost < b) {
                    best = Some((cost, place));
                }
            }
        }
        menu.place = best.map(|(_, p)| p).unwrap_or_default();
    }

    /// Draws the menu over the windows; the message line says in full what
    /// the selected entry does.
    pub(crate) fn draw_menu(&self, rows: &mut [Row], cursor: &mut (u16, u16)) {
        let Some(menu) = &self.menu else {
            return;
        };
        let p = menu.place;
        let across = p.across();
        let first = menu.first();
        let mut put = |row: usize, parts: &[(String, Style)]| {
            let parts: Vec<(&str, Style)> = parts.iter().map(|(t, s)| (t.as_str(), *s)).collect();
            let piece = row_of(&parts, across, Some(Style::Menu));
            if let Some(row) = rows.get_mut(row) {
                lay_over(row, p.left, &piece, across);
            }
        };
        let n = menu.entries.len();
        let part = if n > p.holds() {
            let last = (first + p.holds()).min(n);
            format!(" ({}–{last} of {n})", first + 1)
        } else {
            menu.files().map(|f| f.count(n)).unwrap_or_default()
        };
        // Without the name, if it doesn't fit; a folder, only its end.
        let mut title = format!(" {}{part} ", menu.title);
        if title.width() + 3 > across {
            let (keys, name) = menu.title.split_once(": ").unwrap_or((&menu.title, ""));
            let files = menu.files().is_some();
            let room = across.saturating_sub(keys.width() + part.width() + 8);
            let ends = name.char_indices().filter(|(_, c)| *c == '/');
            let end = ends.map(|(i, _)| &name[i..]).find(|e| e.width() <= room);
            title = match end {
                Some(end) if files && end.len() > 1 => format!(" {keys}: …{end}{part} "),
                _ => format!(" {keys}{part} "),
            };
        }
        put(p.top, &border('┌', &title, '┐', across));
        let keys = menu.keys_width();
        let shortcuts = menu.shortcuts_width();
        let lit = self.lit_files();
        for r in 0..p.rows {
            let mut parts = vec![("│".to_string(), Style::Menu)];
            for c in 0..p.columns {
                let i = first + c * p.rows + r;
                let Some(e) = menu.entries.get(i) else {
                    parts.push((" ".repeat(p.width), Style::Menu));
                    continue;
                };
                let unselected =
                    menu.unselected || menu.choices.as_ref().is_some_and(|c| c.no_match);
                let at = i == menu.selected && !unselected;
                let on = match menu.files() {
                    Some(_) => lit.get(i) == Some(&true),
                    None => at,
                };
                let (key, text) = if on {
                    // With a question, it's where the answer is typed.
                    if menu.choices.is_none() {
                        let col = p.left + 2 + c * p.width;
                        *cursor = (col as u16, (p.top + 1 + r) as u16);
                    }
                    (Style::MenuSelected, Style::MenuSelected)
                } else {
                    (Style::MenuKey, Style::Menu)
                };
                if menu.choices.is_some() {
                    let shown = fit(&e.text, p.width.saturating_sub(2));
                    let pad = " ".repeat(p.width.saturating_sub(shown.width() + 1));
                    let files = menu.files().is_some();
                    let mark = if files && at { '>' } else { ' ' };
                    parts.push((format!("{mark}{shown}{pad}"), text));
                    continue;
                }
                let pad = " ".repeat(keys - e.label.width());
                parts.push((format!(" {}{pad}", e.label), key));
                let room = p.width.saturating_sub(keys + 4 + shortcuts);
                let shown = short(&e.text, room);
                // New: as many of its keys as fit after it, right-justified
                // (the user's, 2026-12-24); the first always.
                let all = room + shortcuts.saturating_sub(1);
                let more = e.keys_fitting(all.saturating_sub(shown.width() + 2));
                let on_right = match more.width() > e.shortcut.width() {
                    true => more,
                    false => e.shortcut.clone(),
                };
                let gap = all.saturating_sub(shown.width() + on_right.width());
                parts.push((format!("  {shown}{} ", " ".repeat(gap)), text));
                if !on_right.is_empty() || shortcuts > 0 {
                    parts.push((format!("{on_right} "), key));
                }
            }
            parts.push(("│".to_string(), Style::Menu));
            put(p.top + 1 + r, &parts);
        }
        let hint = if let Some(files) = menu.files() {
            // The short one, where the long one doesn't fit.
            match files.hint(n) {
                h if h.width() + 2 >= across => file_list::HINT,
                h => h,
            }
        } else if menu
            .choices
            .as_ref()
            .is_some_and(|c| c.characters.is_some())
        {
            " Type words to find one, Enter picks "
        } else if menu.choices.is_some() {
            ""
        } else {
            keys_hint(self.prefix.len() > 1 || self.menu_from.is_some(), across)
        };
        put(p.top + 1 + p.rows, &border('└', hint, '┘', across));
        if menu.choices.is_some() || menu.unselected {
            return;
        }
        let width = self.width as usize;
        if let (Some(e), Some(row)) = (menu.entries.get(menu.selected), rows.last_mut()) {
            let said = said_with_keys(&e.text, &e.every);
            *row = row_of(&[(&fit(&said, width), Style::Message)], width, None);
        }
    }
}

impl Menu {
    /// The list of files, if it's one.
    fn files(&self) -> Option<&FileList> {
        self.choices.as_ref()?.files.as_ref()
    }

    fn files_mut(&mut self) -> Option<&mut FileList> {
        self.choices.as_mut()?.files.as_mut()
    }

    /// The first entry shown, if they don't all fit.
    fn first(&self) -> usize {
        let n = self.place.holds();
        self.selected / n * n
    }

    /// The entry an arrow, Home or End goes to.
    /// The menu of characters, those whose entries have each word typed,
    /// the first selected; its title says what's typed.
    fn narrow_characters(&mut self) {
        let Some(chars) = self.choices.as_ref().and_then(|c| c.characters.as_ref()) else {
            return;
        };
        let wanted = chars.typed.to_lowercase();
        let words: Vec<&str> = wanted.split_whitespace().collect();
        // Each the start of a word of it: `e acu` isn't `a acute`.
        let has = |e: &&Entry| {
            let text = e.text.to_lowercase();
            let theirs: Vec<&str> = text.split_whitespace().collect();
            (words.iter()).all(|w| theirs.iter().any(|t| t.starts_with(w)))
        };
        self.entries = chars.all.iter().filter(has).cloned().collect();
        self.title = match chars.typed.is_empty() {
            true => CHARACTERS.to_string(),
            false => format!("{CHARACTERS}: {}", chars.typed),
        };
        self.selected = 0;
        if let Some(c) = &mut self.choices {
            c.no_match = self.entries.is_empty();
        }
    }

    fn moved(&self, key: Key) -> Option<usize> {
        let (n, at, rows) = (self.entries.len(), self.selected, self.place.rows);
        Some(match key {
            Key::Named(Named::Down | Named::Right) if self.unselected => 0,
            Key::Named(Named::Down) => (at + 1) % n,
            Key::Named(Named::Up) => (at + n - 1) % n,
            // Across to the next column, if there's one; else it stays.
            Key::Named(Named::Right) if (at / rows.max(1)) + 1 < self.place.columns => {
                (at + rows).min(n - 1)
            }
            Key::Named(Named::Right) => at,
            Key::Named(Named::Left) => at.saturating_sub(rows),
            Key::Named(Named::Home) => 0,
            Key::Named(Named::End) => n - 1,
            // By as much as shows: in a menu that isn't scrolled, to its
            // end or its top.
            Key::Named(Named::PageDown) if self.unselected => {
                (rows * self.place.columns).min(n) - 1
            }
            Key::Named(Named::PageDown) => (at + rows * self.place.columns).min(n - 1),
            Key::Named(Named::PageUp) => at.saturating_sub(rows * self.place.columns),
            _ => return None,
        })
    }

    /// The column of keys at the end, with a space before them, if any.
    fn shortcuts_width(&self) -> usize {
        let widths = self.entries.iter().map(|e| e.shortcut.width());
        widths.max().filter(|&w| w > 0).map_or(0, |w| w + 1)
    }

    fn keys_width(&self) -> usize {
        let widths = self.entries.iter().map(|e| e.label.width());
        widths.max().unwrap_or(0)
    }

    /// Whether a place on the screen is under it, its border too.
    fn covers(&self, row: usize, col: usize) -> bool {
        let p = self.place;
        (p.top..p.top + p.rows + 2).contains(&row)
            && (p.left..p.left + p.width * p.columns + 2).contains(&col)
    }

    /// The row and column of the menu a screen cell is in.
    fn place_at(&self, row: usize, col: usize) -> Option<(usize, usize)> {
        let p = self.place;
        let row = row.checked_sub(p.top + 1).filter(|&r| r < p.rows)?;
        let column = col.checked_sub(p.left + 1)? / p.width.max(1);
        (column < p.columns).then_some((row, column))
    }

    fn entry_at(&self, row: usize, col: usize) -> Option<usize> {
        let (row, column) = self.place_at(row, col)?;
        let i = self.first() + column * self.place.rows + row;
        (i < self.entries.len()).then_some(i)
    }
}

/// The top or bottom of the border, with text in it if it fits.
/// Whether a sequence of keys begins with a click, on a mode line's button.
fn begun_by_click(keys: &[Key]) -> bool {
    keys.first().is_some_and(Key::is_mouse)
}

fn border(left: char, text: &str, right: char, width: usize) -> [(String, Style); 3] {
    let room = width.saturating_sub(2);
    let text = if text.width() < room { text } else { "" };
    let line = "─".repeat(room.saturating_sub(text.width() + 1));
    let first = if room > 0 { "─" } else { "" };
    [
        (format!("{left}{first}"), Style::Menu),
        (text.to_string(), Style::MenuKey),
        (format!("{line}{right}"), Style::Menu),
    ]
}

/// Keys that do the same: `0–9`, or `m 0`.
/// What a menu of keys `across` wide says under it: how to pick and close,
/// or in one opened from another, how to go back; shorter where that
/// doesn't fit (the user's, 2027-01-01: the Zilch menu, of menus, is
/// narrow).
fn keys_hint(back: bool, across: usize) -> &'static str {
    let long = match back {
        true => " Left goes back, Esc closes ",
        false => " Arrows and Enter pick, Esc or Left closes ",
    };
    match long.width() + 3 <= across {
        true => long,
        false => " Enter picks, Esc closes ",
    }
}

fn label(keys: &[Key]) -> String {
    let next = |w: &[Key]| matches!(w, [Key::Char(a), Key::Char(b)] if *b as u32 == *a as u32 + 1);
    match keys {
        [first, .., last] if keys.len() > 2 && keys.windows(2).all(next) => {
            format!("{}–{}", key_label(first), key_label(last))
        }
        // A key with Shift as well, as `(Shift+)Down`.
        [key, shifted] if key_label(shifted) == format!("Shift+{}", key_label(key)) => {
            format!("(Shift+){}", key_label(key))
        }
        _ => keys.iter().map(key_label).collect::<Vec<_>>().join(" "),
    }
}

/// What fits of a description: its first sentence, without what it ends
/// with in brackets if that's too long.
fn short(text: &str, width: usize) -> String {
    let text = first_sentence(text);
    match text.split_once(" (") {
        Some((before, _)) if text.width() > width => fit(before, width),
        _ => fit(text, width),
    }
}

/// The first sentence, without its full stop.
pub(crate) fn first_sentence(text: &str) -> &str {
    let end = text.find(". ").unwrap_or(text.len());
    text[..end].trim_end_matches('.')
}

/// What an entry does, and its keys, every one (the user's, 2026-12-24):
/// "Next page (Alt++ or Alt+Page Up)."
fn said_with_keys(text: &str, keys: &[String]) -> String {
    let [first @ .., last] = keys else {
        return text.to_string();
    };
    let text = text.strip_suffix('.').unwrap_or(text);
    match first.is_empty() {
        true => format!("{text} ({last})."),
        false => format!("{text} ({} or {last}).", first.join(", ")),
    }
}

/// Text cut to `width` columns, ending in `…` if it's cut.
fn fit(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_string();
    }
    let mut out = String::new();
    for c in text.chars() {
        if out.width() + c.to_string().width() >= width {
            break;
        }
        out.push(c);
    }
    if width > 0 {
        out.push('…');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_are_shortened() {
        assert_eq!(first_sentence("Wrap or not. A line slides."), "Wrap or not");
        assert_eq!(first_sentence("Split (e.g. this)."), "Split (e.g");
        assert_eq!(first_sentence("None"), "None");
        assert_eq!(short("Wrap (or not). More.", 13), "Wrap (or not)");
        assert_eq!(short("Wrap (or not). More.", 12), "Wrap");
        assert_eq!(fit("window", 6), "window");
        assert_eq!(fit("windows", 6), "windo…");
        assert_eq!(fit("日本語", 4), "日…");
        assert_eq!(fit("window", 0), "");
    }
}
