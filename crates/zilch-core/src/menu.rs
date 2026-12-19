//! The menu of keys (new): while a key that begins longer sequences waits
//! for the next (`Alt+W`), a list of those that can follow pops up after the
//! time the map's `menu=` says, or at once if a macro typed the key. It
//! floats over the windows, next to the cursor or the click. The
//! next key works as it does without it; or one is picked with the arrow
//! keys and Return, or the mouse (plan section 3.8).

use crate::bindings::{Action, Lookup};
use crate::commands::{CommandError, CommandResult};
use crate::editor::{Editor, Input, Origin};
use crate::help::{key_label, sequence};
use crate::keys::{Key, Mods, Named};
use crate::mouse::{Button, Mouse, MouseKind};
use crate::prompt::{Prompt, in_full, shown_folder};
use crate::screen::{Row, Style, lay_over, row_of};
use unicode_width::UnicodeWidthStr;

/// The narrowest a column of the menu gets, if there's more than one, and
/// the widest its descriptions do.
const COLUMN: usize = 36;
const TEXT: usize = 48;
/// The widest keys get by sharing a line, as that narrows the descriptions
/// of them all.
const KEYS: usize = 10;
/// What the list of files says at its foot.
const FILES_HINT: &str = " Tab completes ";

/// Something that can come next.
#[derive(Debug)]
struct Entry {
    /// The keys that do it; the first is the one picked.
    keys: Vec<Key>,
    label: String,
    /// What it does, in full; the menu shows the first sentence.
    text: String,
}

#[derive(Debug)]
pub(crate) struct Menu {
    /// The keys typed so far, as help writes them.
    title: String,
    entries: Vec<Entry>,
    selected: usize,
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
    /// New: a list of files, of this folder: what's typed narrows it, and
    /// it puts what's picked in the prompt, rather than answering.
    files: Option<String>,
    /// What picking in the list of files put in the prompt, which it goes
    /// on listing what was typed for.
    chose: Option<String>,
    /// The list is the files that wildcards match, which Return opens.
    wild: bool,
    /// The entry selected before any is picked.
    first: usize,
    /// It's the current file, with none named.
    on_current: bool,
}

impl Choices {
    /// What a list of files says at its foot.
    fn hint(&self, n: usize) -> &'static str {
        match (self.wild && self.chose.is_none(), n) {
            (true, 1) => " Return opens it ",
            (true, _) => " Return opens all ",
            _ => FILES_HINT,
        }
    }

    /// What the title says of how many files wildcards match.
    fn count(&self, n: usize) -> String {
        match (self.wild, n) {
            (false, _) => String::new(),
            (true, 1) => " (1 file)".into(),
            (true, _) => format!(" ({n} files)"),
        }
    }
}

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

/// When menus pop up by themselves, in maps that have them (`menu=`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuPopUp {
    /// After the time the map gives.
    #[default]
    AsBound,
    /// After this many milliseconds instead.
    After(u64),
    /// Not at all: only when asked for, by the `alt=` key or a click.
    Never,
}

impl Editor {
    /// When menus pop up by themselves (the command line's choice).
    pub fn set_menu_pop_up(&mut self, when: MenuPopUp) {
        self.menu_pop_up = when;
    }

    /// After each key: a sequence begun by a typed key has its menu coming,
    /// or if the menu is up already, changed to what follows now. The
    /// `alt=` or `ctrl=` key alone is asking for its menu, so that opens at
    /// once.
    pub(crate) fn prefix_changed(&mut self, typed: bool) {
        // A menu of answers is the prompt's, and goes with it.
        if self.menu.as_ref().is_some_and(|m| m.choices.is_some()) {
            return;
        }
        let up = self.menu.take();
        self.menu_clicked = up.as_ref().and_then(|m| m.clicked);
        self.menu_due = None;
        if typed
            && !self.prefix.is_empty()
            && let Some(wait) = self.bindings.settings(self.mode).menu
        {
            match up {
                Some(menu) => self.open_menu(menu.clicked),
                None if self.alt_key_alone() || self.ctrl_key_alone() => self.open_menu(None),
                None => {
                    let wait = match self.menu_pop_up {
                        MenuPopUp::AsBound => Some(wait),
                        MenuPopUp::After(ms) => Some(ms),
                        MenuPopUp::Never => None,
                    };
                    self.menu_due = wait.map(|ms| self.now.saturating_add(ms));
                }
            }
        }
    }

    /// Whether only the map's `alt=` key has been typed.
    fn alt_key_alone(&self) -> bool {
        matches!(self.prefix[..], [k] if self.bindings.is_alt_key(self.mode, k))
    }

    /// Whether only the map's `ctrl=` key has been, or the `alt=` key and then
    /// what makes it that.
    fn ctrl_key_alone(&self) -> bool {
        let keys = self.bindings.as_bound(self.mode, &self.prefix);
        matches!(keys[..], [k] if self.bindings.is_ctrl_key(self.mode, k))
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
        if self.bindings.settings(self.mode).menu.is_some() {
            self.open_menu(self.clicked);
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
        self.prefix.clear();
        self.prefix_changed(false);
    }

    /// When the menu is to pop up, for `next_wakeup`.
    pub(crate) fn menu_wakeup(&self) -> Option<u64> {
        self.menu_due
    }

    pub(crate) fn menu_due(&mut self) {
        if self.menu_due.is_some_and(|due| due <= self.now) {
            self.menu_due = None;
            self.open_menu(None);
        }
    }

    fn open_menu(&mut self, clicked: Option<(usize, usize)>) {
        let entries = self.menu_entries();
        let typed = self.bindings.as_bound(self.mode, &self.prefix);
        let title = match self.bindings.menu_name(self.mode, &self.prefix) {
            // Its keys look like any others, so it says what they are.
            _ if self.ctrl_key_alone() => {
                format!("{}: Ctrl with any of these keys", sequence(&typed))
            }
            Some(name) => format!("{}: {name}", sequence(&typed)),
            None if self.alt_key_alone() => {
                format!("{}: Alt with any of these keys", sequence(&typed))
            }
            None => sequence(&typed),
        };
        self.menu = (!entries.is_empty()).then(|| Menu {
            title,
            entries,
            selected: 0,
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
        let (typed, current) = (p.answer(), p.current);
        if !up {
            let entry = |text: &String| Entry {
                keys: Vec::new(),
                label: String::new(),
                text: text.clone(),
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
                clicked: self.clicked.or(self.menu_clicked),
                hovered: None,
                place: Place::default(),
                choices: Some(Choices {
                    typed: String::new(),
                    no_match: false,
                    asked: (start, end),
                    files: None,
                    chose: None,
                    wild: false,
                    first: 0,
                    on_current: false,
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
        let found = match wanted.is_empty() {
            true => Some(current),
            false => menu.entries.iter().position(begins),
        };
        choices.typed = typed;
        choices.no_match = found.is_none();
        menu.selected = found.unwrap_or(menu.selected);
    }

    /// New: the list of files at a question for one, of the folder typed,
    /// what's typed after it narrowing it; none if nothing matches.
    fn offer_files(&mut self) {
        // After `^@` in a macro, the rest of it waits.
        if self.next_input_index().is_some() {
            return;
        }
        let Some(p) = &self.prompt else {
            return;
        };
        let Some(folder) = &p.folder else {
            return;
        };
        let answer = p.listed_for();
        if let Some(Menu {
            choices: Some(c), ..
        }) = &self.menu
            && c.files.as_ref() == Some(&folder.path)
            && (c.typed == answer || c.chose.as_ref() == Some(&answer))
        {
            self.pick_again();
            return;
        }
        let name = p.last_name(&answer);
        let (path, start) = p.purpose.split(&name.text);
        let entries = folder.entries.as_deref().unwrap_or_default();
        let (names, wild) = p.files_for(path, entries, start, &self.current_folder);
        if names.is_empty() {
            self.menu = None;
            return;
        }
        let label = p.label.split(" [").next().unwrap_or_default();
        let label = label.trim_end().trim_end_matches(':');
        // Which folder it is, in full: the question may only say `../`.
        let shown = match p.purpose.asks_for_buffer() {
            true => String::new(),
            false => shown_folder(path, &self.current_folder, &self.home_folder),
        };
        let title = match shown.as_str() {
            "" => label.to_string(),
            _ => format!("{label}: {shown}"),
        };
        let entry = |text: String| Entry {
            keys: Vec::new(),
            label: String::new(),
            text,
        };
        // With no name begun, the one named before, if it's listed, or else
        // the current buffer or its file, or `./`, for Up and Down to leave.
        let (here, home) = (&self.current_folder, &self.home_folder);
        let mut before = match p.takes_several() {
            true => crate::prompt::names(&answer),
            false => Vec::new(),
        };
        before.retain(|n| n.start < name.start && !n.text.is_empty());
        let mut before = before.iter().rev();
        let mut on_current = false;
        let first = if !start.is_empty() {
            None
        } else if p.purpose.asks_for_buffer() {
            let before = before.find_map(|n| self.buffer_named(&n.text));
            let name = &self.buffers[before.unwrap_or(self.buffer_behind())].name;
            names.iter().position(|n| n == name)
        } else {
            let listed = |n: &String| p.purpose.answer_for(path, n, here, home);
            let find = |file: &str| {
                let file = in_full(file, here, home);
                names.iter().position(|n| listed(n) == file)
            };
            let current = self.buffers[self.buffer_behind()].path.as_deref();
            let named = before.len() > 0;
            let before = before.find_map(|b| find(&b.text));
            let current = current.and_then(find);
            on_current = !named && current.is_some();
            before.or(current)
        };
        let first = first.unwrap_or(0);
        self.menu = Some(Menu {
            title,
            entries: names.into_iter().map(entry).collect(),
            selected: first,
            clicked: self.clicked.or(self.menu_clicked),
            hovered: None,
            place: Place::default(),
            choices: Some(Choices {
                typed: answer,
                no_match: false,
                asked: p.recorded.unwrap_or_default(),
                files: Some(folder.path.clone()),
                chose: None,
                wild,
                first,
                on_current,
            }),
        });
        self.pick_again();
        self.place_menu();
    }

    /// A pick brought back by undoing or redoing is selected in its list
    /// again, as it was when picked.
    fn pick_again(&mut self) {
        let Some(p) = &mut self.prompt else {
            return;
        };
        let Some((_, pick)) = p
            .repick
            .take_if(|(_, pick)| *pick == p.text.iter().collect::<String>())
        else {
            return;
        };
        let Some(menu) = &mut self.menu else {
            return;
        };
        let Some(choices) = &mut menu.choices else {
            return;
        };
        let files = choices.files.as_deref().unwrap_or_default();
        let (here, home) = (&self.current_folder, &self.home_folder);
        let name = p.last_name(&pick).text;
        let is_it = |e: &Entry| p.purpose.answer_for(files, &e.text, here, home) == name;
        if let Some(i) = menu.entries.iter().position(is_it) {
            menu.selected = i;
            choices.chose = Some(pick);
        }
    }

    /// Puts an entry of the list of files in the prompt, after the folder,
    /// in place of the name being typed, the list staying as it is.
    fn choose_file(&mut self, entry: usize) {
        let Some(menu) = &mut self.menu else {
            return;
        };
        let (Some(e), Some(choices)) = (menu.entries.get(entry), &mut menu.choices) else {
            return;
        };
        let Some(p) = &mut self.prompt else {
            return;
        };
        menu.selected = entry;
        // After the folder listed, not one picked before.
        let text = p.purpose.answer_for(
            choices.files.as_deref().unwrap_or_default(),
            &e.text,
            &self.current_folder,
            &self.home_folder,
        );
        let text = p.with_name(&text);
        p.text = text.chars().collect();
        p.end();
        choices.chose = Some(text);
        self.record_prompt();
    }

    /// What's in the prompt is taken as typed, so a folder there is listed,
    /// and the list starts again as it was.
    pub(crate) fn forget_pick(&mut self) {
        if let Some(menu) = &mut self.menu
            && let Some(c) = &mut menu.choices
        {
            c.chose = None;
            menu.selected = c.first;
        }
    }

    /// If what's in the prompt was picked from the list of files, what was
    /// typed when the list was made.
    pub(crate) fn picked_from(&self) -> Option<String> {
        // One being brought back by undoing is one already.
        if let Some(p) = &self.prompt
            && let Some((typed, pick)) = &p.repick
            && *pick == p.answer()
        {
            return Some(typed.clone());
        }
        if !self.file_picked() {
            return None;
        }
        let choices = self.menu.as_ref()?.choices.as_ref()?;
        Some(choices.typed.clone())
    }

    /// Whether what's in the prompt was put there by picking in the list of
    /// files, so a folder there isn't listed until Tab or a click.
    pub(crate) fn file_picked(&self) -> bool {
        let answer = self.prompt.as_ref().map(|p| p.answer());
        let chose = self
            .menu
            .as_ref()
            .and_then(|m| m.choices.as_ref()?.chose.clone());
        chose.is_some() && chose == answer
    }

    /// In a macro being remembered, what's in the prompt now, as typed
    /// after the keys that asked (pasted, so it goes in as it is).
    pub(crate) fn record_prompt(&mut self) {
        let (Some(rec), Some(p)) = (&mut self.recording, &self.prompt) else {
            return;
        };
        let Some((_, end)) = p.recorded else {
            return;
        };
        rec.truncate(end);
        if !p.text.is_empty() {
            // As short as it can be, as the answer will be, so the macro can
            // do the same in another folder.
            rec.push(Input::Paste(
                p.tidied(&self.current_folder, &self.home_folder),
            ));
        }
    }

    /// `Tab` at the prompt (new): the answer selected in the list, or else
    /// the first that begins what's typed, in the prompt. A folder's then
    /// listed. Without a list, as in the original, it types a tab.
    pub(crate) fn complete_prompt(&mut self) -> CommandResult {
        let Some(p) = &self.prompt else {
            return Err(CommandError::bell());
        };
        let answer = p.answer();
        // A pick just brought back by undoing is taken as it is.
        if p.listed_for() != answer {
            if let Some(p) = &mut self.prompt {
                p.repick = None;
            }
            return Ok(());
        }
        // The list's selection, if it's of what's in the prompt now (keys
        // typed ahead don't wait for it).
        let listed = p.folder.as_ref().map(|f| &f.path);
        let shown = self.menu.as_ref().filter(|m| {
            m.choices.as_ref().is_some_and(|c| match &c.files {
                Some(f) => {
                    Some(f) == listed && (c.typed == answer || c.chose.as_ref() == Some(&answer))
                }
                None => !c.no_match && !p.choices.is_empty() && c.typed == answer,
            })
        });
        let picked = shown
            .and_then(|m| m.entries.get(m.selected))
            .map(|e| e.text.clone());
        let files = shown.and_then(|m| m.choices.as_ref()?.files.clone());
        let text = if let (Some(path), Some(name)) = (files, &picked) {
            // The folder listed, which isn't the prompt's if a folder was
            // picked.
            Some(
                p.purpose
                    .answer_for(&path, name, &self.current_folder, &self.home_folder),
            )
        } else if let Some(folder) = p.folder.as_ref().filter(|f| f.entries.is_some()) {
            let name = p.last_name(&answer);
            let (path, start) = p.purpose.split(&name.text);
            let entries = folder.entries.as_deref().unwrap_or_default();
            let (names, _) = p.files_for(path, entries, start, &self.current_folder);
            let name = picked.or_else(|| names.into_iter().next());
            name.map(|n| {
                p.purpose
                    .answer_for(path, &n, &self.current_folder, &self.home_folder)
            })
        } else if !p.choices.is_empty() {
            let wanted = answer.trim().to_lowercase();
            let begins = |c: &&String| c.to_lowercase().starts_with(&wanted);
            picked.or_else(|| p.choices.iter().find(begins).cloned())
        } else {
            return self.prompt_insert('\t');
        };
        let Some(text) = text else {
            return Err(CommandError::bell());
        };
        if let Some(p) = &mut self.prompt {
            p.text = p.with_name(&text).chars().collect();
            p.end();
        }
        // Taken, as if typed, so a folder's listed.
        if let Some(c) = self.menu.as_mut().and_then(|m| m.choices.as_mut()) {
            c.chose = None;
        }
        self.record_prompt();
        Ok(())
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

    /// A key typed while a menu of answers is up, if it's the menu's.
    fn choice_key(&mut self, key: Key) -> bool {
        let picked = self.file_picked();
        let Some(menu) = &mut self.menu else {
            return false;
        };
        let Some(choices) = &mut menu.choices else {
            return false;
        };
        // In a list of files, only Up and Down are its, to pick with; the
        // rest are the prompt's.
        if choices.files.is_some() {
            let file = self.prompt.as_ref().filter(|p| p.purpose.asks_for_file());
            // `~` is the home folder, so Return lists it, as Tab does.
            let name = |p: &Prompt| p.last_name(&p.answer()).text;
            let home = file.is_some_and(|p| name(p) == "~");
            if key == Key::Char('\r') && home {
                if self.complete_prompt().is_ok() {
                    self.list_folder(true);
                }
                return true;
            }
            // With the current file highlighted and none named, it's the one
            // you're in, so Return only ends the question, as it does at one
            // for a buffer.
            let in_it = choices.on_current && !picked && menu.selected == choices.first;
            if key == Key::Char('\r') && in_it {
                return false;
            }
            // With nothing there, the folder listed is the current one, so
            // that's what Return is on: it goes in the question.
            let unnamed = file.is_some_and(|p| p.unnamed() && !p.for_user);
            if key == Key::Char('\r') && unnamed {
                let here = shown_folder("./", &self.current_folder, &self.home_folder);
                if let Some(p) = &mut self.prompt {
                    p.text = match p.takes_several() {
                        true => crate::prompt::quoted(&here).chars().collect(),
                        false => here.chars().collect(),
                    };
                    p.end();
                }
                self.record_prompt();
                self.list_folder(true);
                return true;
            }
            // Return on a folder lists it, as Tab does, the question
            // staying, also the one it started with; but the one that
            // another name after a comma or space started with is no name,
            // and after `^@` in a macro being remembered there needn't be one.
            let folder = file.is_some_and(|p| {
                let started = p.for_user || p.only_started(&self.current_folder, &self.home_folder);
                name(p).ends_with(['/', '\\']) && (picked || !started)
            });
            if key == Key::Char('\r') && folder {
                if let Some(c) = self.menu.as_mut().and_then(|m| m.choices.as_mut()) {
                    c.chose = None;
                }
                self.list_folder(true);
                return true;
            }
            if !matches!(key, Key::Named(Named::Up | Named::Down)) {
                return false;
            }
            // The first Down takes the one highlighted, unless the prompt
            // has it already (`./` and the folder listed), or it's the
            // current buffer, or the one named before.
            let has = |m: &Menu| {
                let (Some(e), Some(c), Some(p)) =
                    (m.entries.get(m.selected), &m.choices, &self.prompt)
                else {
                    return false;
                };
                let files = c.files.as_deref().unwrap_or_default();
                let (here, home) = (&self.current_folder, &self.home_folder);
                let entry = p.purpose.answer_for(files, &e.text, here, home);
                let name = p.last_name(&p.answer());
                // With no name begun, it's only where the list starts.
                let begun = !p.purpose.split(&name.text).1.is_empty();
                (!begun && m.selected == c.first)
                    || match p.purpose.asks_for_buffer() {
                        true => entry == name.text,
                        false => entry == in_full(&name.text, here, home),
                    }
            };
            let to = match key {
                Key::Named(Named::Down) if !picked && !has(menu) => Some(menu.selected),
                _ => menu.moved(key),
            };
            if let Some(to) = to {
                self.choose_file(to);
            }
            return true;
        }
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
            // A keyboard macro there isn't does nothing.
            if matches!(action, Action::Udk(n @ 1..) if self.keyboard_macros[*n as usize].is_none())
            {
                continue;
            }
            // Nor is there any use in picking a key that's bound only to say
            // it can't do anything in readonly mode.
            if action.name() == "say_readonly" {
                continue;
            }
            let keys = [self.prefix.as_slice(), &[key], &rest].concat();
            let command = (action, self.bindings.as_bound(self.mode, &keys));
            match found.iter_mut().find(|(k, more, _)| *more && *k == key) {
                Some((_, _, commands)) => commands.push(command),
                None => found.push((key, !rest.is_empty(), vec![command])),
            }
        }
        // In the menu of everything on Alt, the keys that lead to more
        // come first.
        if self.alt_key_alone() {
            found.sort_by_key(|(_, more, _)| !more);
        }
        // In that of everything on Ctrl, the letters do, but for `^H`, which
        // is what many terminals send for Ctrl+Backspace.
        if self.ctrl_key_alone() {
            let letter = |k: &Key| matches!(k, Key::Char('a'..='z')) && *k != Key::Char('h');
            found.sort_by_key(|(key, _, _)| !letter(key));
        }
        let mut entries: Vec<Entry> = Vec::new();
        let mut last = None;
        for (key, more, commands) in found {
            if more {
                let text = self.menu_group(key, &commands);
                let label = format!("{}…", key_label(&key));
                let keys = vec![key];
                entries.push(Entry { keys, label, text });
                last = None;
                continue;
            }
            let (action, keys) = &commands[0];
            // Keys in a row for one command share a line, if they're short.
            if last == Some(*action)
                && let Some(e) = entries.last_mut()
            {
                let keys = [e.keys.as_slice(), &[key]].concat();
                let shared = label(&keys);
                if shared.width() <= KEYS {
                    (e.keys, e.label) = (keys, shared);
                    continue;
                }
            }
            last = Some(*action);
            let mut text = self.menu_text(action, keys);
            // Nine commands share a description, "Run macro 1 to 9."
            if let Action::Udk(n) | Action::UdkReplace(n) = action {
                text = text.replace("1 to 9", &n.to_string());
            }
            entries.push(Entry {
                keys: vec![key],
                label: key_label(&key),
                text,
            });
        }
        entries
    }

    fn menu_text(&self, action: &Action, keys: &[Key]) -> String {
        let name = action.name();
        let file = self.bindings_file.as_ref();
        let text = file.and_then(|f| f.describe(&name, keys));
        let text = text.unwrap_or_else(|| name.clone());
        // Shift+Left's says at its end that it selects, which the menu
        // hasn't room for.
        if name.starts_with("select_") && text.ends_with("Extends the selection.") {
            let mut rest = text.chars();
            let first = rest.next().map(|c| c.to_ascii_lowercase());
            return format!("Select: {}{}", String::from_iter(first), rest.as_str());
        }
        text
    }

    /// What a key that leads to several commands is for: its name from
    /// `%menu`, or the description they share, or else the headings they're
    /// under, the one with the most first.
    fn menu_group(&self, key: Key, commands: &[(&Action, Vec<Key>)]) -> String {
        let keys = [self.prefix.as_slice(), &[key]].concat();
        if let Some(name) = self.bindings.menu_name(self.mode, &keys) {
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
                } else {
                    self.cancel_prefix();
                }
            }
            Key::Char('\r') => self.pick(at),
            Key::Char('\x1b') => self.cancel_prefix(),
            _ => match menu.moved(key) {
                Some(to) => menu.selected = to,
                None => return false,
            },
        }
        true
    }

    /// A key that doesn't go on with the keys typed, but begins longer
    /// sequences itself (`Alt+X` in the `Alt+Z` menu): instead of them, at
    /// once, the menu of what can follow it. In the menu of everything on
    /// Alt, any key held with Alt does what it does without the menu.
    fn switch_menu(&mut self, key: Key) -> bool {
        let keys = [self.prefix.as_slice(), &[key]].concat();
        let ours = matches!(
            key,
            Key::Named(Named::Up | Named::Down | Named::Left | Named::Right)
                | Key::Named(Named::Home | Named::End)
                | Key::Char('\r' | '\x1b')
        );
        let with_alt = matches!(key, Key::Mod(mods, _) if mods.has(Mods::ALT));
        let alone = match self.bindings.lookup(self.mode, &[key]) {
            Lookup::Prefix => true,
            Lookup::Unbound => false,
            _ => with_alt && self.alt_key_alone(),
        };
        if ours || !alone || self.bindings.lookup(self.mode, &keys) != Lookup::Unbound {
            return false;
        }
        let clicked = self.menu.as_ref().and_then(|m| m.clicked);
        self.cancel_prefix();
        self.input.push_back(Input::Key(key, Origin::Typed));
        self.process_input();
        if !self.prefix.is_empty() {
            self.menu_due = None;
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
        }
    }

    /// Goes on as if the entry's key had been typed.
    fn pick(&mut self, entry: usize) {
        // From a list of files, a folder is listed, and a file is the
        // answer.
        if let Some(menu) = &self.menu
            && menu.choices.as_ref().is_some_and(|c| c.files.is_some())
        {
            let file = self
                .prompt
                .as_ref()
                .is_some_and(|p| p.purpose.asks_for_file());
            let picked = menu.entries.get(entry);
            let folder = file && picked.is_some_and(|e| e.text.ends_with('/'));
            self.choose_file(entry);
            if folder {
                // Listed at once, as if typed.
                if let Some(c) = self.menu.as_mut().and_then(|m| m.choices.as_mut()) {
                    c.chose = None;
                }
                self.list_folder(true);
            } else {
                self.input
                    .push_back(Input::Key(Key::Char('\r'), Origin::Typed));
            }
            self.process_input();
            return;
        }
        // An answer goes in the prompt, and in a macro being remembered, in
        // full, and then Return.
        if let Some(menu) = self.menu.take_if(|m| m.choices.is_some()) {
            let asked = menu.choices.map(|c| c.asked);
            if let (Some(e), Some(p)) = (menu.entries.get(entry), &mut self.prompt) {
                p.text = e.text.chars().collect();
                p.end();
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
            self.input.push_back(Input::Key(e.keys[0], Origin::Typed));
            self.process_input();
        }
    }

    /// The mouse while the menu is up: the pointer selects, a click picks,
    /// and one elsewhere closes the menu and does nothing more.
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
                match entry {
                    Some(i) if m.button == Button::Left => self.pick(i),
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
                    menu.hovered = at;
                    // A list of files only shows where it is.
                    if menu.choices.as_ref().is_none_or(|c| c.files.is_none()) {
                        self.forget_typed();
                    }
                } else {
                    menu.hovered = at;
                }
            }
            MouseKind::ScrollUp | MouseKind::ScrollDown => {
                let last = menu.entries.len() - 1;
                menu.selected = match m.kind {
                    MouseKind::ScrollUp => menu.selected.saturating_sub(1),
                    _ => (menu.selected + 1).min(last),
                };
                // The pointer is on what it was, not on what it's moving
                // away from.
                menu.hovered = menu.place_at(m.row as usize, m.col as usize);
                if menu.choices.as_ref().is_some_and(|c| c.files.is_some()) {
                    let at = menu.selected;
                    self.choose_file(at);
                } else {
                    self.forget_typed();
                }
            }
            _ => {}
        }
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
        let files = menu.choices.as_ref().is_some_and(|c| c.files.is_some());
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
        let listed = menu.choices.as_ref().filter(|_| files);
        let hint = listed.map_or(0, |c| c.hint(n).width().max(FILES_HINT.width()) + 1);
        // A list of files that scrolls says which part shows in its title.
        let part = match listed {
            Some(_) if n > room => format!(" ({n}–{n} of {n})").width(),
            Some(c) => c.count(n).width(),
            None => 0,
        };
        let natural = match &menu.choices {
            Some(_) => longest.max(menu.title.width() + part + 2).max(hint) + 2,
            None => menu.keys_width() + longest + 4,
        };
        let inside = across.saturating_sub(2);
        // How much of the descriptions doesn't fit in a column this wide.
        let cut = |width: usize| -> usize {
            let room = width.saturating_sub(natural - longest);
            let over = |e: &Entry| text(e).saturating_sub(room);
            menu.entries.iter().map(over).sum()
        };
        type Cost = (bool, bool, usize, usize, usize, bool);
        let mut best: Option<(Cost, Place)> = None;
        // A list of files is one column, read down, scrolling if it must.
        let most = match files {
            true => 1,
            false => (inside / COLUMN).max(1),
        };
        for columns in 1..=most {
            let rows = n.div_ceil(columns).min(room);
            let mut place = Place {
                rows,
                columns,
                width: natural.min(inside / columns),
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
            let count = menu.choices.as_ref().map(|c| c.count(n));
            count.unwrap_or_default()
        };
        // Without the name, if it doesn't fit; a folder, only its end.
        let mut title = format!(" {}{part} ", menu.title);
        if title.width() + 3 > across {
            let (keys, name) = menu.title.split_once(": ").unwrap_or((&menu.title, ""));
            let files = menu.choices.as_ref().is_some_and(|c| c.files.is_some());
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
        for r in 0..p.rows {
            let mut parts = vec![("│".to_string(), Style::Menu)];
            for c in 0..p.columns {
                let i = first + c * p.rows + r;
                let Some(e) = menu.entries.get(i) else {
                    parts.push((" ".repeat(p.width), Style::Menu));
                    continue;
                };
                let unselected = menu.choices.as_ref().is_some_and(|c| c.no_match);
                let (key, text) = if i == menu.selected && !unselected {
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
                    parts.push((format!(" {shown}{pad}"), text));
                    continue;
                }
                let pad = " ".repeat(keys - e.label.width());
                parts.push((format!(" {}{pad}", e.label), key));
                let room = p.width.saturating_sub(keys + 4);
                let shown = short(&e.text, room);
                let pad = " ".repeat(room - shown.width());
                parts.push((format!("  {shown}{pad} "), text));
            }
            parts.push(("│".to_string(), Style::Menu));
            put(p.top + 1 + r, &parts);
        }
        let files = menu.choices.as_ref().filter(|c| c.files.is_some());
        let hint = if let Some(c) = files {
            c.hint(n)
        } else if menu.choices.is_some() {
            ""
        } else if self.prefix.len() > 1 {
            " Left goes back, Esc closes "
        } else {
            " Arrows and Return pick, Esc or Left closes "
        };
        put(p.top + 1 + p.rows, &border('└', hint, '┘', across));
        if menu.choices.is_some() {
            return;
        }
        let width = self.width as usize;
        if let (Some(e), Some(row)) = (menu.entries.get(menu.selected), rows.last_mut()) {
            *row = row_of(&[(&fit(&e.text, width), Style::Message)], width, None);
        }
    }
}

impl Menu {
    /// The first entry shown, if they don't all fit.
    fn first(&self) -> usize {
        let n = self.place.holds();
        self.selected / n * n
    }

    /// The entry an arrow, Home or End goes to.
    fn moved(&self, key: Key) -> Option<usize> {
        let (n, at, rows) = (self.entries.len(), self.selected, self.place.rows);
        Some(match key {
            Key::Named(Named::Down) => (at + 1) % n,
            Key::Named(Named::Up) => (at + n - 1) % n,
            Key::Named(Named::Right) => (at + rows).min(n - 1),
            Key::Named(Named::Left) => at.saturating_sub(rows),
            Key::Named(Named::Home) => 0,
            Key::Named(Named::End) => n - 1,
            _ => return None,
        })
    }

    fn keys_width(&self) -> usize {
        let widths = self.entries.iter().map(|e| e.label.width());
        widths.max().unwrap_or(0)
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
fn label(keys: &[Key]) -> String {
    let next = |w: &[Key]| matches!(w, [Key::Char(a), Key::Char(b)] if *b as u32 == *a as u32 + 1);
    match keys {
        [first, .., last] if keys.len() > 2 && keys.windows(2).all(next) => {
            format!("{}–{}", key_label(first), key_label(last))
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
