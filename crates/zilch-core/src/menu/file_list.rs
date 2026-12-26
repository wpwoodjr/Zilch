//! The list of files at a question for one (new): what's in the folder
//! typed, narrowed by what's typed after it. What's picked goes in the
//! prompt, in full, for Return to answer with. At a question for a buffer,
//! it's a list of those, as if files in a folder with no name.

use super::{Choices, Entry, Menu, Place};
use crate::buffer::BufferId;
use crate::commands::{CommandError, CommandResult};
use crate::editor::{Editor, Input, Origin, Pending};
use crate::keys::{Key, Named};
use crate::paths::{split_path, without_dot};
use crate::prompt::{Folder, Name, Prompt, Purpose};
use crate::requests::{FolderEntry, Request};
use unicode_width::UnicodeWidthStr;

/// What the list says at its foot.
pub(super) const HINT: &str = " Tab completes ";
/// The same where several can be named.
const SELECTS: &str = " Tab selects ";

/// What a menu of files has beside its entries.
#[derive(Debug)]
pub(super) struct FileList {
    /// The folder, as typed.
    folder: String,
    /// What picking put in the prompt, the list staying the one of what was
    /// typed before.
    chose: Option<String>,
    /// It's the files that wildcards match, which Return opens.
    wild: bool,
    /// Several can be named, so `Tab` selects.
    several: bool,
    /// The entry highlighted before any is picked, and what it is.
    first: usize,
    starts: Starts,
    /// The entries already named, before the name being typed, in the order
    /// they were.
    named: Vec<usize>,
}

/// What the list starts on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Starts {
    /// The first that goes on with the name begun.
    Match,
    /// With no name begun, only a place to move from: the one named before,
    /// or the folder itself.
    Place,
    /// The same, with none named at all: the current file or buffer.
    Current,
}

impl FileList {
    /// Whether an entry is named already.
    pub(super) fn is_named(&self, entry: usize) -> bool {
        self.named.contains(&entry)
    }

    /// Whether Return opens every file listed, the ones wildcards match,
    /// none having been picked.
    pub(super) fn opens_all(&self) -> bool {
        self.wild && self.chose.is_none()
    }

    /// What it says at its foot, for `n` files.
    pub(super) fn hint(&self, n: usize) -> &'static str {
        match (self.opens_all(), n) {
            (true, 1) => " Enter opens it ",
            (true, _) => " Enter opens all ",
            _ if self.several => SELECTS,
            _ => HINT,
        }
    }

    /// The width its foot needs, whichever it says.
    pub(super) fn hint_width(&self, n: usize) -> usize {
        self.hint(n).width().max(HINT.width())
    }

    /// What the title says of how many files wildcards match.
    pub(super) fn count(&self, n: usize) -> String {
        match (self.wild, n) {
            (false, _) => String::new(),
            (true, 1) => " (1 file)".into(),
            (true, _) => format!(" ({n} files)"),
        }
    }
}

/// What's in the prompt, as names typed there are followed.
impl Editor {
    /// After a key typed at a question for a file, or with `^@` in a macro:
    /// puts in the folder a name starts with, and lists the folder typed. A
    /// macro gives its own answer, so in one neither is done: what's put in
    /// the prompt is remembered as typed.
    pub(crate) fn follow_prompt(&mut self, typed: bool) {
        let Some(p) = self.prompt.as_ref().filter(|p| typed || p.from_user) else {
            return;
        };
        if p.purpose.asks_for_buffer() {
            self.list_buffers();
            self.start_next_name();
        } else if p.purpose.asks_for_file() {
            self.start_question();
            self.start_next_name();
            self.start_in_folder();
            self.start_over();
            if !self.file_picked() {
                self.list_folder();
            }
        }
    }

    /// A question for a file starts with the folder the last one was named
    /// in, or the current one, but not one for a macro file, where nothing
    /// means the default.
    fn start_question(&mut self) {
        let Some(p) = &mut self.prompt else {
            return;
        };
        let default = matches!(p.purpose, Purpose::MacroFile { .. });
        if p.folder.is_some() || !p.text.is_empty() || default {
            return;
        }
        let folder = self.folders.folder_in_full(&self.last_folder);
        p.set_answer(&p.quoted(&folder));
        self.record_prompt();
    }

    /// A comma or space typed at `wv` or `wc` starts another name, in the
    /// folder of the one before.
    fn start_next_name(&mut self) {
        let Some(p) = &mut self.prompt else {
            return;
        };
        let Some(before) = p.seen.as_ref().map(|s| s.text.clone()) else {
            return;
        };
        let Some(folder) = p.next_folder(&before, &self.folders) else {
            return;
        };
        // Undoing takes out the folder first, then the separator.
        if p.text.len() == before.len() + 1 {
            self.track_prompt();
        }
        if let Some(p) = &mut self.prompt {
            p.text.extend(folder.chars());
            p.end();
        }
        self.record_prompt();
    }

    /// A name typed where there was nothing, as after clearing the question,
    /// is in the current folder, so that goes before it, as it would have
    /// been there to start with. Undoing takes both out.
    fn start_in_folder(&mut self) {
        let folder = self.folders.in_full("");
        let Some(p) = self.prompt.as_ref().filter(|_| !folder.is_empty()) else {
            return;
        };
        let before = p.seen.as_ref().map(|s| s.text.as_slice());
        let Some(start) = before.and_then(|b| p.begun_from_nothing(b)) else {
            return;
        };
        // The character typed is the step, which those typed next go on.
        self.track_prompt();
        if let Some(p) = &mut self.prompt {
            let folder = p.quoted(&folder);
            p.text.splice(start..start, folder.chars());
            p.end();
            p.seen = Some(p.step(None));
        }
        self.record_prompt();
    }

    /// A name typed that starts over (`Folders::restart_at`) drops what was
    /// before it.
    fn start_over(&mut self) {
        let Some(p) = &mut self.prompt else {
            return;
        };
        let start = p.last_name(&p.answer()).start;
        let name: String = p.text[start..].iter().collect();
        let at = self.folders.restart_at(&name);
        if at > 0 {
            let gone = name[..at].chars().count();
            p.text.drain(start..start + gone);
            p.cursor = p.cursor.saturating_sub(gone);
        }
    }

    /// Asks what's in the folder typed, if it isn't the one listed. Keys
    /// typed ahead wait for it, so `Tab` completes from it.
    fn list_folder(&mut self) {
        let Some(p) = &self.prompt else {
            return;
        };
        let name = p.last_name(&p.listed_for()).text;
        let path = split_path(&name).0.to_string();
        if p.folder.as_ref().is_some_and(|f| f.path == path) {
            return;
        }
        let id = self.new_request_id();
        self.requests.push(Request::ListFolder {
            id,
            path: self.folders.tidy(&path),
        });
        self.pending
            .insert(id, Pending::ListFolder { path: path.clone() });
        if let Some(p) = &mut self.prompt {
            p.folder = Some(Folder {
                path,
                entries: None,
            });
        }
    }

    /// Lists the buffers, by name, as files are.
    fn list_buffers(&mut self) {
        if self.prompt.as_ref().is_none_or(|p| p.folder.is_some()) {
            return;
        }
        let entry = |&b: &BufferId| FolderEntry {
            name: self.buffers[b].name.clone(),
            folder: false,
        };
        let mut entries: Vec<_> = self.listed_buffers().iter().map(entry).collect();
        entries.sort_by_key(|e| (e.name.to_lowercase(), e.name.clone()));
        if let Some(p) = &mut self.prompt {
            p.folder = Some(Folder {
                path: String::new(),
                entries: Some(entries),
            });
        }
    }
}

/// The list itself.
impl Editor {
    /// Whether the menu up is a list of files.
    pub(super) fn files_listed(&self) -> bool {
        self.menu.as_ref().is_some_and(|m| m.files().is_some())
    }

    /// Makes the list, if it isn't the one for what's in the prompt; none if
    /// nothing matches.
    pub(super) fn offer_files(&mut self) {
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
        if self.listed_now().is_some() {
            self.list_stays = None;
            self.pick_again();
            return;
        }
        let answer = p.listed_for();
        let name = p.last_name(&answer);
        let (path, start) = p.purpose.split(&name.text);
        let entries = folder.entries.as_deref().unwrap_or_default();
        let (names, wild) = p.files_for(path, entries, start, &self.folders.here);
        if names.is_empty() {
            self.menu = None;
            return;
        }
        let before = p.names_before(&answer);
        let find = |name: String| {
            let is_it = |n: &String| p.purpose.answer_for(path, n, &self.folders) == name;
            names.iter().position(is_it)
        };
        let named = before
            .iter()
            .filter_map(|n| find(self.name_listed(p, &n.text)));
        let named: Vec<usize> = named.collect();
        let (first, starts) = match (start, named.last()) {
            // With no name begun, only a place for Up and Down to leave.
            ("", Some(&i)) => (i, Starts::Place),
            ("", None) => match self.current_listed(p).and_then(find) {
                Some(i) if before.is_empty() => (i, Starts::Current),
                i => (i.unwrap_or(0), Starts::Place),
            },
            _ => (0, Starts::Match),
        };
        let stays = self.list_stays.take();
        let stays = stays.and_then(|t| names.iter().position(|n| *n == t));
        let (first, starts) = stays.map_or((first, starts), |i| (i, Starts::Place));
        let entry = |text: String| Entry {
            keys: Vec::new(),
            label: String::new(),
            text,
            shortcut: String::new(),
            every: Vec::new(),
        };
        self.menu = Some(Menu {
            title: self.list_title(p, path),
            entries: names.into_iter().map(entry).collect(),
            selected: first,
            unselected: false,
            clicked: self.clicked.or(self.menu_clicked),
            hovered: None,
            place: Place::default(),
            choices: Some(Choices {
                asked: p.recorded.unwrap_or_default(),
                files: Some(FileList {
                    folder: folder.path.clone(),
                    chose: None,
                    wild,
                    several: p.takes_several(),
                    first,
                    starts,
                    named,
                }),
                typed: answer,
                no_match: false,
            }),
        });
        self.pick_again();
        self.place_menu();
    }

    /// The question, and which folder it is, in full.
    fn list_title(&self, p: &Prompt, path: &str) -> String {
        let label = p.label.split(" [").next().unwrap_or_default();
        let label = label.trim_end().trim_end_matches(':');
        let folder = self.folders.in_full(path);
        match p.purpose.asks_for_buffer() || folder.is_empty() {
            true => label.to_string(),
            false => format!("{label}: {folder}"),
        }
    }

    /// A name in an answer as picking it would put it there.
    fn name_listed(&self, p: &Prompt, name: &str) -> String {
        match p.purpose.asks_for_buffer() {
            true => match self.buffer_named(name) {
                Some(b) => self.buffers[b].name.clone(),
                None => name.to_string(),
            },
            false => self.folders.in_full(name),
        }
    }

    /// The same for the current buffer or its file.
    fn current_listed(&self, p: &Prompt) -> Option<String> {
        let current = &self.buffers[self.buffer_behind()];
        match p.purpose.asks_for_buffer() {
            true => Some(current.name.clone()),
            false => current.path.as_deref().map(|f| self.folders.in_full(f)),
        }
    }

    /// The list, if it's the one for what's in the prompt now (keys typed
    /// ahead don't wait for it), or that was picked from it.
    fn listed_now(&self) -> Option<(&Menu, &FileList)> {
        let (menu, p) = (self.menu.as_ref()?, self.prompt.as_ref()?);
        let (choices, files) = (menu.choices.as_ref()?, menu.files()?);
        let answer = p.listed_for();
        let same = choices.typed == answer || files.chose.as_ref() == Some(&answer);
        let folder = &p.folder.as_ref()?.path;
        (same && files.folder == *folder).then_some((menu, files))
    }
}

/// Picking from it.
impl Editor {
    /// Puts an entry in the prompt, after the folder listed (not one picked
    /// before), in place of the name being typed, the list staying as it is.
    pub(super) fn choose_file(&mut self, entry: usize) {
        let (Some(menu), Some(p)) = (&mut self.menu, &mut self.prompt) else {
            return;
        };
        let Some(name) = menu.entries.get(entry).map(|e| e.text.clone()) else {
            return;
        };
        menu.selected = entry;
        let Some(files) = menu.files_mut() else {
            return;
        };
        let name = p.purpose.answer_for(&files.folder, &name, &self.folders);
        p.set_answer(&p.with_name(&name));
        files.chose = Some(p.answer());
        self.record_prompt();
    }

    /// A click on an entry: a folder is listed, and a file is the answer.
    pub(super) fn click_file(&mut self, entry: usize) {
        let files = self.prompt.as_ref().map(|p| p.purpose.asks_for_file());
        let clicked = self.menu.as_ref().and_then(|m| m.entries.get(entry));
        let folder = files == Some(true) && clicked.is_some_and(|e| e.text.ends_with('/'));
        self.choose_file(entry);
        if folder {
            self.take_pick();
            self.follow_prompt(true);
        } else {
            self.input
                .push_back(Input::Key(Key::Char('\r'), Origin::Typed));
        }
        self.process_input();
    }

    /// Which entries the list highlights: what Return opens, or goes to. Those
    /// named, the one picked or typed in full (`./` for the folder), every one wildcards
    /// match, or the current file, Return staying in it. The cursor, which
    /// Up and Down move, has a `>` of its own.
    pub(super) fn lit_files(&self) -> Vec<bool> {
        let (Some(menu), Some(p)) = (&self.menu, &self.prompt) else {
            return Vec::new();
        };
        let Some(files) = menu.files() else {
            return Vec::new();
        };
        let picked = self.file_picked();
        let current = !picked && files.starts == Starts::Current && menu.selected == files.first;
        // A folder after other names only starts the next.
        let alone = p.names_before(&p.answer()).is_empty();
        let entries = menu.entries.iter().enumerate();
        let lit = |(i, e): (usize, &Entry)| {
            files.opens_all()
                || files.is_named(i)
                || current && i == files.first
                // The folder in the prompt, `./`, unless it's on the current
                // file, which Return stays in.
                || (picked || !current && (alone || !e.text.ends_with('/')))
                    && self.in_prompt(p, files, e)
                // With nothing there, Return puts in the folder listed.
                || alone && p.unnamed() && !p.for_user && e.text == "./"
        };
        entries.map(lit).collect()
    }

    /// Whether an entry is the last name in the prompt.
    fn in_prompt(&self, p: &Prompt, files: &FileList, entry: &Entry) -> bool {
        let name = p.last_name(&p.answer()).text;
        !name.is_empty() && {
            let entry = p
                .purpose
                .answer_for(&files.folder, &entry.text, &self.folders);
            match p.purpose.asks_for_buffer() {
                true => entry == name,
                false => entry == self.folders.in_full(&name),
            }
        }
    }

    /// Ctrl+click, or `Tab`, on an entry, where several can be named: it's added, as if
    /// picked and a comma typed, or if it's named already, taken out. Taken
    /// out of what wildcards match, the others are named in their place.
    /// False if it can't be, so it's only a click.
    pub(super) fn add_file(&mut self, entry: usize) -> bool {
        let (Some(menu), Some(mut p)) = (&self.menu, self.prompt.clone()) else {
            return false;
        };
        let (Some(files), Some(e)) = (menu.files(), menu.entries.get(entry)) else {
            return false;
        };
        let buffers = p.purpose.asks_for_buffer();
        if !p.takes_several() || (e.text.ends_with('/') && !buffers) {
            return false;
        }
        let name = p.purpose.answer_for(&files.folder, &e.text, &self.folders);
        // The folder for the next name, as short as the names.
        let folder = |path: &str| match buffers {
            true => String::new(),
            false => p.quoted(&without_dot(&self.folders.folder_in_full(path))),
        };
        if files.opens_all() {
            // The folder as the pattern has it.
            let pattern = p.last_name(&p.answer()).text;
            let path = p.purpose.split(&pattern).0.to_string();
            let others = menu.entries.iter().enumerate().filter(|(i, _)| *i != entry);
            let others = others.map(|(_, e)| {
                let name = p.purpose.answer_for(&files.folder, &e.text, &self.folders);
                p.quoted(&name) + ","
            });
            let others: String = others.collect();
            p.set_answer(&format!("{}{others}{}", p.with_name(""), folder(&path)));
        } else if files.is_named(entry) {
            let before = p.names_before(&p.answer());
            let is_it = |n: &&Name| self.name_listed(&p, &n.text) == name;
            if let Some(found) = before.iter().find(is_it).cloned() {
                p.take_out(&found);
            }
        } else {
            p.set_answer(&format!("{},{}", p.with_name(&name), folder(&files.folder)));
        }
        // The list made again starts where it was, Up and Down going on
        // from it.
        self.list_stays = Some(e.text.clone());
        // Moves that picked a file only chose which: undoing takes them back
        // with it.
        if self.file_picked()
            && let Some(before) = p.undo.pop()
        {
            p.seen = Some(before);
        }
        self.prompt = Some(p);
        self.track_prompt();
        self.record_prompt();
        self.follow_prompt(true);
        true
    }

    /// Whether what's in the prompt was put there by picking, so a folder
    /// there isn't listed until it's taken, by Return, `Tab` or a click.
    fn file_picked(&self) -> bool {
        let files = self.menu.as_ref().and_then(|m| m.files());
        let chose = files.and_then(|f| f.chose.as_ref());
        chose.is_some_and(|c| self.prompt.as_ref().is_some_and(|p| p.answer() == *c))
    }

    /// What's been picked is taken, as if typed.
    fn take_pick(&mut self) {
        if let Some(files) = self.menu.as_mut().and_then(|m| m.files_mut()) {
            files.chose = None;
        }
    }

    /// The same, the list starting again as it was.
    pub(crate) fn forget_pick(&mut self) {
        self.take_pick();
        if let Some(menu) = &mut self.menu
            && let Some(first) = menu.files().map(|f| f.first)
        {
            menu.selected = first;
        }
    }

    /// If what's in the prompt was picked, what was typed when the list was
    /// made.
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

    /// A pick brought back by undoing or redoing is selected in its list
    /// again, as it was when picked.
    fn pick_again(&mut self) {
        let (Some(menu), Some(p)) = (&mut self.menu, &mut self.prompt) else {
            return;
        };
        let answer = p.answer();
        let Some((_, pick)) = p.repick.take_if(|(_, pick)| *pick == answer) else {
            return;
        };
        let Some(folder) = menu.files().map(|f| f.folder.clone()) else {
            return;
        };
        let name = p.last_name(&pick).text;
        let is_it = |e: &Entry| p.purpose.answer_for(&folder, &e.text, &self.folders) == name;
        if let Some(i) = menu.entries.iter().position(is_it) {
            menu.selected = i;
            if let Some(files) = menu.files_mut() {
                files.chose = Some(pick);
            }
        }
    }
}

/// Keys.
impl Editor {
    /// A key typed while the list is up, if it's the list's: Up, Down and
    /// the page keys pick, and Return on a folder lists it. The rest are the
    /// prompt's.
    pub(super) fn file_key(&mut self, key: Key) -> bool {
        match key {
            Key::Char('\r') => self.list_on_return(),
            Key::Named(Named::Up | Named::Down | Named::PageUp | Named::PageDown) => {
                self.move_in_files(key);
                true
            }
            _ => false,
        }
    }

    /// Return lists the folder it's on, the question staying, as `Tab` does.
    /// False if it's on none, so it ends the question.
    fn list_on_return(&mut self) -> bool {
        let picked = self.file_picked();
        let (Some(menu), Some(p)) = (&self.menu, &mut self.prompt) else {
            return false;
        };
        // With the current file highlighted and none named, it's the one
        // you're in already.
        let on_current = !picked
            && menu
                .files()
                .is_some_and(|f| f.starts == Starts::Current && f.first == menu.selected);
        if !p.purpose.asks_for_file() || on_current {
            return false;
        }
        let name = p.last_name(&p.answer()).text;
        // The folder a name after a comma or space started with is no name,
        // and after `^@` in a macro being remembered there needn't be one.
        let needs_none = p.for_user || p.only_started(&self.folders);
        if name == "~" {
            // The home folder, as `Tab` takes it.
            if self.complete_prompt().is_err() {
                return true;
            }
        } else if p.unnamed() && !p.for_user {
            // The folder listed is the current one.
            p.set_answer(&p.quoted(&self.folders.folder_in_full("")));
            self.record_prompt();
        } else if name.ends_with(['/', '\\']) && (picked || !needs_none) {
            self.take_pick();
        } else {
            return false;
        }
        self.follow_prompt(true);
        true
    }

    /// Up and Down: the first Down takes the entry highlighted, unless it's
    /// only where the list starts, or the prompt has it already.
    fn move_in_files(&mut self, key: Key) {
        let picked = self.file_picked();
        let (Some(menu), Some(p)) = (&self.menu, &self.prompt) else {
            return;
        };
        let (Some(files), Some(entry)) = (menu.files(), menu.entries.get(menu.selected)) else {
            return;
        };
        let at_start = files.starts != Starts::Match && menu.selected == files.first;
        let in_prompt = self.in_prompt(p, files, entry);
        let to = match key {
            Key::Named(Named::Down) if !(picked || at_start || in_prompt) => Some(menu.selected),
            _ => menu.moved(key),
        };
        if let Some(to) = to {
            self.choose_file(to);
        }
    }

    /// `Tab` at the prompt (new): the answer selected in the list, or else
    /// the first that begins with what's typed, in the prompt. A folder's
    /// then listed. Where several can be named, a file is selected, or
    /// taken out, as with Ctrl+click: the next name starts after it. Without
    /// a list, as in the original, it types a tab.
    pub(crate) fn complete_prompt(&mut self) -> CommandResult {
        // In the find box, the other field.
        if let Some(r) = self.find_tab() {
            return r;
        }
        if let Some(selected) = self.select_on_tab() {
            return selected;
        }
        let p = self.prompt_mut()?;
        // A pick just brought back by undoing is taken as it is.
        if p.listed_for() != p.answer() {
            p.repick = None;
            return Ok(());
        }
        let p = &*p;
        let listed = p.folder.as_ref().is_some_and(|f| f.entries.is_some());
        if !listed && p.choices.is_empty() {
            return self.prompt_insert('\t');
        }
        let answer = match listed {
            true => self.file_to_complete(),
            false => self.choice_to_complete(),
        };
        let answer = answer.ok_or_else(CommandError::bell)?;
        self.prompt_mut()?.set_answer(&answer);
        let p = self.prompt.as_ref().ok_or_else(CommandError::bell)?;
        // Typed ahead of the list, a file is selected all the same.
        let name = p.last_name(&answer).text;
        if listed && p.takes_several() && !name.ends_with(['/', '\\']) {
            let next = match p.purpose.asks_for_buffer() {
                true => String::new(),
                false => {
                    let path = p.purpose.split(&name).0;
                    p.quoted(&without_dot(&self.folders.folder_in_full(path)))
                }
            };
            self.prompt_mut()?.set_answer(&format!("{answer},{next}"));
        }
        self.take_pick();
        self.record_prompt();
        Ok(())
    }

    /// `Tab` on a file in the list, where several can be named: it's
    /// selected or taken out. None if it completes instead.
    fn select_on_tab(&mut self) -> Option<CommandResult> {
        let p = self.prompt.as_ref().filter(|p| p.takes_several())?;
        let buffers = p.purpose.asks_for_buffer();
        let (menu, _) = self.listed_now()?;
        let entry = menu.entries.get(menu.selected)?;
        if entry.text.ends_with('/') && !buffers {
            return None;
        }
        let i = menu.selected;
        Some(match self.add_file(i) {
            true => Ok(()),
            false => Err(CommandError::bell()),
        })
    }

    /// The answer with the file `Tab` completes it with.
    fn file_to_complete(&self) -> Option<String> {
        let p = self.prompt.as_ref()?;
        let (path, name) = match self.listed_now() {
            // After the folder listed, which isn't the prompt's if a folder
            // was picked.
            Some((menu, files)) => {
                let entry = menu.entries.get(menu.selected)?;
                (files.folder.clone(), entry.text.clone())
            }
            None => {
                let name = p.last_name(&p.answer());
                let (path, start) = p.purpose.split(&name.text);
                let entries = p.folder.as_ref()?.entries.as_deref()?;
                let (names, _) = p.files_for(path, entries, start, &self.folders.here);
                (path.to_string(), names.into_iter().next()?)
            }
        };
        Some(p.with_name(&p.purpose.answer_for(&path, &name, &self.folders)))
    }

    /// The same at a question with a menu of its answers.
    fn choice_to_complete(&self) -> Option<String> {
        let p = self.prompt.as_ref()?;
        let answer = p.answer();
        let shown = self.menu.as_ref().filter(|m| {
            let choices = m.choices.as_ref();
            choices.is_some_and(|c| !c.no_match && c.typed == answer)
        });
        if let Some(entry) = shown.and_then(|m| m.entries.get(m.selected)) {
            return Some(entry.text.clone());
        }
        let wanted = answer.trim().to_lowercase();
        let begins = |c: &&String| c.to_lowercase().starts_with(&wanted);
        p.choices.iter().find(begins).cloned()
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
            rec.push(Input::Paste(p.tidied(&self.folders)));
        }
    }
}
