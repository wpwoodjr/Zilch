//! The editor: owns everything and reacts to events (plan sections 3.1, 3.3).

use crate::bindings::{Action, Bindings, CursorShape, Exit, Lookup, Mode};
use crate::buffer::{Buffer, BufferId, Change, LoadState, Outside};
use crate::column;
use crate::commands::{self, Command, CommandError, CommandResult, CountRule};
use crate::encoding;
use crate::keys::{Area, Base, Gesture, Key, Named};
use crate::paths::Folders;
use crate::prompt::{Prompt, Purpose, Recall, Where, is_yes};
use crate::requests::{FolderEntry, IoError, IoErrorKind, Request, RequestId, Response};
use crate::screen::{Frame, Kind, LineLayout, Row, Span, Style, columns, plain_row, row_of};
use crate::text::Text;
use crate::window::{Window, WindowId};
use slotmap::SlotMap;
use std::collections::{HashMap, VecDeque};
use std::ops::Range;
use std::rc::Rc;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// Input waiting to be processed. Typed keys, macro keys and pastes share one
/// queue, which waits while a request is outstanding.
#[derive(Clone, Debug)]
pub(crate) enum Input {
    Key(Key, Origin),
    Paste(String),
    /// The rest of a repeat count: run the command `remaining` more times.
    Repeat {
        cmd: &'static Command,
        remaining: usize,
        /// A `select_` movement: the selection follows each.
        select: bool,
        /// It's in the undo step of the command or macro it's part of.
        one_step: bool,
    },
    /// Run a macro's keys, `remaining` times.
    Macro {
        body: Rc<[Input]>,
        remaining: usize,
    },
}

/// Most inputs handled before returning to the front end, so the interrupt
/// key is seen during long repeats and macros (plan section 3.1).
const SLICE: usize = 2000;

/// Where a key came from. A typed key in control mode starts a new undo
/// group; keys from a macro don't, so a macro run undoes in one step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Origin {
    Typed,
    Macro,
}

/// What to do when a request's response arrives. Holds only IDs, which are
/// checked again when it resumes.
#[derive(Clone, Debug)]
pub(crate) enum Pending {
    Load(BufferId),
    /// Reading a file's checkpoint (`--recover`).
    Recover(BufferId),
    /// New: reading the file of a buffer recovered from its checkpoint, for
    /// what its change marks compare with (`changes.rs`).
    SavedLines(BufferId),
    /// Writing the region to a file (`^P`).
    WriteRegion {
        path: String,
    },
    Save {
        buffer: BufferId,
        /// The file written: the buffer's own, or with `rename` a new one
        /// that becomes the buffer's file (`ww`).
        path: String,
        rename: bool,
        /// The undo state being written, for marking the save point.
        token: u64,
        then: Then,
    },
    /// `xg`, or the macro file at start-up.
    ReadMacros {
        path: String,
        at_start: bool,
    },
    /// `xw`.
    WriteMacros {
        path: String,
    },
    /// `wr`: replacing the buffer's text with a file's.
    ReadInto {
        buffer: BufferId,
        path: String,
    },
    /// New: `revert_buffer`, reading the buffer's own file again.
    Revert {
        buffer: BufferId,
        path: String,
    },
    /// New: reading a file again that's changed outside (`outside.rs`).
    Reload {
        buffer: BufferId,
        path: String,
    },
    /// `wi`: inserting a file at the cursor.
    InsertFrom {
        buffer: BufferId,
        path: String,
    },
    /// New: listing a folder for the question for a file at the prompt.
    ListFolder {
        path: String,
    },
    /// New: reading the system clipboard for `^V`.
    ReadClipboard(crate::selection::AfterClipboard),
    /// New: reading the file a diff preview compares its buffer with.
    DiffBase {
        diff: BufferId,
        path: String,
    },
    /// New: which commit a diff with git's read.
    DiffCommit {
        diff: BufferId,
    },
    /// New: the commits that changed `source`'s file, for `bdg`'s menu.
    GitLog {
        source: BufferId,
    },
    /// New: how far back from HEAD a diff's commit is now.
    DiffBack {
        diff: BufferId,
        commit: String,
    },
    /// `wv` or `wc` answered with wildcards or several names: listing their
    /// folders, the last of `folders` now, to open what they name.
    OpenNamed {
        answer: String,
        to: Where,
        folders: Vec<(String, Listing)>,
    },
}

/// What to do after a successful write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Then {
    Nothing,
    /// Carry on exiting, unless something else has been modified.
    ExitCheckAll,
    /// Write the next modified file, then exit if `exit`.
    WriteAll {
        exit: bool,
    },
}

/// A command that reads the next key itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReadNext {
    /// Insert-mode `\`: insert the next character as it is (the original's
    /// `mp_get_mapping` with no template for it). Rubout cancels.
    InsertLiteral,
    /// Prompt `\`: the next character as it is, `@` for NUL, or an octal
    /// code: its value so far, and how many digits.
    PromptQuote,
    PromptOctal(u64, usize),
    /// New: insert-mode `\0`: an octal code, as at a prompt (the user's,
    /// 2027-01-01): its value so far, and how many digits.
    TextOctal(u64, usize),
}

pub struct Editor {
    pub(crate) buffers: SlotMap<BufferId, Buffer>,
    pub(crate) windows: SlotMap<WindowId, Window>,
    /// Windows on the screen, top to bottom.
    pub(crate) window_order: Vec<WindowId>,
    pub(crate) current: WindowId,
    /// Pages not on the screen, by number.
    pub(crate) pages: std::collections::BTreeMap<i64, crate::pages::Page>,
    /// The number of the page on the screen.
    pub(crate) page: i64,
    /// The buffer list or help, shown over the windows until Return.
    pub(crate) special: Option<crate::windows::Special>,
    /// Files written so far by `wa` or `^Q`.
    written: usize,
    /// The next buffer's creation number.
    pub(crate) next_serial: u64,
    pub(crate) bindings: Bindings,
    /// The Markdown bindings file loaded, if any: help is made from it.
    pub(crate) bindings_file: Option<crate::md_bindings::BindingsFile>,
    /// The bindings file's name and text, to load it again with other
    /// options.
    bindings_source: Option<(String, String)>,
    /// The bindings options on (`%when NAME`), sorted.
    binding_options: Vec<String>,
    pub(crate) mode: Mode,
    /// The map the current buffer was in before this one (`exit=previous`);
    /// kept per buffer, as the mode is.
    pub(crate) previous_mode: Option<Mode>,
    /// What the last command was, for undo: a run of typing, or of
    /// Backspace, is one step.
    last_run: Option<Run>,
    pub(crate) input: VecDeque<Input>,
    /// Keys typed so far of a multi-key command.
    pub(crate) prefix: Vec<Key>,
    /// Repeat count being typed.
    count: Option<usize>,
    /// The menu of keys that can follow `prefix`.
    pub(crate) menu: Option<crate::menu::Menu>,
    /// When the next preview waiting for a pause is laid out.
    pub(crate) preview_due: Option<u64>,
    /// Where the click was that opened the menu the last key was typed in.
    pub(crate) menu_clicked: Option<(usize, usize)>,
    /// The entry a list of files made again starts on, as Ctrl+click or
    /// `Tab` left it.
    pub(crate) list_stays: Option<String>,
    /// A `select_` movement is running.
    pub(crate) selecting: bool,
    /// Whether menus pop up by themselves (`--no-popup-menu`).
    pub(crate) menus_pop_up: bool,
    /// Whether the first key of `prefix` was typed, or a macro left it
    /// waiting for a typed one.
    pub(crate) prefix_typed: bool,
    /// The command running is a macro's, or has a repeat count: the commands
    /// that close the undo group themselves (a paste, moving lines) leave it
    /// open, so a macro run, or a command and its count, is one step.
    pub(crate) one_step: bool,
    /// New: the key being run came from a macro, so a failure says the
    /// macro stopped.
    from_macro: bool,
    /// Where the pointer was, if the last input was the mouse's.
    pub(crate) clicked: Option<(usize, usize)>,
    /// The last key of the command being run (the original's
    /// `pu_last_key_struck`), for self-inserting commands.
    last_key: Key,
    pasted: String,
    pub(crate) read_next: Option<ReadNext>,
    pub(crate) prompt: Option<Prompt>,
    /// New: a command of the text's is working on the answer, in a buffer
    /// of its own (`run_on_answer`).
    on_answer: bool,
    /// New: the button went down in an answer, here: a drag selects from
    /// there.
    pub(crate) answer_drag: Option<usize>,
    /// The window and buffer the mode belongs to, to notice moving to
    /// another (`check_focus`).
    pub(crate) focus: Option<(WindowId, BufferId)>,
    pub(crate) recall: Recall,
    /// New: searches and query replaces have their own.
    pub(crate) search_recall: Recall,
    /// New: the folder of the last file named at a question for one, which
    /// the next question for one starts with (kept in sessions).
    pub(crate) last_folder: String,
    /// The folder Zilch started in and the home folder, if the front end
    /// says (`set_current_folder`, `set_home_folder`): names are made as
    /// short as they can be, or in full, from them, and two are told to be
    /// the same file.
    pub(crate) folders: Folders,
    /// The column `u` and `i` keep to while they're repeated (the original's
    /// `hugcol`); `usize::MAX` for the end of the line.
    hug: Option<usize>,
    /// Where the cursor was when the current undo group began.
    group_start: Option<(BufferId, usize)>,
    /// New: the selection then, the only one undoing the step selects
    /// again: one a macro made and deleted wasn't there before it.
    pub(crate) group_selection: Option<(usize, usize)>,
    /// The count given to a command that takes it as an argument.
    arg: Option<usize>,
    /// Typed input since `[`, while defining a keyboard macro.
    pub(crate) recording: Option<Vec<Input>>,
    /// How much of that came before the keys of the current command.
    pub(crate) recorded_before: usize,
    /// The menu whose entry opened the one that's up, for Left to go back
    /// to (`Alt+Z w`, the window's menu from Zilch's).
    pub(crate) menu_from: Option<crate::menu::MenuFrom>,
    /// Keyboard macros 0-9; 0 is the one last defined (`MACRO.RAT`).
    pub(crate) keyboard_macros: [Option<Rc<[Input]>>; 10],
    /// The languages, from mapping files; 0 is plain text.
    pub(crate) languages: Vec<crate::mappings::Language>,
    pub(crate) mapping_warnings: Vec<String>,
    /// Templates being filled in, the innermost last, for Tab.
    pub(crate) snippets: Vec<crate::mappings::Snippet>,
    /// A command selected a template's field: the selection stays after it.
    pub(crate) keep_selection: bool,
    /// Where the last template began, for `\` Rubout.
    pub(crate) cancel_mark: Option<crate::mappings::CancelMark>,
    /// A mouse drag under way, and the last press, for double-clicks.
    pub(crate) drag: Option<crate::mouse::Drag>,
    /// Windows show line numbers (`wk`).
    pub line_numbers: bool,
    /// New: files show where they've changed since saved, in their line
    /// numbers and scroll columns (`changes.rs`).
    pub change_marks: bool,
    /// New: the cursor's line shaded in a map with `line=tint`, insert
    /// mode in `default` (the user's, 2026-12-31).
    pub insert_line: bool,
    /// New: every colour, not only the 256, as `toggle_true_colour` last
    /// chose, kept in the session; until then the front end's own guess,
    /// `true_colour_default` (the user's, 2027-01-01).
    pub true_colour_chosen: Option<bool>,
    pub true_colour_default: bool,
    /// New: the commits that changed the file `bdg` last asked about, for
    /// what's picked from them or typed (preview.rs).
    pub(crate) git_commits: Vec<crate::requests::GitLogEntry>,
    /// New: `\?`'s characters, built in and the user's (characters.rs).
    pub(crate) characters: Vec<crate::characters::Character>,
    /// New diffs side by side, as the last `bdt` left one (the user's,
    /// 2026-12-30); a session keeps it.
    pub diffs_side_by_side: bool,
    /// The diff window last gone into or opened: of several beside a file,
    /// the one its Diff menu's `t`, `r`, `n` and `p` are for.
    pub(crate) last_diff: Option<WindowId>,
    /// Lines' rows, worked out once per change (rows.rs).
    pub(crate) row_cache: std::cell::RefCell<crate::rows::RowCache>,
    pub(crate) last_press: Option<(u64, u16, u16)>,
    /// New: the last scroll, when, and the window (or pane) and area it
    /// scrolled, so a swipe goes on scrolling it.
    pub(crate) last_wheel: Option<(u64, crate::window::WindowId, crate::keys::Area)>,
    /// Presses in a row in the same place (a double-click is 2).
    pub(crate) clicks: u8,
    /// The window whose mode line a run of clicks started on, as it may
    /// have moved from under the pointer since.
    pub(crate) clicked_mode_line: Option<WindowId>,
    /// What fitting a window on this page did last, for
    /// `toggle_fill_window` to undo.
    pub(crate) filled: Option<crate::windows::Filled>,
    /// The cell of the last press or drag, while the button is down.
    pub(crate) drag_cell: Option<(u16, u16)>,
    /// New: the sizes when a mode line or divider was pressed, for each step
    /// of dragging it to start from.
    pub(crate) drag_start: Option<crate::mouse::DragStart>,
    /// How many times the screen has taken lines from windows (sizes.rs).
    pub(crate) squeezes: u64,
    /// A window whose mode line was pressed, to become current when the
    /// button's let go, and whether it's been dragged instead.
    pub(crate) pressed_mode_line: Option<(WindowId, bool)>,
    /// New: a squashed window a click on its mode line opened, which
    /// another click squashes again while the sizes are as that left them.
    pub(crate) peeked: Option<crate::mouse::Peek>,
    /// The pane last seen as current (`open_current_window`), to know when
    /// another is gone into.
    pub(crate) entered: Option<WindowId>,
    /// New: a run of `we`, `ws`, `pe` and `ps` going on, with the window
    /// (`Axis::Rows`) or pane `ws` or `ps` last shrank; sizes are noted when
    /// it ends (sizes.rs).
    pub(crate) sizing_run: Option<Option<(crate::sizes::Axis, WindowId)>>,
    /// New: the pane whose divider the button went down on, and whether
    /// it's moved since.
    pub(crate) pressed_divider: Option<(WindowId, bool, usize)>,
    /// New: a press on a scroll marker, whether it's been dragged, and the
    /// clicks counted before it, to be a click on what's under it if it
    /// isn't (marker.rs).
    pub(crate) pressed_marker: Option<crate::mouse::MarkerPress>,
    /// While that click is made: the marker isn't hit.
    pub(crate) past_marker: bool,
    /// What `Save` holds was a whole line, copied or cut with nothing
    /// selected: `paste_copied` puts it in as a line.
    pub(crate) save_is_line: bool,
    /// The buffers the buffer list shows, a row each.
    pub(crate) listed: Vec<BufferId>,
    /// The buffer being edited, and the one before it: not help or the
    /// buffer list.
    pub(crate) recent: (Option<BufferId>, Option<BufferId>),
    /// The lines collected in `Save` by cuts in a row: 0 if the last
    /// command wasn't a cut of lines.
    pub(crate) cut_lines: usize,
    /// Something else may be on the system clipboard since Zilch last put
    /// text there (`clipboard_may_be_stale`).
    pub(crate) clipboard_stale: bool,
    /// The front end can read the system clipboard, for `^V`
    /// (`set_clipboard_readable`).
    pub(crate) clipboard_readable: bool,
    /// The modifiers held at the press.
    pub(crate) drag_mods: crate::keys::Mods,
    /// While the button is held after a drag across text: when `<Drag>`
    /// comes again with the pointer where it is.
    pub(crate) drag_repeat: Option<u64>,
    /// When dragging last scrolled the window, for its pace.
    pub(crate) drag_scrolled: Option<u64>,
    /// Where the last mouse event happened, for the command bound to it.
    pub(crate) pointer: Option<crate::mouse::Pointer>,
    /// The shell command running (`xdcl`).
    pub(crate) command: Option<crate::shell::Running>,
    /// New: the shell in the Session log, and whether the front end can run
    /// one.
    pub(crate) log_shell: Option<crate::log_shell::LogShell>,
    pub(crate) shell_in_log: bool,
    /// The window `toggle_session_shell` went to the log from.
    pub(crate) shell_from: Option<WindowId>,
    /// What's been typed for it, and for those before it, for Up and Down.
    pub(crate) shell_commands: Vec<String>,
    /// The calculator's registers (`xc`).
    pub(crate) calc: crate::calc::Calc,
    /// The default macro file.
    pub(crate) macro_file: Option<String>,
    /// The search string, as typed (`SEARCH.RAT`), and what finds it.
    pub(crate) search: String,
    pub(crate) finder: Option<regex_automata::meta::Regex>,
    /// New: the find box, while it's open (find.rs), and how it searches.
    pub(crate) find: Option<crate::find::FindBox>,
    /// After a press that closed the find box where it took rows above the
    /// text: from which screen row, and by how many rows, the rest of that
    /// press, to its release, is moved up, as the text was.
    pub(crate) mouse_shift: Option<(u16, u16)>,
    /// The wheel has scrolled the find box's window, leaving its cursor,
    /// the match, where it was, perhaps out of sight: how the window was
    /// before (its top, sideways scroll and slide), to go back to at the
    /// next key if the cursor is out of sight (the user's, 2026-12-27).
    pub(crate) find_scrolled: Option<(usize, usize, usize)>,
    pub(crate) find_options: crate::find::FindOptions,
    /// What the find box's replace field had last.
    pub(crate) replacement: String,
    /// Which way the last search went, for `search_again` (new).
    pub(crate) search_forward: bool,
    /// New: where searches look, a selection of more than one line when
    /// the question was asked (search.rs); and one waiting for the answer.
    pub(crate) search_scope: Option<crate::search::Scope>,
    pub(crate) scope_asked: Option<(usize, usize)>,
    /// A query replace in progress (`CHANGE.BND`).
    /// Columns that `^B`, `^V` and insert-mode `^E`, `^W` indent by (the
    /// original's `se_indent`).
    pub(crate) indent_step: usize,
    /// The front end's clock, from the last tick, in milliseconds.
    pub(crate) now: u64,
    /// How the file was that the response being handled read or wrote.
    pub(crate) stamp: Option<crate::requests::FileStamp>,
    /// Looking for files changed outside (`outside.rs`).
    pub(crate) outside: crate::outside::Watch,
    /// When input last arrived.
    pub(crate) last_input: u64,
    /// How long after a change a checkpoint is written, in milliseconds.
    pub(crate) checkpoint_interval: u64,
    pub(crate) message: String,
    /// The message says how many files were opened (and where), so reading
    /// them adds to it rather than replacing it.
    pub(crate) opened_several: bool,
    pub(crate) requests: Vec<Request>,
    pub(crate) pending: HashMap<RequestId, Pending>,
    /// The buffer standard input goes to (stdin.rs).
    pub(crate) standard_input: Option<BufferId>,
    next_request: u64,
    pub(crate) width: u16,
    pub(crate) height: u16,
    /// Deleting and word movement cross line boundaries (`/CRoss_lines`).
    cross_lines: bool,
    /// New: files start in readonly mode when read (`--readonly`).
    pub(crate) readonly_files: bool,
    /// New: the map buffers start in, and leaving readonly mode goes to for
    /// one that began there (`--initial-edit-mode`); else the bindings'
    /// first.
    initial_edit_mode: Option<Mode>,
    /// New: the fewest lines each window gets when several files are opened
    /// at once (`--window-lines`).
    pub(crate) window_lines: usize,
    /// New: the fewest columns each half of a split pane gets, and the other
    /// panes are left.
    pub(crate) min_pane_columns: usize,
    exiting: bool,
}

impl Editor {
    /// A new editor with the built-in bindings and one empty buffer.
    pub fn new(width: u16, height: u16) -> Self {
        let mut buffers = SlotMap::with_key();
        let mut windows = SlotMap::with_key();
        let mut main = Buffer::new("main", None);
        let (dot, top) = (main.new_position(0), main.new_position(0));
        let buffer = buffers.insert(main);
        let current = windows.insert(Window {
            width: width as usize,
            ..Window::new(buffer, dot, top, 1)
        });
        let mut e = Editor {
            buffers,
            windows,
            window_order: vec![current],
            current,
            pages: Default::default(),
            page: 0,
            special: None,
            written: 0,
            next_serial: 1,
            bindings: Bindings::default(),
            bindings_file: None,
            bindings_source: None,
            binding_options: Vec::new(),
            mode: Mode::Control,
            previous_mode: None,
            last_run: None,
            input: VecDeque::new(),
            prefix: Vec::new(),
            count: None,
            menu: None,
            preview_due: None,
            stamp: None,
            outside: Default::default(),
            menu_clicked: None,
            list_stays: None,
            selecting: false,
            menus_pop_up: true,
            prefix_typed: false,
            one_step: false,
            from_macro: false,
            clicked: None,
            recorded_before: 0,
            menu_from: None,
            last_key: Key::Char('\0'),
            pasted: String::new(),
            read_next: None,
            focus: None,
            prompt: None,
            on_answer: false,
            answer_drag: None,
            recall: Recall::default(),
            search_recall: Recall::default(),
            last_folder: String::new(),
            folders: Folders::default(),
            hug: None,
            group_start: None,
            group_selection: None,
            arg: None,
            recording: None,
            keyboard_macros: Default::default(),
            macro_file: None,
            calc: Default::default(),
            command: None,
            log_shell: None,
            shell_in_log: false,
            shell_from: None,
            shell_commands: Vec::new(),
            drag: None,
            line_numbers: true,
            change_marks: true,
            insert_line: true,
            true_colour_chosen: None,
            true_colour_default: false,
            git_commits: Vec::new(),
            characters: crate::characters::built_in(),
            diffs_side_by_side: false,
            last_diff: None,
            row_cache: Default::default(),
            last_press: None,
            last_wheel: None,
            clicks: 0,
            clicked_mode_line: None,
            filled: None,
            drag_cell: None,
            drag_start: None,
            squeezes: 0,
            pressed_mode_line: None,
            peeked: None,
            entered: None,
            sizing_run: None,
            pressed_divider: None,
            pressed_marker: None,
            past_marker: false,
            drag_mods: crate::keys::Mods(0),
            save_is_line: false,
            listed: Vec::new(),
            recent: (None, None),
            cut_lines: 0,
            clipboard_stale: false,
            clipboard_readable: false,
            drag_repeat: None,
            drag_scrolled: None,
            pointer: None,
            languages: Vec::new(),
            mapping_warnings: Vec::new(),
            snippets: Vec::new(),
            keep_selection: false,
            cancel_mark: None,
            search: String::new(),
            finder: None,
            find: None,
            mouse_shift: None,
            find_scrolled: None,
            find_options: Default::default(),
            replacement: String::new(),
            search_forward: true,
            search_scope: None,
            scope_asked: None,
            indent_step: 2,
            now: 0,
            last_input: 0,
            checkpoint_interval: 30_000,
            message: String::new(),
            opened_several: false,
            requests: Vec::new(),
            pending: HashMap::new(),
            standard_input: None,
            next_request: 1,
            width,
            height,
            cross_lines: true,
            readonly_files: false,
            initial_edit_mode: None,
            window_lines: crate::windows::WINDOW_LINES,
            min_pane_columns: crate::panes::PANE_COLUMNS,
            exiting: false,
        };
        let (name, source) = crate::md_bindings::BUILT_IN[0];
        e.load_markdown_bindings(name, source);
        for (file, source) in crate::mappings::BUILT_IN {
            e.load_mapping(file, source);
        }
        e.fit_windows();
        e
    }

    /// Loads a bindings file in Markdown in place of all the bindings
    /// loaded so far; help is made from it (`md_bindings`).
    pub fn load_markdown_bindings(&mut self, name: &str, source: &str) {
        let options = &self.binding_options;
        let (bindings, file) =
            crate::md_bindings::load_with(name, source, &commands::known, options);
        self.bindings_source = Some((name.to_string(), source.to_string()));
        self.bindings = bindings;
        self.bindings_file = Some(file);
        // Every buffer starts again in the new file's maps.
        for (_, b) in self.buffers.iter_mut() {
            b.mode = None;
            b.previous_mode = None;
        }
        self.mode = Mode::Control;
        self.previous_mode = None;
        self.start_in_its_map();
    }

    /// Whether a bindings option (`%when NAME`) is on.
    /// Whether the front end is to show every colour (`toggle_true_colour`).
    pub fn true_colour(&self) -> bool {
        self.true_colour_chosen.unwrap_or(self.true_colour_default)
    }

    pub fn binding_option(&self, name: &str) -> bool {
        self.binding_options.iter().any(|o| o == name)
    }

    /// The bindings options that are on.
    pub fn binding_options(&self) -> &[String] {
        &self.binding_options
    }

    /// Turns a bindings option on or off. Whether it changed.
    pub fn set_binding_option(&mut self, name: &str, on: bool) -> bool {
        let mut options = self.binding_options.clone();
        options.retain(|o| o != name);
        if on {
            options.push(name.to_string());
        }
        self.set_binding_options(options)
    }

    /// Puts these bindings options on, and the others off, loading the
    /// bindings again if that changes them, each buffer keeping its mode.
    /// Whether it did.
    pub fn set_binding_options(&mut self, mut options: Vec<String>) -> bool {
        options.sort();
        options.dedup();
        if options == self.binding_options {
            return false;
        }
        self.binding_options = options;
        let Some((name, source)) = self.bindings_source.clone() else {
            return true;
        };
        let modes: Vec<_> = self
            .buffers
            .iter()
            .map(|(id, b)| (id, b.mode, b.previous_mode))
            .collect();
        let (mode, previous) = (self.mode, self.previous_mode);
        self.load_markdown_bindings(&name, &source);
        for (id, m, p) in modes {
            let b = &mut self.buffers[id];
            (b.mode, b.previous_mode) = (m, p);
        }
        (self.mode, self.previous_mode) = (mode, previous);
        true
    }

    /// Takes the current buffer's map, as if it had always been current:
    /// with no `<LeaveWindow>` or `<EnterWindow>`.
    pub(crate) fn start_in_its_map(&mut self) {
        self.focus = None;
        self.check_focus();
    }

    /// The map a buffer is in: the one it was left in, else the map buffers
    /// start in, or for a buffer Zilch made (help, previews, the buffer list)
    /// the first `nowrite` map, if the bindings have one.
    /// The map buffer `b` is in: the current one's, under any prompt, or
    /// the one another was left in.
    pub(crate) fn map_of(&self, b: BufferId) -> Mode {
        if b == self.buffer_id() {
            self.text_mode()
        } else {
            self.buffer_mode(b)
        }
    }

    /// Puts a new buffer in the first `nowrite` map, if the bindings have one.
    pub(crate) fn start_readonly(&mut self, b: BufferId) {
        if let Some(mode) = self.bindings.nowrite_start() {
            self.put_in_map(b, mode, None);
        }
    }

    /// Whether buffer `b` is in a map that can't change it (readonly).
    pub(crate) fn in_nowrite_map(&self, b: BufferId) -> bool {
        self.bindings.settings(self.map_of(b)).nowrite
    }

    /// Whether `b` is a file not read yet that will be readonly if it
    /// exists when it is: with `--readonly`, now or in the session it's from.
    pub(crate) fn readonly_if_exists(&self, b: BufferId) -> bool {
        let buffer = &self.buffers[b];
        let unread = matches!(
            buffer.load_state,
            LoadState::Unread { .. } | LoadState::Reading
        );
        unread
            && match &buffer.restore {
                Some(r) => r.readonly_if_exists,
                None => self.readonly_files,
            }
    }

    /// The map buffer `b` was in before its current one.
    pub(crate) fn previous_map_of(&self, b: BufferId) -> Option<Mode> {
        if b == self.buffer_id() {
            self.previous_mode
        } else {
            self.buffers[b].previous_mode
        }
    }

    /// Puts buffer `b` in `mode`, leaving it going back to `from`, else to
    /// the map it was in (a session's readonly file).
    pub(crate) fn put_in_map(&mut self, b: BufferId, mode: Mode, from: Option<Mode>) {
        let was = self.map_of(b);
        if was.is_fixed() {
            return;
        }
        let previous = from.or((was != mode).then_some(was));
        // Kept with the buffer too, for when it's first shown.
        let buffer = &mut self.buffers[b];
        buffer.previous_mode = previous;
        buffer.mode = Some(mode);
        // Shown at once if it's the current window's: directly if it has
        // the focus, else by taking the focus as the next key would.
        if b == self.buffer_id() {
            if self.focus == Some((self.current, b)) {
                self.mode = mode;
                self.previous_mode = previous;
            } else {
                self.check_focus();
            }
        }
    }

    pub(crate) fn buffer_mode(&self, b: BufferId) -> Mode {
        let buffer = &self.buffers[b];
        let start = match &buffer.preview {
            // The buffer list and help.
            Some(p) if p.source_buffer().is_none() => self.bindings.views_start(),
            _ if buffer.read_only => self.bindings.nowrite_start(),
            _ => None,
        };
        buffer.mode.or(start).unwrap_or(self.edit_start())
    }

    /// The map buffers start in (`--initial-edit-mode`, else the bindings'
    /// first), which leaving a map with `exit=previous` goes to from one a
    /// buffer began in.
    pub(crate) fn edit_start(&self) -> Mode {
        self.initial_edit_mode
            .filter(|&m| self.bindings.has_mode(m))
            .unwrap_or(self.bindings.start)
    }

    /// New: each buffer has its own mode. After the current window, or the
    /// buffer in it, has changed: `<LeaveWindow>` in the mode and window
    /// left (if it's still there, showing the same buffer), which is kept
    /// for that buffer; then the new buffer's mode, and `<EnterWindow>`.
    /// Not while a prompt, query replace or the calculator is in charge:
    /// after them.
    pub(crate) fn check_focus(&mut self) {
        self.sync_panes();
        self.open_current_window();
        self.note_open_sizes();
        self.catch_up_preview();
        let temporary = |m: Mode| matches!(m, Mode::Prompt | Mode::Calc);
        if self.prompt.is_some() || temporary(self.mode) {
            return;
        }
        let now = (self.current, self.windows[self.current].buffer);
        if self.special.is_none() && self.recent.0 != Some(now.1) {
            self.recent = (Some(now.1), self.recent.0);
        }
        let Some((ow, ob)) = self.focus else {
            self.focus = Some(now);
            self.mode = self.buffer_mode(now.1);
            self.previous_mode = self.buffers[now.1].previous_mode;
            self.log_restored();
            return;
        };
        if (ow, ob) == now {
            return;
        }
        let back = self.windows.get(ow).is_some_and(|w| w.buffer == ob);
        if back {
            self.current = ow;
        }
        self.fire(Named::LeaveWindow);
        if back && self.current == ow {
            self.current = now.0;
        }
        if !temporary(self.mode)
            && let Some(b) = self.buffers.get_mut(ob)
        {
            b.mode = Some(self.mode);
            b.previous_mode = self.previous_mode;
        }
        let nb = self.windows[self.current].buffer;
        if nb != ob {
            self.check_files_soon();
        }
        self.mode = self.buffer_mode(nb);
        self.previous_mode = self.buffers[nb].previous_mode;
        self.fire(Named::EnterWindow);
        self.focus = Some((self.current, self.windows[self.current].buffer));
        self.mark_entered_selection();
        self.log_restored();
    }

    /// `enter_readonly_mode`: map 5, if the bindings have it.
    pub(crate) fn enter_readonly(&mut self) -> CommandResult {
        if !self.bindings.has_mode(Mode::ReadOnly) {
            return Err(CommandError::msg("These bindings have no readonly mode."));
        }
        self.set_mode(Mode::ReadOnly);
        Ok(())
    }

    /// `exit_readonly_mode`: a file goes where the map's `exit=` says. Help,
    /// the buffer list and previews stay, saying what closes them.
    pub(crate) fn exit_readonly(&mut self) -> CommandResult {
        // Not a preview, help or the buffer list.
        let b = self.buffer_id();
        if let Some(p) = &self.buffers[b].preview {
            let what = match () {
                _ if p.is_diff() => "A diff",
                _ if p.source_buffer().is_some() => "A preview",
                _ if self.buffers[b].name == crate::windows::BUFFER_LIST => "The buffer list",
                _ => "Help",
            };
            let ways = self.view_message(b, false);
            return Err(CommandError::msg(match ways {
                Some(ways) => format!("{what} can't be made writable; {ways}"),
                None => format!("{what} can't be made writable."),
            }));
        }
        self.exit_map(Mode::ReadOnly)
    }

    /// Closes help, the buffer list or the preview the cursor is in. Whether
    /// it was in one.
    pub(crate) fn close_shown(&mut self) -> Result<bool, CommandError> {
        if self.in_preview() {
            crate::preview::close_preview(self, self.current)?;
            return Ok(true);
        }
        Ok(self.in_special() && self.leave_special())
    }

    /// `close_view`: as `q` in `less`, but only for what Zilch shows; a file
    /// stays in readonly mode.
    pub(crate) fn close_view(&mut self) -> CommandResult {
        if self.close_shown()? {
            Ok(())
        } else {
            Err(self.not_a_view())
        }
    }

    /// `leave_view`: as `close_view`, but from a preview to the same place
    /// in its file, and from the buffer list to the buffer on its line.
    pub(crate) fn leave_view(&mut self) -> CommandResult {
        if self.in_buffer_list() {
            self.open_listed(self.dot())
        } else if self.in_preview() {
            self.preview_to_source()
        } else if self.in_special() {
            self.leave_special();
            Ok(())
        } else {
            Err(self.not_a_view())
        }
    }

    /// For the keys that exit elsewhere: `leave_view`, but in a file beside
    /// the buffer list or help, back to the windows behind, as the
    /// original's Return (`KEY1.BND:54-58`).
    fn go_back(&mut self) -> CommandResult {
        if self.in_preview() || self.in_special() || !self.leave_special() {
            self.leave_view()
        } else {
            Ok(())
        }
    }

    /// `close_view_or_exit`: `close_view`, or in a file, `exit`, as `q` in
    /// `less` (the user's, 2026-12-24; until then `q` in a readonly file
    /// said how to leave readonly mode).
    /// A file with its preview showing closes that first, as `close_view`.
    pub(crate) fn close_view_or_exit(&mut self) -> CommandResult {
        if self.close_shown()? {
            Ok(())
        } else {
            self.exit_command()
        }
    }

    /// `say_readonly`: for the keys that would change the text, in a map
    /// that can't.
    pub(crate) fn say_readonly(&mut self) -> CommandResult {
        Err(self.readonly_message())
    }

    /// New: typing in control mode says which keys go to insert mode.
    pub(crate) fn say_control_mode(&mut self) -> CommandResult {
        Err(CommandError::msg(
            match self
                .key_text(self.mode, "end_selection_or_enter_insert_mode")
                .or_else(|| self.key_text(self.mode, "enter_insert_mode"))
            {
                Some(key) => format!("Control mode: {key} to type."),
                None => "Control mode.".to_string(),
            },
        ))
    }

    fn not_a_view(&self) -> CommandError {
        if self.in_nowrite_map(self.buffer_id()) {
            self.readonly_message()
        } else {
            CommandError::msg("Nothing to close.")
        }
    }

    /// What to do instead of typing: in a file, the key that takes it out
    /// of readonly mode; in a preview, help or the buffer list, theirs.
    fn readonly_message(&self) -> CommandError {
        let b = self.buffer_id();
        let name = &self.buffers[b].name;
        if let Some(p) = &self.buffers[b].preview {
            let ways = self.view_message(b, false);
            return CommandError::msg(match ways {
                Some(ways) if p.source_buffer().is_some() => ways,
                // Not just what the list or help said on opening, as it may
                // still be there.
                Some(ways) => format!("Can't be changed; {ways}"),
                None => format!("{name} can't be changed."),
            });
        }
        CommandError::msg(match self.key_text(self.mode, "exit_readonly_mode") {
            Some(key) => format!("{name} is in readonly mode; {key} leaves it."),
            None => format!("{name} is in readonly mode."),
        })
    }

    /// Whether the start map has menus that pop up (`menu`), for `--help`.
    pub fn has_menus(&self) -> bool {
        self.bindings.settings(self.bindings.start).menu
    }

    /// The keys for the next and previous pages in the current buffer's
    /// map, as help writes them: "+ and -". Every pair, as a terminal may
    /// send nothing for one: "Alt++ and Alt+- (or Alt+Page Up and Alt+Page
    /// Down)".
    pub fn page_keys(&self) -> Option<String> {
        let mode = self.map_of(self.windows[self.current].buffer);
        let typed = |command| -> Vec<String> {
            let all = self.bindings.all_keys_for(mode, command);
            // Keys of their own, not a menu's (`Ctrl+Alt+E m +`) nor a click's.
            let keys = all.filter(|k| k.len() == 1 && !k[0].is_mouse());
            keys.map(crate::help::sequence).collect()
        };
        let (next, previous) = (typed("next_page"), typed("previous_page"));
        let mut pairs = next
            .iter()
            .zip(&previous)
            .map(|(n, p)| format!("{n} and {p}"));
        let Some(first) = pairs.next() else {
            // Only clicks in a menu a key opens: said as that key.
            let next = self.key_text(mode, "next_page")?;
            let previous = self.key_text(mode, "previous_page")?;
            return Some(format!("{next} and {previous}"));
        };
        let others: Vec<String> = pairs.collect();
        Some(match others.is_empty() {
            true => first,
            false => format!("{first} (or {})", others.join(", or ")),
        })
    }

    /// The keys for help in the current window, for `--help`: "F1 or Alt+?".
    /// All of them, as a terminal may keep one for itself.
    pub fn help_keys(&self) -> Option<String> {
        let mode = self.map_of(self.windows[self.current].buffer);
        let all = self.bindings.all_keys_for(mode, "help");
        // Keys, not the ≡ menu's click.
        let typed = all.filter(|k| !k.first().is_some_and(Key::is_mouse));
        let mut keys: Vec<String> = typed.map(crate::help::sequence).collect();
        keys.dedup();
        (!keys.is_empty()).then(|| keys.join(" or "))
    }

    /// The first key bound to a command in `mode`, as help writes it.
    pub(crate) fn key_text(&self, mode: Mode, command: &str) -> Option<String> {
        let keys = self.bindings.keys_for(mode, command)?;
        // Only clicks: one in a menu a key opens (`%click`) is said as that
        // key, Alt+Z b r, rather than the click.
        if keys.first().is_some_and(Key::is_mouse) {
            let typed = self.bindings.all_keys_for(mode, command).find_map(|keys| {
                let key = self.bindings.keys_for_click(*keys.first()?)?;
                Some([&key, &keys[1..]].concat())
            });
            if let Some(typed) = typed {
                return Some(crate::help::sequence(&typed));
            }
        }
        Some(crate::help::sequence(keys))
    }

    /// The keys that matter in `b`, if it's a preview, help or the buffer
    /// list: "Return goes to this place in the file; q closes the preview."
    /// With `search`, the key for that too, in help or the list.
    pub(crate) fn view_message(&self, b: BufferId, search: bool) -> Option<String> {
        let mode = self.map_of(b);
        let key = |command| self.key_text(mode, command);
        let buffer = &self.buffers[b];
        let of_buffer = buffer.preview.as_ref()?.source_buffer().is_some();
        let what = match buffer.preview.as_ref().is_some_and(|p| p.is_diff()) {
            true => "diff",
            false => "preview",
        };
        let list = buffer.name == crate::windows::BUFFER_LIST;
        let leaves = self.leaving_key(mode);
        let opens = leaves.clone().filter(|_| list);
        let closes = self.closing_keys(b);
        let parts = if of_buffer {
            [
                leaves.map(|k| format!("{k} goes to this place in the file")),
                closes.map(|k| format!("{k} closes the {what}")),
                None,
            ]
        } else {
            let what = if list { "the list" } else { "help" };
            [
                opens.map(|k| format!("{k} goes to that buffer")),
                closes.map(|k| format!("{k} closes {what}")),
                key("find")
                    .filter(|_| search)
                    .map(|k| format!("{k} searches it")),
            ]
        };
        let parts: Vec<String> = parts.into_iter().flatten().collect();
        (!parts.is_empty()).then(|| format!("{}.", parts.join("; ")))
    }

    /// Return: from a preview to the file, from the buffer list to a buffer,
    /// and closing help. `exit` does it where nothing else does.
    fn leaving_key(&self, mode: Mode) -> Option<String> {
        let key = |command| self.key_text(mode, command);
        key("leave_view").or_else(|| key("exit").filter(|_| !self.can_leave_views(mode)))
    }

    /// Each way to close `b`, a preview, help or the buffer list, by the
    /// first key for it: "q, Esc or Return".
    fn closing_keys(&self, b: BufferId) -> Option<String> {
        let mode = self.map_of(b);
        let key = |command| self.key_text(mode, command);
        let buffer = &self.buffers[b];
        let of_buffer = buffer.preview.as_ref()?.source_buffer().is_some();
        let list = buffer.name == crate::windows::BUFFER_LIST;
        let leaves = self.leaving_key(mode).filter(|_| !of_buffer && !list);
        let closes = key("close_view").or_else(|| key("close_view_or_exit"));
        let mut ways: Vec<String> = [closes, key("end_selection_or_close"), leaves]
            .into_iter()
            .flatten()
            .collect();
        let last = ways.pop()?;
        Some(match ways.is_empty() {
            true => last,
            false => format!("{} or {last}", ways.join(", ")),
        })
    }

    /// Leaves `from`, if in it, for where its `exit=` says: a map, or the
    /// one the buffer came from; for a buffer that began in it, the one
    /// buffers start in, unless that's this one. A buffer Zilch made (help,
    /// a preview) stays in a map that can't change it.
    pub(crate) fn exit_map(&mut self, from: Mode) -> CommandResult {
        if self.mode != from {
            return Ok(());
        }
        let to = match self.bindings.settings(from).exit {
            Exit::To(m) => Some(m),
            Exit::Previous => self.previous_mode.or_else(|| {
                let start = self.edit_start();
                (start != from).then_some(start)
            }),
        };
        let b = self.buffer_id();
        // Help and previews can't leave a map that can't change them for
        // one that could.
        let kept = self.buffers[b].read_only && self.bindings.settings(from).nowrite;
        match to {
            Some(m) if !kept || self.bindings.settings(m).nowrite => {
                self.set_mode(m);
                Ok(())
            }
            _ if kept => {
                let name = self.buffers[b].name.clone();
                Err(CommandError::msg(format!("{name} can't be changed.")))
            }
            _ => Err(CommandError::msg("Nowhere to go back to.")),
        }
    }

    /// Runs what an event key (`<LeaveWindow>`) is bound to in the current
    /// mode; unbound, nothing.
    fn fire(&mut self, named: Named) {
        self.fire_key(Key::Named(named));
    }

    /// Runs what an event key is bound to in the current mode, if anything.
    pub(crate) fn fire_key(&mut self, key: Key) {
        let action = match self.bindings.lookup(self.mode, &[key]) {
            Lookup::Found(action) => action.clone(),
            Lookup::Prefix => return self.begin_with_click(key),
            Lookup::Unbound => return,
        };
        self.last_key = key;
        // New: the keys a click types are for the window clicked on.
        if matches!(action, Action::Macro(_))
            && let Key::Named(Named::Mouse(_, g)) | Key::Mod(_, Base::Named(Named::Mouse(_, g))) =
                key
            && g.is_press()
            && let Some(p) = self.pointer
        {
            self.clicked = Some((p.row, p.col));
            if p.window.is_some() && self.switch_to_window_at_pointer().is_ok() {
                self.check_focus();
            }
        }
        let result = self.run_action(&action, None);
        self.after_action(&action);
        if let Err(e) = result {
            self.fail(e);
        }
    }

    /// New: a key that's a click on a button of the current pane (`%click`),
    /// one that opens a menu: the menu, at once, by the button. Again, with
    /// the menu up, what a second click does, or else the menu closes. Whether
    /// it was that.
    /// Whether `key`, at a question, is bound to nothing there but begins a
    /// menu (`%menu`) in the map the question came from.
    fn opens_menu_from_prompt(&self, key: Key) -> bool {
        let Some(p) = self.prompt.as_ref().filter(|p| !p.from_user) else {
            return false;
        };
        let mode = p.return_mode;
        if self.mode != Mode::Prompt
            || self.bindings.lookup(Mode::Prompt, &[key]) != Lookup::Unbound
            || !self.bindings.settings(mode).menu
        {
            return false;
        }
        let keys = [self.bindings.click_for(key).unwrap_or(key)];
        self.bindings.lookup(mode, &keys) == Lookup::Prefix
            && self.bindings.menu_name(&keys).is_some()
    }

    fn key_click(&mut self, click: Key, origin: Origin) -> bool {
        if self.prefix == [click] {
            match self.bindings.lookup(self.mode, &[click, click]) {
                Lookup::Found(_) => self.dispatch(click, origin),
                _ => self.cancel_prefix(),
            }
            return true;
        }
        if self.bindings.lookup(self.mode, &[click]) != Lookup::Prefix {
            return false;
        }
        // Its menu opens by the button, as for any key that begins longer
        // sequences; from another menu, even with `--no-popup-menu`.
        let switching = self.menu_of_keys_up();
        self.cancel_prefix();
        let typed = origin == Origin::Typed;
        self.prefix_typed = typed;
        self.prefix = vec![click];
        // A key's menu opens by the cursor, not the button, as a click's
        // does (the user's, 2027-01-01: until then typed, it was by the
        // button); `clicked` is only for what a click began.
        self.prefix_changed(typed);
        if typed && switching && self.menu.is_none() {
            self.open_menu(self.clicked);
        }
        true
    }

    /// Where a button of the current pane is on the screen, if it's shown.
    pub(crate) fn button_place(&self, area: Area) -> Option<(usize, usize)> {
        let (top, height) = self.rows_of(self.current);
        let own = matches!(
            area,
            Area::Readonly | Area::Modified | Area::Name | Area::SplitPane | Area::Close
        );
        let layout = self.mode_line_layout(self.row_of(self.current), self.width as usize);
        let place = |wanted: &dyn Fn(Option<Area>, WindowId) -> bool| {
            let mut col = 0;
            for (text, a, pane) in &layout {
                if wanted(*a, *pane) {
                    return Some((top + height, col + 1));
                }
                col += text.width();
            }
            None
        };
        // The window's menu, typed, from beside another pane: under that
        // pane, by its own `│`, not under the window's `—` at the far end.
        // (The gap before a button is the pane's it's drawn over.)
        let over = layout
            .windows(2)
            .find(|w| w[1].1 == Some(Area::Split))
            .map(|w| w[0].2);
        if area == Area::Split
            && over.is_some_and(|p| p != self.current)
            && let Some(at) = place(&|a, pane| a == Some(Area::SplitPane) && pane == self.current)
        {
            return Some(at);
        }
        place(&|a, pane| a == Some(area) && (!own || pane == self.current))
    }

    /// A click that begins longer sequences (the `—` on a mode line): its
    /// menu, at once, for the window clicked on.
    fn begin_with_click(&mut self, key: Key) {
        let Some(p) = self.pointer else {
            return;
        };
        if self.switch_to_window_at_pointer().is_ok() {
            self.check_focus();
        }
        // In the map of what's current now.
        if self.bindings.lookup(self.mode, &[key]) == Lookup::Prefix {
            self.clicked = Some((p.row, p.col));
            self.prefix = vec![key];
            self.macro_left_prefix();
        }
    }

    /// Problems found in bindings files.
    pub fn binding_warnings(&self) -> &[String] {
        &self.bindings.warnings
    }

    /// Opens files, sharing the screen as the command line's `a,b,c` does.
    pub fn open_files(&mut self, paths: &[String]) {
        self.open_layout(&[paths.to_vec()], false);
    }

    /// Opens files from their checkpoints where they have them
    /// (`--recover`).
    pub fn recover_files(&mut self, paths: &[String]) {
        self.open_layout(&[paths.to_vec()], true);
    }

    /// Opens the command line's files: each group is a word of the command
    /// line. The first group's files share the screen; the rest get buffers
    /// (pages, in M4).
    pub fn open_file_groups(&mut self, groups: &[Vec<String>], recover: bool) {
        self.open_layout(groups, recover);
    }

    // ---- Events ------------------------------------------------------------

    pub fn handle_key(&mut self, key: Key) {
        // While something runs, the `running` map's keys act at once, ahead
        // of the keys waiting (the interrupt key, `^C`).
        if (self.is_busy() || self.command_running() || self.interrupts_shell())
            && let Lookup::Found(action) = self.bindings.lookup(Mode::Running, &[key])
        {
            let action = action.clone();
            if let Err(e) = self.run_action(&action, None) {
                self.fail(e);
            }
            return;
        }
        self.last_input = self.now;
        // The cursor scrolled out of sight in the find box's window: back
        // to it, and nothing more (the user's, 2026-12-27).
        if self.back_from_find_scroll() {
            self.place_windows();
            return;
        }
        if self.menu.is_some() && self.menu_key(key) {
            self.track_prompt();
            return;
        }
        self.input.push_back(Input::Key(key, Origin::Typed));
        self.process_input();
    }

    /// Whether repeats, macros or type-ahead are still waiting to run. The
    /// front end calls [`Editor::resume`] while this is true, checking for
    /// the interrupt key between calls.
    pub fn is_busy(&self) -> bool {
        self.pending.is_empty() && !self.exiting && self.next_input_index().is_some()
    }

    /// Runs the next slice of waiting work.
    pub fn resume(&mut self) {
        self.process_input();
    }

    /// `interrupt`, the original's `^C` (`IOBUFFER.RAT` `ti_ctrl_ast`):
    /// stops repeats, macros and type-ahead, or else a shell command.
    pub(crate) fn interrupt(&mut self) -> CommandResult {
        if self.is_busy() {
            return Err(CommandError::msg("Interrupted."));
        }
        if self.interrupts_shell() {
            self.interrupt_shell();
        } else {
            self.stop_command();
        }
        Ok(())
    }

    /// The terminal's window gained or lost focus: `<FocusGained>` or
    /// `<FocusLost>`, in the current mode.
    pub fn handle_focus(&mut self, gained: bool) {
        self.focus_changed(gained);
        self.fire(if gained {
            Named::FocusGained
        } else {
            Named::FocusLost
        });
    }

    /// Bracketed paste: the `<Paste>` key, whose command takes the text.
    pub fn handle_paste(&mut self, text: &str) {
        if self.back_from_find_scroll() {
            self.place_windows();
            return;
        }
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        self.last_input = self.now;
        self.input.push_back(Input::Paste(text));
        self.process_input();
    }

    pub fn handle_resize(&mut self, width: u16, height: u16) {
        self.width = width;
        self.height = height;
        self.fit_windows();
        self.update_shown();
        self.place_menu();
        self.fire(Named::Resize);
    }

    pub fn handle_response(&mut self, response: Response) {
        let (id, outcome) = match response {
            Response::FileRead { id, result, stamp } => {
                self.stamp = stamp;
                (id, Outcome::Read(result))
            }
            Response::FileWritten { id, result, stamp } => {
                self.stamp = stamp;
                (id, Outcome::Written(result))
            }
            Response::FilesChecked { id, stamps } => {
                self.files_checked(id, stamps);
                self.update_shown();
                return;
            }
            Response::FolderListed { id, result } => (id, Outcome::Listed(result)),
            Response::GitCommit { id, result } => (id, Outcome::Commit(result)),
            Response::GitBack { id, result } => (id, Outcome::Back(result)),
            Response::GitLog { id, result } => (id, Outcome::Log(result)),
            Response::ClipboardRead { id, text } => (id, Outcome::Clipboard(text)),
            Response::CommandOutput { id, text } => {
                self.command_output(id, &text);
                self.update_shown();
                return;
            }
            Response::ShellOutput { id, text, hidden } => {
                self.shell_output(id, &text, hidden);
                self.update_shown();
                return;
            }
            Response::CommandFinished { id, result } => {
                self.command_finished(id, result);
                self.update_shown();
                return;
            }
            Response::InputRead { bytes } => {
                self.input_read(&bytes);
                self.update_shown();
                return;
            }
            Response::InputEnded { result } => {
                self.input_ended(result);
                return;
            }
        };
        if let Some(pending) = self.pending.remove(&id) {
            self.resume_pending(pending, outcome);
        }
        self.stamp = None;
        self.process_input();
    }

    /// A timer requested through [`Editor::next_wakeup`] has come due.
    /// Also call it with the time before other events, so the editor knows
    /// when input arrived.
    pub fn handle_tick(&mut self, now_ms: u64) {
        self.now = now_ms;
        self.checkpoint_due();
        self.repeat_drag();
        // A preview first: its parse gives the kinds too.
        self.preview_due();
        self.highlight_due();
        self.check_files_due();
        self.changes_due();
    }

    /// When typing has paused: kinds moved along by edits are worked out
    /// again, after the preview's pause (`preview::pause_for`).
    fn highlight_wakeup(&self) -> Option<u64> {
        self.buffers
            .values()
            .filter(|b| b.highlighter.as_ref().is_some_and(|h| h.borrow().stale()))
            .map(|b| self.last_input + crate::preview::pause_for(b.text.len()))
            .min()
    }

    pub(crate) fn highlight_due(&mut self) {
        let (now, last) = (self.now, self.last_input);
        for b in self.buffers.values_mut() {
            let pause = crate::preview::pause_for(b.text.len());
            if let Some(h) = &mut b.highlighter
                && last + pause <= now
            {
                h.get_mut().refresh(&b.text);
            }
        }
    }

    /// When to call [`Editor::handle_tick`] next, in milliseconds on the
    /// front end's clock.
    pub fn next_wakeup(&self) -> Option<u64> {
        let wakeups = [
            self.checkpoint_wakeup(),
            self.drag_repeat,
            self.preview_wakeup(),
            self.highlight_wakeup(),
            self.check_files_wakeup(),
            self.changes_wakeup(),
        ];
        wakeups.into_iter().flatten().min()
    }

    pub fn take_requests(&mut self) -> Vec<Request> {
        std::mem::take(&mut self.requests)
    }

    pub fn is_exiting(&self) -> bool {
        self.exiting
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    /// Whether deleting and word movement cross line boundaries. On by
    /// default; the original's default was off (`/CRoss_lines`).
    pub fn set_cross_lines(&mut self, on: bool) {
        self.cross_lines = on;
    }

    /// New: whether a file that exists starts in readonly mode (the first
    /// `nowrite` map) when it's read, as `--readonly` asks. A new file
    /// doesn't, nor does a file a session brings back, which keeps the mode
    /// it was left in.
    pub fn set_readonly_files(&mut self, on: bool) {
        self.readonly_files = on;
    }

    /// New: the map buffers start in, by the name `%mode` knows it by, and
    /// that leaving readonly mode goes to for a buffer that began there
    /// (`--initial-edit-mode`). It must be one of the bindings' maps a
    /// buffer can be in; `readonly` leaves no way out of it.
    pub fn set_initial_edit_mode(&mut self, name: &str) -> Result<(), String> {
        let modes = self.bindings.buffer_modes();
        match self.bindings.mode_named(name) {
            Some(m) if !m.is_fixed() && self.bindings.has_mode(m) => {
                self.initial_edit_mode = Some(m);
                Ok(())
            }
            _ => Err(format!(
                "the bindings have no mode {name}: they have {}",
                modes.join(", ")
            )),
        }
    }

    /// New: the fewest columns each half of a split pane gets, and the other
    /// panes are left, else `panes::PANE_COLUMNS`. Zilch keeps that; the tests' screens are
    /// narrower.
    pub fn set_min_pane_columns(&mut self, columns: usize) {
        self.min_pane_columns = columns.max(1);
    }

    /// New: the fewest lines each window gets when several files or buffers
    /// are opened at once; those there isn't room for go on new pages.
    pub fn set_window_lines(&mut self, lines: usize) {
        self.window_lines = lines.max(1);
    }

    /// The folder Zilch started in, absolute, which relative paths are
    /// from.
    pub fn set_current_folder(&mut self, folder: &str) {
        self.folders.here = folder.to_string();
    }

    /// The home folder, absolute: what `~` is.
    pub fn set_home_folder(&mut self, folder: &str) {
        self.folders.home = folder.to_string();
    }

    pub(crate) fn cross_lines(&self) -> bool {
        self.cross_lines
    }

    pub fn set_message(&mut self, message: &str) {
        self.message = message.to_string();
    }

    // ---- Dispatch ----------------------------------------------------------

    pub(crate) fn process_input(&mut self) {
        let mut steps = 0;
        while self.pending.is_empty() && !self.exiting && steps < SLICE {
            let Some(i) = self.next_input_index() else {
                break;
            };
            // A change made outside keys (a file opened, a file read)
            // settles before the next key.
            self.check_focus();
            let Some(input) = self.input.remove(i) else {
                break;
            };
            steps += 1;
            if matches!(input, Input::Key(_, Origin::Typed) | Input::Paste(_)) {
                self.clicked = None;
                if self.prefix.is_empty()
                    && let Some(rec) = &self.recording
                {
                    self.recorded_before = rec.len();
                }
            }
            if let Some(rec) = &mut self.recording
                && !self
                    .prompt
                    .as_ref()
                    .is_some_and(|p| p.from_user || p.hides())
                && matches!(input, Input::Key(_, Origin::Typed) | Input::Paste(_))
            {
                rec.push(input.clone());
            }
            let typed = matches!(input, Input::Key(_, Origin::Typed) | Input::Paste(_));
            if !matches!(input, Input::Repeat { .. }) {
                self.from_macro = matches!(input, Input::Key(_, Origin::Macro));
            }
            match input {
                Input::Key(k, origin) => self.dispatch(k, origin),
                Input::Paste(text) => {
                    self.pasted = text;
                    self.dispatch(Key::Named(Named::Paste), Origin::Typed);
                }
                Input::Repeat {
                    cmd,
                    remaining,
                    select,
                    one_step,
                } => {
                    self.selecting = select;
                    self.one_step = one_step;
                    let r = (cmd.run)(self);
                    self.one_step = false;
                    self.selecting = false;
                    if select {
                        self.extend_selection();
                    }
                    match r {
                        Ok(()) if remaining > 1 => self.input.push_front(Input::Repeat {
                            cmd,
                            remaining: remaining - 1,
                            select,
                            one_step,
                        }),
                        Ok(()) => {}
                        Err(e) => self.fail(e),
                    }
                }
                Input::Macro { body, remaining } => {
                    if remaining > 1 {
                        self.input.push_front(Input::Macro {
                            body: body.clone(),
                            remaining: remaining - 1,
                        });
                    }
                    for item in body.iter().rev() {
                        let item = match item {
                            Input::Key(k, _) => Input::Key(*k, Origin::Macro),
                            other => other.clone(),
                        };
                        self.input.push_front(item);
                    }
                }
            }
            self.check_focus();
            self.start_with_selected(typed);
            self.follow_prompt(typed);
            self.track_prompt();
        }
        if self.input.is_empty() && !self.prefix.is_empty() && !self.prefix_typed {
            self.macro_left_prefix();
        }
        self.offer_choices();
        self.update_shown();
        self.arm_checkpoints();
    }

    /// Which input to take next. While a prompt is reading from the user in
    /// the middle of a macro (`^@`), only typed input counts.
    pub(crate) fn next_input_index(&self) -> Option<usize> {
        if self.prompt.as_ref().is_some_and(|p| p.from_user) {
            self.input
                .iter()
                .position(|i| matches!(i, Input::Key(_, Origin::Typed) | Input::Paste(_)))
        } else if self.input.is_empty() {
            None
        } else {
            Some(0)
        }
    }

    fn dispatch(&mut self, key: Key, origin: Origin) {
        if let Some(r) = self.read_next.take() {
            self.read_next_key(r, key, origin);
            self.check_snippets();
            return;
        }
        // The menu of characters has every key, a macro's too.
        if self.characters_up() && self.character_key(key) {
            return;
        }
        // New (the user's, 2026-12-26): a key that opens a menu in the
        // text, with nothing at the question, cancels the question as Esc
        // does (closing the find box), and opens its menu.
        if self.prefix.is_empty() && self.opens_menu_from_prompt(key) {
            let _ = self.finish_prompt(false);
            // Its list of answers (files) goes with it, for the menu.
            self.offer_choices();
        }
        if let Some(click) = self.bindings.click_for(key)
            && self.key_click(click, origin)
        {
            return;
        }
        if self.prefix.is_empty() {
            self.prefix_typed = origin == Origin::Typed;
        }
        self.prefix.push(key);
        let action = match self.bindings.lookup(self.mode, &self.prefix) {
            Lookup::Prefix => {
                self.prefix_changed(self.prefix_typed);
                return;
            }
            Lookup::Found(a) => Some(a.clone()),
            Lookup::Unbound => match self.prefix.last() {
                // A character beyond ASCII with no binding of its own uses the
                // binding for <NonASCII>, such as self-insert.
                Some(&Key::Char(c)) if !c.is_ascii() && !c.is_control() => {
                    let mut keys = self.prefix.clone();
                    keys.pop();
                    keys.push(Key::Named(Named::NonAscii));
                    match self.bindings.lookup(self.mode, &keys) {
                        Lookup::Found(a) => Some(a.clone()),
                        _ => None,
                    }
                }
                _ => None,
            },
        };
        // In the find box, the keys that find in the text step through it.
        let action = self.find_keys(&self.prefix).or(action);
        self.menu_from = action.as_ref().and_then(|a| self.menu_entry_opens(a));
        let keys = std::mem::take(&mut self.prefix);
        self.prefix_changed(false);
        let Some(action) = action else {
            if matches!(self.mode, Mode::Prompt | Mode::Calc) {
                // The message line holds the question, or the calculator's X.
                self.fail(CommandError::bell());
            } else {
                // New: the original only rang the bell (`KEY1.BND:19-21`),
                // which many terminals don't sound.
                // A button's click as its key (`Alt+Z e z`).
                let typed = keys.first().and_then(|&k| self.bindings.keys_for_click(k));
                let keys = match typed {
                    Some(typed) => crate::help::sequence(&[&typed, &keys[1..]].concat()),
                    None => crate::help::sequence(&keys),
                };
                self.fail(CommandError::msg(format!(
                    "{keys} isn't bound to anything."
                )));
            }
            return;
        };
        if let Action::Command(name) = &action
            && name == "repeat_count"
            && let Some(Key::Char(c) | Key::Mod(_, Base::Char(c))) = keys.last()
            && let Some(d) = c.to_digit(10)
        {
            let n = self
                .count
                .unwrap_or(0)
                .saturating_mul(10)
                .saturating_add(d as usize);
            self.count = Some(n);
            self.message = format!("Repeat count: {n}");
            return;
        }
        // Each command typed is one undo step, except that a run of typing
        // is one, a word at a time (as VS Code, with Zilch's words: a
        // character that doesn't go on with the word just typed begins the
        // next), and from a Return; and so is a run of Backspace, or of
        // Delete (plan section 3.5; the user's, 2026-12-26). Prompts and the
        // calculator make theirs as they go.
        let run = run_of(&action);
        let continues = run.is_some()
            && run == self.last_run
            && !is_return(&action)
            && !(run == Some(Run::Typing) && self.ends_word(key));
        let makes_steps = !self.mode.is_fixed();
        let seal = makes_steps && !continues;
        if self.prefix_typed && seal {
            self.seal_groups();
        }
        self.last_key = key;
        let count = self.count.take();
        self.message.clear();
        self.opened_several = false;
        self.one_step = !self.prefix_typed || count.is_some_and(|n| n > 1);
        self.keep_selection = false;
        let result = self.run_action(&action, count);
        self.one_step = false;
        self.after_action(&action);
        if let Err(e) = result {
            self.fail(e);
        }
    }

    /// Whether typing `key` at the cursor ends the word just before it,
    /// for undo: it's no part of that word.
    fn ends_word(&self, key: Key) -> bool {
        let Key::Char(c) = key else {
            return false;
        };
        let t = self.text();
        let class = crate::word::class_ending_at(|i| t.char_at(i), self.dot());
        class != 0 && !crate::word::continues(c, class)
    }

    /// After a key's or an event's command: the column `i` and `u` hug,
    /// and the selection, end unless it keeps them.
    fn after_action(&mut self, action: &Action) {
        self.last_run = run_of(action);
        // Only a cut straight after another adds to it.
        if !matches!(action, Action::Command(name) if name == "cut") {
            self.cut_lines = 0;
        }
        // Where redo puts the cursor: where it is after the last command
        // that edited, not where it has moved to by the time the step ends.
        let current = self.buffer_id();
        let dot = self.dot();
        for (id, b) in self.buffers.iter_mut() {
            b.undo.command_done((id == current).then_some(dot));
        }
        let Action::Command(name) = action else {
            return;
        };
        // One that worked on the answer leaves the text's as it was.
        if self.mode == Mode::Prompt && crate::prompt::edits_answer(name) {
            return;
        }
        let select = commands::selecting(name);
        let base = select.map_or(name.as_str(), |c| c.name);
        if !KEEPS_HUG_COLUMN.contains(&base) {
            self.hug = None;
        }
        self.check_scope();
        // Gone into another window: its selection marked first, as any
        // way of going in does (`mark_entered_selection`).
        if self.focus.is_some_and(|(w, _)| w != self.current) {
            self.mark_entered_selection();
        }
        // Built in: other commands end the selection (selection.rs).
        let keep = std::mem::take(&mut self.keep_selection);
        if select.is_none() && !crate::selection::keeps_selection(base) && !keep {
            self.end_selection(self.current);
        }
        // Undo may take out a template being filled in.
        if matches!(base, "undo" | "redo") {
            self.end_snippets();
        }
        self.check_snippets();
    }

    /// New (the user's, 2026-12-26): one of the text's commands, at a
    /// question: it works on the answer, put in a buffer and window of its
    /// own for it, as on a line of a file, and the answer is what it leaves.
    /// The line breaks in a search's answer stand in as another character,
    /// so the answer is one line, and a line break ends it, so the line
    /// commands treat it as a line (`^X` cuts it as one).
    pub(crate) fn run_on_answer(&mut self, name: &str) -> CommandResult {
        let Some(p) = &mut self.prompt else {
            return Err(CommandError::bell());
        };
        let selection = p.selection().map(|(a, b)| match p.cursor <= a {
            true => (b, a),
            false => (a, b),
        });
        let cursor = p.cursor.min(p.text.len());
        let mut text: String = p
            .text
            .iter()
            .map(|&c| match c {
                '\n' => crate::prompt::LINE_BREAK,
                c => c,
            })
            .collect();
        text.push('\n');
        (p.fresh, p.mark) = (false, None);
        let mut buffer = Buffer::new(" answer", None);
        buffer.set_text(&text, Default::default());
        let b = self.buffers.insert(buffer);
        let (dot, top) = (
            self.buffers[b].new_position(cursor),
            self.buffers[b].new_position(0),
        );
        let w = self.windows.insert(Window::new(b, dot, top, 1));
        if let Some((anchor, head)) = selection {
            let ends = (
                self.buffers[b].new_position(anchor),
                self.buffers[b].new_position(head),
            );
            self.windows[w].selection = Some(ends);
        }
        let (current, mode) = (self.current, self.mode);
        self.current = w;
        self.on_answer = true;
        let result = self.run_command(name, None);
        self.on_answer = false;
        self.current = current;
        self.mode = mode;
        let dot = self.buffers[b].pos(self.windows[w].dot);
        let ends = self.windows[w]
            .selection
            .map(|(a, h)| (self.buffers[b].pos(a), self.buffers[b].pos(h)));
        let mut text: Vec<char> = self.buffers[b].text.to_string().chars().collect();
        self.windows.remove(w);
        self.buffers.remove(b);
        if text.last() == Some(&'\n') {
            text.pop();
        }
        let p = self.prompt.as_mut().ok_or_else(CommandError::bell)?;
        let len = text.len();
        p.text = text
            .into_iter()
            .map(|c| match c {
                crate::prompt::LINE_BREAK => '\n',
                c => c,
            })
            .collect();
        let keeps = commands::selecting(name).is_some() || crate::selection::keeps_selection(name);
        let ends = ends.filter(|&(a, h)| keeps && a.min(len) != h.min(len));
        // The answer's selection is from its mark to the cursor.
        p.cursor = ends.map_or(dot, |(_, h)| h).min(len);
        p.mark = ends.map(|(a, _)| a.min(len));
        result
    }

    fn run_action(&mut self, action: &Action, count: Option<usize>) -> CommandResult {
        match action {
            Action::Command(name) => {
                if self.mode == Mode::Prompt
                    && self.prompt.is_some()
                    && crate::prompt::edits_answer(name)
                {
                    return self.run_on_answer(name);
                }
                self.run_command(name, count)
            }
            Action::Macro(n) => {
                let keys = self.bindings.macros.get(n).cloned().unwrap_or_default();
                // New: one that opens a menu, as `default`'s letters in control
                // mode do, leaves the count for what's picked from it
                // (`10mj`), as a count before the menu's own key does.
                // Its first key may be a click's (`%click`), as `Ctrl+Alt+Z`.
                let mut first = keys.clone();
                if let Some(k) = first.first_mut()
                    && let Some(click) = self.bindings.click_for(*k)
                {
                    *k = click;
                }
                let opens = self.bindings.lookup(self.mode, &first) == Lookup::Prefix;
                let times = match opens {
                    true => {
                        self.count = count;
                        1
                    }
                    false => count.unwrap_or(1),
                };
                let body: Rc<[Input]> = keys
                    .into_iter()
                    .map(|k| Input::Key(k, Origin::Macro))
                    .collect();
                self.run_macro(body, times);
                Ok(())
            }
            Action::SwitchMode(n) => self.switch_mode(*n),
            Action::Udk(n) => self.run_keyboard_macro(*n, count.unwrap_or(1)),
            Action::UdkReplace(n) => self.rename_keyboard_macro(*n),
        }
    }

    /// A command by name, with a repeat count.
    fn run_command(&mut self, name: &str, count: Option<usize>) -> CommandResult {
        self.replace_selected(name);
        let select = commands::selecting(name);
        let Some(cmd) = select.or_else(|| commands::find(name)) else {
            return Err(CommandError::bell());
        };
        if !crate::mappings::KEEPS_CANCEL.contains(&cmd.name) {
            self.forget_cancel();
        }
        self.note_sizing_run(cmd.name);
        if select.is_some() {
            self.begin_selecting();
            self.selecting = true;
            let r = self.run_counted(cmd, count, true);
            self.selecting = false;
            self.extend_selection();
            return r;
        }
        // Left and Right with a selection go to its start or end.
        if matches!(cmd.name, "previous_character" | "next_character")
            && self.collapse_selection(cmd.name == "next_character")
        {
            return Ok(());
        }
        self.run_counted(cmd, count, false)
    }

    /// Runs a command with a repeat count, as its rule says; `select`, for
    /// a `select_` movement, has the selection follow each repeat.
    fn run_counted(
        &mut self,
        cmd: &'static Command,
        count: Option<usize>,
        select: bool,
    ) -> CommandResult {
        match cmd.count {
            CountRule::Repeat => {
                let n = count.unwrap_or(1);
                if n == 0 {
                    return Ok(());
                }
                (cmd.run)(self)?;
                if n > 1 {
                    // The rest run from the input queue, so an error or the
                    // interrupt key can stop them.
                    self.input.push_front(Input::Repeat {
                        cmd,
                        remaining: n - 1,
                        select,
                        one_step: self.one_step,
                    });
                }
                Ok(())
            }
            CountRule::Argument => {
                self.arg = count;
                (cmd.run)(self)
            }
            CountRule::Ignore => (cmd.run)(self),
        }
    }

    fn read_next_key(&mut self, r: ReadNext, key: Key, origin: Origin) {
        // The menu after `\` goes with the key after it.
        if r == ReadNext::InsertLiteral && self.templates_up() {
            self.menu = None;
        }
        let result = match (r, key) {
            // New (the user's, 2027-01-01): `\0` and octal digits type a
            // character by its code, and `\?` has a menu of them, as at a
            // prompt; no language has a template on either.
            (ReadNext::InsertLiteral, Key::Char('0')) => {
                self.read_next = Some(ReadNext::TextOctal(0, 1));
                self.message = "\\0".into();
                Ok(())
            }
            (ReadNext::InsertLiteral, Key::Char('?')) => self.open_characters(),
            (ReadNext::InsertLiteral, Key::Char(c)) => self.get_mapping(c),
            (ReadNext::TextOctal(n, k), Key::Char(c)) if c.is_digit(8) => {
                let n = (n * 8 + u64::from(c.to_digit(8).unwrap_or(0))).min(0o77777777);
                let k = (k + 1).min(9);
                self.read_next = Some(ReadNext::TextOctal(n, k));
                self.message = format!("\\{n:0k$o}");
                Ok(())
            }
            (ReadNext::TextOctal(n, _), _) => {
                let r = self.type_code(n, false);
                self.dispatch(key, origin);
                r
            }
            (ReadNext::PromptQuote, Key::Char('?')) => self.open_characters(),
            // `\@` has you type the answer (the user's, 2026-12-26), as the
            // original's `^@` key did; NUL is `\0`.
            (ReadNext::PromptQuote, Key::Char('@')) => {
                self.answer_from_user(origin == Origin::Typed)
            }
            // The digits show as they're typed, after the `\`
            // (`pending_quote`), until another key ends the number.
            (ReadNext::PromptQuote, Key::Char(c)) if c.is_digit(8) => {
                let d = c.to_digit(8).unwrap_or(0);
                self.read_next = Some(ReadNext::PromptOctal(d.into(), 1));
                Ok(())
            }
            // New (the user's, 2026-12-26): `\n` a line break, `\t` a tab,
            // as in C, shells and regular expressions.
            (ReadNext::PromptQuote, Key::Char('n')) => self.prompt_insert('\n'),
            (ReadNext::PromptQuote, Key::Char('t')) => self.prompt_insert('\t'),
            (ReadNext::PromptQuote, Key::Char(c)) => self.prompt_insert(c),
            (ReadNext::PromptOctal(n, k), Key::Char(c)) if c.is_digit(8) => {
                let n = (n * 8 + u64::from(c.to_digit(8).unwrap_or(0))).min(0o77777777);
                self.read_next = Some(ReadNext::PromptOctal(n, (k + 1).min(8)));
                Ok(())
            }
            (ReadNext::PromptOctal(n, _), _) => {
                let r = self.type_code(n, true);
                // The key that ended the number is a command of its own.
                self.dispatch(key, origin);
                r
            }
            _ => Err(CommandError::bell()),
        };
        if let Err(e) = result {
            self.fail(e);
        }
    }

    /// An error stops everything pending, as in the original: the repeat
    /// count, the rest of a macro, and type-ahead.
    pub(crate) fn fail(&mut self, e: CommandError) {
        // New: a macro cut short by one of its own keys says so, as the rest
        // are dropped (not when the interrupt key stops it, or after it's
        // ended).
        let in_macro = self.from_macro
            && self
                .input
                .iter()
                .any(|i| matches!(i, Input::Macro { .. } | Input::Key(_, Origin::Macro)));
        if in_macro {
            self.message = match e.0.is_empty() {
                true => "The macro stopped.".into(),
                false => format!("The macro stopped: {}", e.0),
            };
        } else if !e.0.is_empty() {
            self.message = e.0;
        }
        self.request(Request::Bell);
        self.count = None;
        self.prefix.clear();
        self.prefix_changed(false);
        self.read_next = None;
        self.input.clear();
    }

    fn run_macro(&mut self, body: Rc<[Input]>, count: usize) {
        if count > 0 && !body.is_empty() {
            self.input.push_front(Input::Macro {
                body,
                remaining: count,
            });
        }
    }

    /// The count for a command that takes it as an argument (1 if none).
    pub(crate) fn count_arg(&self) -> usize {
        self.arg.unwrap_or(1)
    }

    // ---- Keyboard macros (MACRO.RAT) ---------------------------------------

    /// `[`: starts remembering typed keys.
    pub(crate) fn start_remembering(&mut self) -> CommandResult {
        let was = self.recording.replace(Vec::new()).is_some();
        if was {
            return Err(CommandError::msg(
                "Already remembering... previous characters lost!",
            ));
        }
        self.message = "Remembering...".into();
        Ok(())
    }

    /// `]`, or `^]` in insert and overstrike modes: the keys typed since `[`
    /// become keyboard macro 0. Ignored when run from a macro.
    pub(crate) fn stop_remembering(&mut self) -> CommandResult {
        if !self.prefix_typed {
            return Ok(());
        }
        let Some(mut keys) = self.recording.take() else {
            return Ok(());
        };
        // Not the keys of this command itself.
        keys.truncate(self.recorded_before);
        self.keyboard_macros[0] = Some(keys.into());
        self.message = "Keyboard macro defined.".into();
        Ok(())
    }

    /// `xm`, `x0`-`x9`: runs a keyboard macro.
    fn run_keyboard_macro(&mut self, n: u8, count: usize) -> CommandResult {
        if n == 0 && self.recording.is_some() {
            self.recording = None;
            return Err(CommandError::msg(
                "You can't call a keyboard macro while defining it!",
            ));
        }
        if let Some(body) = self.keyboard_macros[n as usize].clone() {
            self.run_macro(body, count);
        }
        Ok(())
    }

    /// `xr1`-`xr9`: keyboard macro 0 becomes macro N, so up to ten can be
    /// kept.
    fn rename_keyboard_macro(&mut self, n: u8) -> CommandResult {
        if self.recording.is_some() {
            self.recording = None;
            return Err(CommandError::msg(
                "You can't rename a keyboard macro while defining it!",
            ));
        }
        if n > 0 {
            self.keyboard_macros[n as usize] = self.keyboard_macros[0].take();
            self.message = format!("Renamed macro 0 to macro {n}");
        }
        Ok(())
    }

    /// New: a `\` at a question waiting for its key, and the octal digits
    /// typed after it, to show at the cursor (the user's, 2026-12-26).
    pub(crate) fn pending_quote(&self) -> Option<String> {
        match &self.read_next {
            Some(ReadNext::PromptQuote) => Some("\\".into()),
            Some(ReadNext::PromptOctal(n, k)) => Some(format!("\\{n:0k$o}")),
            _ => None,
        }
    }

    /// The answer as it's shown: with what `pending_quote` says at the
    /// cursor.
    pub(crate) fn shown_prompt<'a>(&self, p: &'a Prompt) -> std::borrow::Cow<'a, Prompt> {
        let Some(pending) = self.pending_quote() else {
            return std::borrow::Cow::Borrowed(p);
        };
        let mut shown = p.clone();
        (shown.fresh, shown.mark) = (false, None);
        for c in pending.chars() {
            shown.insert(c);
        }
        std::borrow::Cow::Owned(shown)
    }

    /// `\@` at a question, in a macro: the user types, up to Return, and
    /// then the macro carries on (the original's prompt `^@`, `WOOD/NEW.DOC`,
    /// Feb 27, 1987; the code isn't on `window-last`). New (the user's,
    /// 2026-12-26): typed while a macro is being remembered, the user types
    /// a sample answer, up to Return, which the question goes on with now,
    /// so what the rest of the macro does can be seen, but which isn't
    /// remembered: the macro has `\@`, and asks each time it runs, as one
    /// written by hand would. Typed otherwise, it shows as `<prompt>`, as
    /// `^J` shows as `<newline>`, and is no part of the answer.
    fn answer_from_user(&mut self, typed: bool) -> CommandResult {
        let remembering = self.recording.is_some();
        let p = self.prompt_mut()?;
        match typed && !remembering {
            true => p.insert(crate::prompt::USERS_PART),
            // What's typed up to Return isn't remembered (`process_input`).
            false => {
                p.from_user = true;
                p.sampled |= typed;
            }
        }
        Ok(())
    }

    /// Pasted text goes into the prompt when one is showing, and otherwise
    /// into the buffer at the cursor.
    /// The text of the last paste, for the `<Paste>` key's command.
    pub(crate) fn pasted(&self) -> String {
        self.pasted.clone()
    }

    // ---- Requests and responses -------------------------------------------

    pub(crate) fn request(&mut self, r: Request) {
        self.requests.push(r);
    }

    pub(crate) fn new_request_id(&mut self) -> RequestId {
        let id = RequestId(self.next_request);
        self.next_request += 1;
        id
    }

    /// What's said of the files opened together, to go after a problem with
    /// one of them.
    fn opened_note(&self) -> String {
        match self.opened_several {
            true => format!(" {}", self.message),
            false => String::new(),
        }
    }

    fn resume_pending(&mut self, pending: Pending, outcome: Outcome) {
        match (pending, outcome) {
            (Pending::Load(b), Outcome::Read(result)) => {
                let Some(buffer) = self.buffers.get_mut(b) else {
                    return;
                };
                let path = buffer.path.clone().unwrap_or_default();
                match result {
                    Ok(bytes) => {
                        let (text, format) = encoding::decode(&bytes);
                        buffer.set_text(&text, format);
                        buffer.note_saved(self.change_marks);
                        buffer.load_state = LoadState::Ready;
                        buffer.disk = self.stamp;
                        let readonly = self.readonly_files && buffer.restore.is_none();
                        if let Some(r) = &mut buffer.restore {
                            r.readonly |= r.readonly_if_exists;
                        }
                        // No language from its name: perhaps from its
                        // first line (a session's choice still wins).
                        if buffer.language == 0
                            && let Some(lang) = self.language_by_first_line(&self.buffers[b].text)
                        {
                            self.set_language(b, lang);
                        }
                        if readonly {
                            self.start_readonly(b);
                        }
                        self.place_restored(b);
                    }
                    Err(IoError {
                        kind: IoErrorKind::NotFound,
                        ..
                    }) => {
                        buffer.load_state = LoadState::Ready;
                        self.message = match self.opened_several {
                            false => format!("New file: {path}"),
                            true if self.message.contains(" New: ") => {
                                format!("{}, {path}", self.message)
                            }
                            true => format!("{} New: {path}", self.message),
                        };
                        self.place_restored(b);
                    }
                    Err(IoError {
                        kind: IoErrorKind::IsFolder,
                        ..
                    }) => {
                        self.discard_buffer(b);
                        let opened = self.opened_note();
                        self.fail(CommandError::msg(format!(
                            "{path} is a folder, not a file.{opened}"
                        )));
                    }
                    Err(e) => {
                        buffer.load_state = LoadState::ReadFailed;
                        let (e, opened) = (e.message, self.opened_note());
                        self.message = format!("Can't read {path}: {e}{opened}");
                        self.request(Request::Bell);
                    }
                }
            }
            (
                Pending::Save {
                    buffer: b,
                    path,
                    rename,
                    token,
                    then,
                },
                Outcome::Written(result),
            ) => {
                if !self.buffers.contains_key(b) {
                    return;
                }
                if rename && result.is_ok() {
                    self.rename_to_file(b, &path);
                }
                let buffer = &mut self.buffers[b];
                match result {
                    Ok(()) => {
                        buffer.undo.saved_at(token);
                        if buffer.path.as_ref() == Some(&path) {
                            // None if they were off when it was asked for.
                            let lines = buffer.saving_lines.take();
                            buffer.saved_lines = lines.filter(|(t, _)| *t == token).map(|(_, l)| l);
                            buffer.changes = None;
                        }
                        if buffer.path.as_ref() == Some(&path) {
                            buffer.disk = self.stamp;
                            buffer.outside = Outside::Same;
                        }
                        let had_checkpoint = buffer.checkpoint.exists;
                        buffer.checkpoint = Default::default();
                        buffer.checkpoint.edits = buffer.edits;
                        if had_checkpoint {
                            self.requests
                                .push(Request::DeleteCheckpoint { path: path.clone() });
                        }
                        self.message = format!("Wrote {path}");
                        self.source_on_disk(b);
                        let next = match then {
                            Then::Nothing => Ok(()),
                            Then::ExitCheckAll => self.exit_check_all(),
                            Then::WriteAll { exit } => {
                                self.written += 1;
                                self.write_next_modified(exit)
                            }
                        };
                        if let Err(e) = next {
                            self.fail(e);
                        }
                    }
                    Err(e) => {
                        self.fail(CommandError::msg(format!(
                            "Can't write {path}: {}",
                            e.message
                        )));
                    }
                }
            }
            (Pending::Recover(b), Outcome::Read(result)) => {
                let Some(buffer) = self.buffers.get_mut(b) else {
                    return;
                };
                let path = buffer.path.clone().unwrap_or_default();
                match result {
                    Ok(bytes) => {
                        let (text, format) = encoding::decode(&bytes);
                        buffer.set_text(&text, format);
                        buffer.undo.forget_save_point();
                        buffer.checkpoint.exists = true;
                        buffer.load_state = LoadState::Ready;
                        self.message = format!("Recovered {path} from its checkpoint.");
                        // Its file too, for what its change marks compare
                        // with (the user's, 2026-12-31).
                        if self.change_marks {
                            self.read_saved_lines(b);
                        }
                        self.place_restored(b);
                    }
                    Err(e) => {
                        if e.kind != IoErrorKind::NotFound {
                            self.message =
                                format!("Can't read the checkpoint for {path}: {}", e.message);
                        }
                        let id = self.new_request_id();
                        self.requests.push(Request::ReadFile { id, path });
                        self.pending.insert(id, Pending::Load(b));
                    }
                }
            }
            (Pending::SavedLines(b), Outcome::Read(Ok(bytes))) => {
                if self.change_marks
                    && let Some(buffer) = self.buffers.get_mut(b)
                    && buffer.saved_lines.is_none()
                {
                    let (text, _) = encoding::decode(&bytes);
                    let text = crate::text::Text::new(&text);
                    buffer.saved_lines = Some(crate::changes::line_hashes(&text).into());
                    buffer.changes = None;
                }
            }
            (Pending::ReadMacros { path, at_start }, Outcome::Read(result)) => {
                if let Err(e) = self.macros_read(&path, result, at_start) {
                    self.fail(e);
                }
            }
            (Pending::WriteMacros { path }, Outcome::Written(result)) => {
                if let Err(e) = self.macros_written(&path, result) {
                    self.fail(e);
                }
            }
            (Pending::ReadInto { buffer, path }, Outcome::Read(result)) => {
                if let Err(e) = self.read_into(buffer, &path, result, false) {
                    self.fail(e);
                }
            }
            (Pending::Revert { buffer, path }, Outcome::Read(result)) => {
                if let Err(e) = self.revert_into(buffer, &path, result) {
                    self.fail(e);
                }
                self.source_on_disk(buffer);
            }
            (Pending::Reload { buffer, path }, Outcome::Read(result)) => {
                self.reload_from_outside(buffer, &path, result);
                self.source_on_disk(buffer);
            }
            (Pending::DiffBase { diff, path }, Outcome::Read(result)) => {
                self.diff_base_read(diff, &path, result);
            }
            (Pending::DiffCommit { diff }, Outcome::Commit(result)) => {
                self.diff_commit_read(diff, result);
            }
            (Pending::GitLog { source }, Outcome::Log(result)) => {
                crate::preview::git_log_read(self, source, result);
            }
            (Pending::DiffBack { diff, commit }, Outcome::Back(result)) => {
                self.diff_back_read(diff, &commit, result);
            }
            (Pending::ReadClipboard(then), Outcome::Clipboard(text)) => {
                self.clipboard_read(then, text);
            }
            (Pending::InsertFrom { buffer, path }, Outcome::Read(result)) => {
                if let Err(e) = self.read_into(buffer, &path, result, true) {
                    self.fail(e);
                }
            }
            (
                Pending::OpenNamed {
                    answer,
                    to,
                    mut folders,
                },
                Outcome::Listed(result),
            ) => {
                if let Some(last) = folders.last_mut() {
                    last.1 = Some(result);
                }
                if let Err(e) = self.open_named(answer, to, folders) {
                    self.fail(e);
                }
                self.check_focus();
            }
            // A folder that can't be read lists nothing.
            (Pending::ListFolder { path }, Outcome::Listed(result)) => {
                if let Some(folder) = self.prompt.as_mut().and_then(|p| p.folder.as_mut())
                    && folder.path == path
                {
                    folder.entries = Some(result.unwrap_or_default());
                }
            }
            (Pending::WriteRegion { path }, Outcome::Written(result)) => match result {
                Ok(()) => self.message = format!("Wrote {path}"),
                Err(e) => self.fail(CommandError::msg(format!(
                    "Can't write {path}: {}",
                    e.message
                ))),
            },
            _ => {}
        }
    }

    // ---- File commands -----------------------------------------------------

    pub(crate) fn write_current_buffer(&mut self) -> CommandResult {
        self.write_buffer(self.buffer_id(), Then::Nothing)
    }

    fn write_buffer(&mut self, b: BufferId, then: Then) -> CommandResult {
        match self.buffers[b].path.clone() {
            Some(path) => self.write_buffer_to(b, path, false, then),
            None => {
                // As the original (`FILEIO.RAT:107-127`); new: which buffer.
                let label = format!("Write buffer {} to file: ", self.buffers[b].name);
                self.ask(&label, Purpose::WriteAs { buffer: b, then });
                Ok(())
            }
        }
    }

    /// Writes buffer `b` to `path`; with `rename`, that becomes its file.
    pub(crate) fn write_buffer_to(
        &mut self,
        b: BufferId,
        path: String,
        rename: bool,
        then: Then,
    ) -> CommandResult {
        let cleared = self.outside.cleared.take() == Some(b);
        let buffer = &mut self.buffers[b];
        match buffer.load_state {
            LoadState::Reading | LoadState::Unread { .. } => {
                return Err(CommandError::msg("The file hasn't been read yet."));
            }
            LoadState::ReadFailed if !rename => {
                return Err(CommandError::msg(format!(
                    "Can't write {path}: it couldn't be read, so writing would lose it."
                )));
            }
            LoadState::Ready | LoadState::ReadFailed => {}
        }
        // New: changed outside since it was read, it's only written over if
        // you say so; and undone back past reading it again when it changed,
        // as undoing it all before exiting would (the user's, 2026-12-25).
        let undone = buffer.undo.undone_reload();
        if !rename && (buffer.outside == Outside::Changed || undone) {
            let label = match undone {
                true => format!(
                    "{}: undone past its change on disk: write over it [y/N]? ",
                    buffer.name
                ),
                false => format!(
                    "{} has changed on disk since it was read: write over it [y/N]? ",
                    buffer.name
                ),
            };
            self.ask(&label, Purpose::WriteChanged { buffer: b, then });
            return Ok(());
        }
        // And looked at first, in case it's changed since it was last.
        if !rename && !cleared && self.check_before_saving(b, &path, then) {
            return Ok(());
        }
        let buffer = &mut self.buffers[b];
        let bytes = encoding::encode(buffer.text.chunks(), buffer.format)
            .map_err(|u| CommandError::msg(format!("Can't write {path}: {u}")))?;
        let token = buffer.undo.mark_save_point();
        buffer.undo.forget_reload();
        // What's written, for its change marks once it's done, if it's to
        // its own file.
        if self.change_marks {
            let lines = buffer.line_hashes_now().into();
            buffer.saving_lines = Some((token, lines));
        }
        let id = self.new_request_id();
        let path_for_pending = path.clone();
        self.requests.push(Request::WriteFile { id, path, bytes });
        self.pending.insert(
            id,
            Pending::Save {
                buffer: b,
                path: path_for_pending,
                rename,
                token,
                then,
            },
        );
        Ok(())
    }

    /// Writes every modified file, one after another (`wa`, and `^Q` with
    /// `exit`). A failed write stops it.
    pub(crate) fn write_all_modified(&mut self, exit: bool) -> CommandResult {
        // From help or the buffer list, as `exit` does.
        if exit && self.special.is_some() {
            let only_back = !self.can_leave_views(self.mode);
            self.leave_special();
            if only_back {
                return Ok(());
            }
        }
        self.written = 0;
        self.write_next_modified(exit)
    }

    fn write_next_modified(&mut self, exit: bool) -> CommandResult {
        let next = self
            .buffers
            .iter()
            .find(|(_, b)| b.path.is_some() && b.is_modified())
            .map(|(id, _)| id);
        match next {
            Some(b) => self.write_buffer(b, Then::WriteAll { exit }),
            // As in the original, whose exit then asked about the current
            // buffer, which has no file (`EDIT.RAT:192`).
            None if exit => {
                let b = self.buffer_exited();
                if self.buffers[b].is_modified() {
                    self.ask("Save file [Y/n]? ", Purpose::ExitSave(b));
                } else {
                    self.finish_exit();
                }
                Ok(())
            }
            None => {
                // FILEIO.RAT:152-174.
                let n = self.written;
                let s = if n == 1 { "" } else { "s" };
                self.message = format!("Wrote {n} file{s}.");
                Ok(())
            }
        }
    }

    /// Exit (`^M`): if only the current file is modified, offers to save it;
    /// if others are, asks whether to save them all (new: `EDIT.RAT:187-205`
    /// asked about the current one, then whether to abandon the others).
    /// Buffers without a file name only count when they're the current one.
    /// From help or the buffer list, it's as if from the file behind, shown
    /// again so that a question about it makes sense; from a preview, as if
    /// from its file. But where the bindings have no other key to leave them
    /// by, it only does that.
    pub(crate) fn exit_command(&mut self) -> CommandResult {
        let in_view = self.special.is_some() || self.in_preview();
        if in_view && !self.can_leave_views(self.mode) {
            return self.go_back();
        }
        self.leave_special();
        let b = self.buffer_exited();
        if self.modified_for_exit() == [b] {
            self.ask("Save file [Y/n]? ", Purpose::ExitSave(b));
            Ok(())
        } else {
            self.exit_check_all()
        }
    }

    /// Whether `mode` has a key for leaving help, the buffer list
    /// and previews, other than `exit`.
    fn can_leave_views(&self, mode: Mode) -> bool {
        ["close_view", "leave_view", "end_selection_or_close"]
            .iter()
            .any(|c| self.bindings.keys_for(mode, c).is_some())
    }

    /// The buffer exiting takes as the current one: a preview's file's.
    fn buffer_exited(&self) -> BufferId {
        let b = self.buffer_id();
        self.preview_source(b).unwrap_or(b)
    }

    /// The modified buffers exiting asks about.
    fn modified_for_exit(&self) -> Vec<BufferId> {
        let current = self.buffer_exited();
        self.buffers
            .iter()
            .filter(|(id, b)| b.is_modified() && (b.path.is_some() || *id == current))
            .map(|(id, _)| id)
            .collect()
    }

    /// Exits, or asks whether to save what's modified first. There's no
    /// answer by default, as either could be the wrong one.
    fn exit_check_all(&mut self) -> CommandResult {
        let what = match self.modified_for_exit()[..] {
            [] => {
                self.finish_exit();
                return Ok(());
            }
            [b] => self.buffers[b].name.clone(),
            ref all => format!("{} files", all.len()),
        };
        self.ask(
            &format!("Save {what} before exiting [y/n]? "),
            Purpose::ExitAll,
        );
        Ok(())
    }

    /// Writes everything modified, then exits. The current buffer first, as
    /// it may need a name.
    fn save_all_and_exit(&mut self) -> CommandResult {
        self.written = 0;
        let b = self.buffer_exited();
        if self.buffers[b].is_modified() {
            self.write_buffer(b, Then::WriteAll { exit: true })
        } else {
            self.write_next_modified(true)
        }
    }

    fn finish_exit(&mut self) {
        self.delete_checkpoints();
        self.exiting = true;
        self.input.clear();
        self.request(Request::Exit);
    }

    // ---- Prompts -----------------------------------------------------------

    /// Shows a prompt; the answer goes to [`Self::answered`].
    pub(crate) fn ask(&mut self, label: &str, purpose: Purpose) {
        let mode = self.mode;
        let recall = match purpose.is_search() {
            true => &self.search_recall,
            false => &self.recall,
        };
        let mut prompt = Prompt::new(label, purpose, mode, recall);
        // A click isn't in the macro.
        prompt.recorded = self.recording.as_ref().map(|r| match self.clicked {
            Some(_) => (r.len(), r.len()),
            None => (self.recorded_before.min(r.len()), r.len()),
        });
        self.prompt = Some(prompt);
        self.mode = Mode::Prompt;
    }

    /// New: notes a change to the answer since it was last looked at as a
    /// step `pr_undo` takes back. Characters typed in a row are one step,
    /// and so are moves through one list of files; anything else (a
    /// deletion, a name starting over) is a step of its own.
    pub(crate) fn track_prompt(&mut self) {
        let pick = self.picked_from();
        let Some(p) = &mut self.prompt else {
            return;
        };
        let mut now = p.step(pick);
        if let Some(old) = p.seen.take() {
            if old.text != now.text {
                let at = old.cursor;
                let typed = now.text.len() == old.text.len() + 1
                    && now.text[..at] == old.text[..at]
                    && now.text[at + 1..] == old.text[at..];
                let same_list = now.pick.is_some() && now.pick == old.pick;
                let goes_on = (typed && p.typing) || same_list;
                if !goes_on || !p.redo.is_empty() {
                    p.undo.push(old);
                    p.redo.clear();
                }
                p.typing = typed;
            } else {
                // A pick of what was there already begins no moves.
                if old.pick.is_none() {
                    now.pick = None;
                }
                p.typing &= old.cursor == now.cursor;
            }
        }
        p.seen = Some(now);
        // The find box searches as you type.
        self.follow_find();
    }

    /// `pr_undo` and `pr_redo` (new): the answer as it was before the last
    /// change, or after the last undone.
    pub(crate) fn prompt_undo(&mut self) -> CommandResult {
        self.prompt_step(true)
    }

    pub(crate) fn prompt_redo(&mut self) -> CommandResult {
        self.prompt_step(false)
    }

    fn prompt_step(&mut self, back: bool) -> CommandResult {
        // The find box, once it's gone to a match or replaced: the text's.
        if let Some(done) = self.find_undo(back) {
            return done;
        }
        let pick = self.picked_from();
        let p = self.prompt_mut()?;
        let now = p.step(pick);
        let (from, to) = match back {
            true => (&mut p.undo, &mut p.redo),
            false => (&mut p.redo, &mut p.undo),
        };
        let step = from.pop().ok_or_else(CommandError::bell)?;
        to.push(now);
        p.text = step.text.clone();
        p.cursor = step.cursor;
        p.typing = false;
        p.repick = step.pick.clone().map(|typed| (typed, p.answer()));
        p.seen = Some(step);
        // The list follows what's in the prompt now.
        self.forget_pick();
        self.record_prompt();
        Ok(())
    }

    /// The character numbered `n`, `\351`, typed at the prompt or in the
    /// text, before what ended the number, a command of its own (the
    /// user's, 2027-01-01: a replace it ended, as typed after it, left ^Z
    /// the field's).
    fn type_code(&mut self, n: u64, prompt: bool) -> CommandResult {
        let n = u32::try_from(n).unwrap_or(u32::MAX);
        let c = char::from_u32(n).unwrap_or('\u{FFFD}');
        if !prompt {
            self.message.clear();
            self.insert_text(&c.to_string());
            return Ok(());
        }
        let r = self.prompt_insert(c);
        self.track_prompt();
        r
    }

    /// A press of the mouse ends a number being typed after `\`, as a key
    /// does: a click on `Once` replaces with it.
    pub(crate) fn end_code(&mut self) {
        let (n, prompt) = match self.read_next {
            Some(ReadNext::PromptOctal(n, _)) => (n, true),
            Some(ReadNext::TextOctal(n, _)) => (n, false),
            _ => return,
        };
        self.read_next = None;
        if let Err(e) = self.type_code(n, prompt) {
            self.fail(e);
        }
    }

    pub(crate) fn prompt_mut(&mut self) -> Result<&mut Prompt, CommandError> {
        self.prompt.as_mut().ok_or_else(CommandError::bell)
    }

    pub(crate) fn prompt_insert(&mut self, c: char) -> CommandResult {
        self.prompt_mut()?.insert(c);
        Ok(())
    }

    /// Text pasted at a prompt: without its line breaks, except for what to
    /// search for and replace.
    pub(crate) fn prompt_paste(&mut self, text: &str) -> CommandResult {
        let p = self.prompt_mut()?;
        let lines = p.purpose.is_search();
        for c in text.chars().filter(|&c| lines || c != '\n') {
            p.insert(c);
        }
        Ok(())
    }

    pub(crate) fn prompt_recall(&mut self, previous: bool) -> CommandResult {
        let p = self.prompt.as_mut().ok_or_else(CommandError::bell)?;
        if p.hides() {
            return Err(CommandError::bell());
        }
        let recall = match p.purpose.is_search() {
            true => &self.search_recall,
            false => &self.recall,
        };
        if previous {
            p.recall_previous(recall);
        } else {
            p.recall_next(recall);
        }
        Ok(())
    }

    pub(crate) fn prompt_quote(&mut self) -> CommandResult {
        // New: in the find box with `.*` on, `\` types itself, as regular
        // expressions are full of them.
        let regex = self.find_options.regex;
        if self.prompt_mut()?.purpose.is_find() && regex && self.last_key == Key::Char('\\') {
            return self.prompt_insert('\\');
        }
        self.read_next = Some(ReadNext::PromptQuote);
        Ok(())
    }

    /// Ends the prompt: with the answer (Return), or `None` if aborted (Esc).
    pub(crate) fn finish_prompt(&mut self, accept: bool) -> CommandResult {
        if accept
            && let Some(p) = &mut self.prompt
            && p.from_user
        {
            // Return ends only the user's part; the macro carries on.
            p.from_user = false;
            return Ok(());
        }
        // The find box: Return goes to the next match, Esc closes it.
        if self.prompt.as_ref().is_some_and(|p| p.purpose.is_find()) {
            // Shift+Return, where the terminal sends it, the match before.
            let shifted = matches!(
                self.last_key,
                Key::Mod(m, crate::keys::Base::Char('\r')) if m.has(crate::keys::Mods::SHIFT)
            );
            if accept {
                return crate::find::find_return(self, shifted);
            }
            self.close_find(true);
            return Ok(());
        }
        let mut p = self.prompt.take().ok_or_else(CommandError::bell)?;
        self.mode = p.return_mode;
        p.drop_started(&self.folders);
        let mut answer = p.answer();
        let mut file = String::new();
        if accept && p.purpose.asks_for_file() {
            // Several stay as typed, in case they're one file's name.
            let names = match p.takes_several() {
                true => self.files_named(&answer).concat(),
                false => vec![self.file_named(&answer)],
            };
            file = names.last().cloned().unwrap_or_default();
            match (p.takes_several(), names.len()) {
                (false, _) => answer = file.clone(),
                (true, 0 | 1) if !answer.contains(crate::prompt::SEVERAL) => {
                    answer = crate::prompt::quoted(&file)
                }
                _ => {}
            }
        }
        let selected = p.started_selected && !answer.is_empty() && answer == p.selected;
        if accept {
            // Searching again for what's selected, the last match, perhaps
            // in other capitals, isn't another answer.
            let again = selected
                && answer
                    .chars()
                    .map(crate::search::fold)
                    .eq(self.search.chars().map(crate::search::fold));
            match p.purpose.is_search() {
                _ if again || p.hides() => {}
                true => self.search_recall.add(&answer),
                false => self.recall.add(&answer),
            }
            if !file.is_empty() {
                let folder = crate::paths::split_path(&file).0;
                self.last_folder = match self.folders.tidy(folder) {
                    f if f == "./" || f == ".\\" => String::new(),
                    f => f,
                };
            }
            self.answered(p.purpose, Some(answer))
        } else {
            self.answered(p.purpose, None)?;
            Err(CommandError::msg("Aborted."))
        }
    }

    /// A file's name as typed at a question for one, where it last starts
    /// over, and as short as it can be. Only a folder, as the question
    /// started with, is no name.
    pub(crate) fn file_named(&self, name: &str) -> String {
        let name = self.folders.effective(name);
        if name.ends_with(['/', '\\']) || name == "~" {
            return String::new();
        }
        let name = crate::paths::without_dot(name);
        self.folders.tidy(&name)
    }

    /// The files named in an answer that can be several, by page.
    pub(crate) fn files_named(&self, answer: &str) -> Vec<Vec<String>> {
        let mut pages = vec![Vec::new()];
        for n in crate::prompt::names(answer) {
            if n.page {
                pages.push(Vec::new());
            }
            let file = self.file_named(&n.text);
            if let Some(page) = pages.last_mut()
                && !file.is_empty()
            {
                page.push(file);
            }
        }
        pages
    }

    fn answered(&mut self, purpose: Purpose, answer: Option<String>) -> CommandResult {
        let Some(answer) = answer else {
            if matches!(purpose, Purpose::ShellPassword) {
                self.shell_password_answer(None);
            }
            return Ok(());
        };
        match purpose {
            Purpose::WriteChanged { buffer: b, then } => {
                let Some(buffer) = self.buffers.get_mut(b) else {
                    return Err(CommandError::bell());
                };
                match (is_yes(&answer, false), buffer.path.clone()) {
                    (true, Some(path)) => {
                        buffer.outside = Outside::Same;
                        buffer.undo.forget_reload();
                        self.outside.cleared = Some(b);
                        self.write_buffer_to(b, path, false, then)
                    }
                    _ => Err(CommandError::msg("Not written.")),
                }
            }
            Purpose::ExitSave(b) => {
                if !is_yes(&answer, true) {
                    self.finish_exit();
                    Ok(())
                } else if self.buffers.contains_key(b) {
                    self.write_buffer(b, Then::ExitCheckAll)
                } else {
                    Err(CommandError::bell())
                }
            }
            Purpose::ExitAll => match answer.trim_start().chars().next() {
                Some('y' | 'Y') => self.save_all_and_exit(),
                Some('n' | 'N') => {
                    self.finish_exit();
                    Ok(())
                }
                // Asked again, until it's one or the other, or aborted.
                _ => self.exit_check_all(),
            },
            Purpose::Find => Ok(()),
            Purpose::MacroFile { write } => self.macro_file_answer(&answer, write),
            Purpose::ShellCommand => self.shell_command_answer(&answer),
            Purpose::ShellPassword => {
                self.shell_password_answer(Some(&answer));
                Ok(())
            }
            Purpose::Language => self.language_answer(&answer),
            Purpose::Page => {
                self.switch_to_page(crate::pages::page_number(&answer));
                Ok(())
            }
            Purpose::Line => crate::lines::goto_line_answer(self, &answer),
            Purpose::VisitFile { to } => self.open_named(answer, to, Vec::new()),
            Purpose::VisitBuffer { to } => {
                self.visit_buffer_answer(&answer, to)?;
                self.log_visited()
            }
            Purpose::CompareWith(b) => crate::preview::compare_answer(self, b, &answer),
            Purpose::CompareWithBuffer(b) => {
                crate::preview::compare_buffer_answer(self, b, &answer)
            }
            Purpose::DiffWithGit(b) => crate::preview::git_answer(self, b, &answer),
            Purpose::ReadFile(b) | Purpose::InsertFile(b) => {
                if answer.is_empty() {
                    return Err(CommandError::msg("Aborted."));
                }
                let id = self.new_request_id();
                self.requests.push(Request::ReadFile {
                    id,
                    path: answer.clone(),
                });
                let pending = match purpose {
                    Purpose::ReadFile(_) => Pending::ReadInto {
                        buffer: b,
                        path: answer,
                    },
                    _ => Pending::InsertFrom {
                        buffer: b,
                        path: answer,
                    },
                };
                self.pending.insert(id, pending);
                Ok(())
            }
            Purpose::WriteAs { buffer, then } => {
                if answer.is_empty() {
                    return Err(CommandError::msg("Aborted."));
                }
                if !self.buffers.contains_key(buffer) {
                    return Err(CommandError::bell());
                }
                // New: another buffer has that file. One file stays one
                // buffer: this one takes its place, if it has no changes to
                // lose, and you say so.
                if let Some(other) = self.buffer_for_file(&answer).filter(|&o| o != buffer) {
                    let name = &self.buffers[other].name;
                    // Its layout written over the file it lays out is
                    // surely a slip.
                    if self.preview_source(buffer) == Some(other) {
                        return Err(CommandError::msg(format!(
                            "{name} is what this is a preview of: it can't be saved over it."
                        )));
                    }
                    if self.buffers[other].is_modified() {
                        return Err(CommandError::msg(format!(
                            "{name} has unsaved changes in another buffer: save or revert it first."
                        )));
                    }
                    let label = format!("{name} is open in another buffer: write over it [y/N]? ");
                    let purpose = Purpose::WriteOverBuffer {
                        buffer,
                        other,
                        then,
                    };
                    self.ask(&label, purpose);
                    return Ok(());
                }
                self.save_as(buffer, answer, then)
            }
            Purpose::WriteOverBuffer {
                buffer,
                other,
                then,
            } => {
                let both = self.buffers.contains_key(buffer) && self.buffers.contains_key(other);
                let path = both.then(|| self.buffers[other].path.clone()).flatten();
                match (is_yes(&answer, false), path) {
                    // Help or the buffer list, written, stays as it is.
                    (true, Some(path)) if self.is_view(buffer) => {
                        self.write_buffer_to(buffer, path, false, then)
                    }
                    (true, Some(path)) => {
                        self.take_place_of(buffer, other);
                        self.save_as(buffer, path, then)
                    }
                    (true, None) => Err(CommandError::bell()),
                    (false, _) => Err(CommandError::msg("Not written.")),
                }
            }
            Purpose::WriteRegion(b) => {
                if answer.is_empty() {
                    // The original's local printer.
                    return Err(CommandError::msg("No file name given."));
                }
                let buffer = self.buffers.get(b).ok_or_else(CommandError::bell)?;
                let (Some(m1), Some(m2)) = (buffer.mark(0), buffer.mark(1)) else {
                    return Err(CommandError::msg("Both marks must be set!"));
                };
                let text = buffer.text.slice_string(m1.min(m2)..m1.max(m2));
                let bytes = encoding::encode([text.as_str()], buffer.format)
                    .map_err(|u| CommandError::msg(format!("Can't write {answer}: {u}")))?;
                let id = self.new_request_id();
                self.requests.push(Request::WriteFile {
                    id,
                    path: answer.clone(),
                    bytes,
                });
                self.pending
                    .insert(id, Pending::WriteRegion { path: answer });
                Ok(())
            }
        }
    }

    // ---- Helpers for commands ---------------------------------------------

    pub(crate) fn buffer_id(&self) -> BufferId {
        self.windows[self.current].buffer
    }

    pub(crate) fn text(&self) -> &Text {
        &self.buffers[self.buffer_id()].text
    }

    pub(crate) fn dot(&self) -> usize {
        let w = &self.windows[self.current];
        self.buffers[w.buffer].pos(w.dot)
    }

    pub(crate) fn set_dot(&mut self, pos: usize) {
        let w = &self.windows[self.current];
        let (b, d) = (w.buffer, w.dot);
        self.buffers[b].set_pos(d, pos);
    }

    pub(crate) fn top(&self) -> usize {
        let w = &self.windows[self.current];
        self.buffers[w.buffer].pos(w.top)
    }

    pub(crate) fn set_top(&mut self, pos: usize) {
        let w = &self.windows[self.current];
        let (b, t) = (w.buffer, w.top);
        self.buffers[b].set_pos(t, pos);
    }

    pub(crate) fn window_height(&self) -> usize {
        self.windows[self.current].height
    }

    pub(crate) fn dot_is_visible(&self) -> bool {
        self.window_shows_pos(self.current, self.dot())
    }

    /// An error if the current buffer's text can't be changed, or can't in
    /// the mode it's in.
    pub(crate) fn check_changeable(&self) -> CommandResult {
        let buffer = self.current_buffer_ref();
        if buffer.read_only {
            return Err(CommandError::msg(format!(
                "{} can't be changed.",
                buffer.name
            )));
        }
        let map = self.bindings.settings(self.text_mode());
        // An answer can be edited whatever the text can.
        if map.nowrite && !self.on_answer {
            return Err(CommandError::msg(format!(
                "The text can't be changed in {} mode.",
                map.name
            )));
        }
        Ok(())
    }

    /// Makes a change to the current buffer, unless it can't be changed:
    /// whether it did.
    fn apply(&mut self, change: Change) -> bool {
        if let Err(e) = self.check_changeable() {
            self.fail(e);
            return false;
        }
        let (start, changes) = match change {
            Change::Insert { at, .. } => (at, true),
            Change::Delete { start, end } => (start, start < end),
        };
        if changes && let Err(e) = self.check_shell_text(start) {
            self.fail(e);
            return false;
        }
        let cursor = self.command_start();
        self.current_buffer().apply(&change, cursor);
        true
    }

    /// Replaces all the current buffer's text, as one change for undo, even
    /// in a readonly map: `revert_buffer`, which shows what's on disk.
    pub(crate) fn reload_text(&mut self, text: &str) {
        let cursor = self.command_start();
        let end = self.text().len();
        let buffer = self.current_buffer();
        buffer.apply(&Change::Delete { start: 0, end }, cursor);
        let text = text.to_string();
        buffer.apply(&Change::Insert { at: 0, text }, cursor);
    }

    /// Where the cursor was when the command began, for undo.
    fn command_start(&self) -> usize {
        match self.group_start {
            Some((b, c)) if b == self.buffer_id() => c,
            _ => self.dot(),
        }
    }

    /// Replaces text in many places of the current buffer, as one change.
    /// Returns whether it could.
    pub(crate) fn replace_all(&mut self, places: crate::undo::Replacements) -> bool {
        if let Err(e) = self.check_changeable() {
            self.fail(e);
            return false;
        }
        let first = places.iter().next().map_or(0, |p| p.gap);
        if let Err(e) = self.check_shell_text(first) {
            self.fail(e);
            return false;
        }
        let cursor = self.command_start();
        self.current_buffer().replace_all(places, cursor);
        true
    }

    /// Deletes `start..end` in the current buffer.
    pub(crate) fn delete(&mut self, start: usize, end: usize) {
        self.apply(Change::Delete { start, end });
    }

    /// Inserts text at the cursor and moves the cursor past it (the
    /// original's `insert_string`).
    pub(crate) fn insert_text(&mut self, text: &str) {
        let at = self.dot();
        let done = self.apply(Change::Insert {
            at,
            text: text.to_string(),
        });
        if done {
            self.set_dot(at + text.chars().count());
        }
    }

    /// Replaces the text of a named buffer such as `kill` or `Save`,
    /// creating it if needed (the original's `q_copy_region_to_buffer`).
    pub(crate) fn set_named_buffer(&mut self, name: &str, text: &str) {
        let id = match self.buffers.iter().find(|(_, b)| b.name == name) {
            Some((id, _)) => id,
            None => self.add_buffer(Buffer::new(name, None)),
        };
        self.buffers[id].set_text(text, Default::default());
    }

    /// The text of a named buffer, or the original's error if there's none.
    pub(crate) fn named_buffer(&self, name: &str) -> Result<String, CommandError> {
        self.buffer_text(name)
            .ok_or_else(|| CommandError::msg(format!("Non-existent buffer: \"{name}\"")))
    }

    /// The region between the marks, in order, or an error if a mark isn't
    /// set. New: the selection, if there is one; usually the same, as
    /// selecting sets the marks, but a search's match doesn't.
    pub(crate) fn region(&self) -> Result<(usize, usize), CommandError> {
        if let Some(r) = self.selection(self.current).filter(|(a, b)| a < b) {
            return Ok(r);
        }
        let b = &self.buffers[self.buffer_id()];
        match (b.mark(0), b.mark(1)) {
            (Some(m1), Some(m2)) => Ok((m1.min(m2), m1.max(m2))),
            _ => Err(CommandError::msg("Both marks must be set!")),
        }
    }

    pub(crate) fn current_buffer_ref(&self) -> &Buffer {
        &self.buffers[self.buffer_id()]
    }

    pub(crate) fn current_buffer(&mut self) -> &mut Buffer {
        let b = self.buffer_id();
        &mut self.buffers[b]
    }

    pub(crate) fn upper_case(&self) -> bool {
        self.buffers[self.buffer_id()].upper_case
    }

    /// Replaces `start..end` with `text`. Positions at either end of the old
    /// text end up at the same end of the new, so marks around a region stay
    /// around it.
    pub(crate) fn replace(&mut self, start: usize, end: usize, text: &str) {
        let b = self.buffer_id();
        let at_end = self.buffers[b].positions_at(end);
        self.delete(start, end);
        let at = self.dot();
        self.set_dot(start);
        self.insert_text(text);
        self.set_dot(at);
        let new_end = start + text.chars().count();
        for id in at_end {
            self.buffers[b].set_pos(id, new_end);
        }
    }

    pub(crate) fn set_clipboard(&mut self, text: String) {
        self.request(Request::SetClipboard(text));
    }

    /// `^P`: asks where to write the region.
    pub(crate) fn write_text(&mut self) -> CommandResult {
        self.region()?;
        let b = self.buffer_id();
        self.ask("Write region to file: ", Purpose::WriteRegion(b));
        Ok(())
    }

    /// The text of a named buffer such as `kill`.
    pub fn buffer_text(&self, name: &str) -> Option<String> {
        self.buffers
            .values()
            .find(|b| b.name == name)
            .map(|b| b.text.to_string())
    }

    /// Closes the open undo group in every buffer; the next edit starts a
    /// new one, returning the cursor to where it is now when undone. Not in
    /// a macro, whose run is one, nor between a command's repeats.
    pub(crate) fn seal_groups(&mut self) {
        if !self.one_step {
            self.seal_groups_now();
        }
    }

    /// The same even in a macro: undoing and redoing there.
    fn seal_groups_now(&mut self) {
        let current = self.buffer_id();
        let dot = self.dot();
        for (id, b) in self.buffers.iter_mut() {
            b.undo.seal((id == current).then_some(dot));
        }
        self.group_start = Some((current, dot));
        self.group_selection = self.selection_ends();
    }

    /// `undo`; a step that replaced or deleted a selection selects it again.
    pub(crate) fn undo(&mut self) -> CommandResult {
        self.end_selection(self.current);
        self.seal_groups_now();
        let b = self.buffer_id();
        let dot = self.buffers[b]
            .undo()
            .ok_or_else(|| CommandError::msg("Nothing to undo."))?;
        // Reading the file again, each place stays put (`Buffer::undo`).
        if let Some(dot) = dot {
            self.set_dot(dot);
        }
        let group = self.buffers[b].undo.last_undone();
        // New: taking back the file's change on disk is said.
        if group.is_some_and(|g| self.buffers[b].undo.is_reload(g)) {
            self.message = format!(
                "Undid reading {} again: the file on disk is newer.",
                self.buffers[b].name
            );
        }
        let selection = group.and_then(|g| g.selection);
        let replaced = group.and_then(|g| Some((g.replaced?, g.replacements())));
        if let Some((anchor, head)) = selection {
            self.select_ends(anchor, head);
        }
        if let Some((first, n)) = replaced {
            self.show_replaced(first, n, "undone");
        }
        self.group_start = Some((b, self.dot()));
        self.group_selection = self.selection_ends();
        Ok(())
    }

    pub(crate) fn redo(&mut self) -> CommandResult {
        self.end_selection(self.current);
        self.seal_groups_now();
        let b = self.buffer_id();
        let dot = self.buffers[b]
            .redo()
            .ok_or_else(|| CommandError::msg("Nothing to redo."))?;
        // Reading the file again, each place stays put (`Buffer::redo`).
        if let Some(dot) = dot {
            self.set_dot(dot);
        }
        let group = self.buffers[b].undo.last_done();
        let kept = group.and_then(|g| g.kept);
        let replaced = group.and_then(|g| Some((g.replacement()?, g.replacements())));
        if let Some((anchor, head)) = kept {
            self.select_ends(anchor, head);
        }
        if let Some((first, n)) = replaced {
            self.show_replaced(first, n, "redone");
        }
        self.group_start = Some((b, self.dot()));
        self.group_selection = self.selection_ends();
        Ok(())
    }

    /// After undoing or redoing a query replace's step: the first of the `n`
    /// places changed, selected, without moving the marks.
    fn show_replaced(&mut self, (start, end): (usize, usize), n: usize, what: &str) {
        if start < end {
            self.select_match(start, end);
        } else {
            self.set_dot(start);
        }
        if n > 1 {
            self.message = format!("{n} replacements {what}; this is the first.");
        }
    }

    pub(crate) fn mode(&self) -> Mode {
        self.mode
    }

    /// `mode_N`: key map N, numbered as in the original, so `mode_0` is
    /// control mode (`KEY1.BND:32-34`).
    fn switch_mode(&mut self, n: u8) -> CommandResult {
        match self.mode {
            // Only control's routine knew `mode_N` (`KEY1.BND:15-37`): a
            // prompt or the calculator refuses it (`PROMPT.BND:10`,
            // `CALC.BND:9`).
            Mode::Prompt | Mode::Calc => return Err(CommandError::bell()),
            _ => {}
        }
        let mode = Mode::number(n).ok_or_else(CommandError::bell)?;
        // Prompts and the calculator are entered by their commands, which
        // set them up; their keys alone would do nothing. `running` isn't a
        // mode to be in: its keys act alongside one.
        if matches!(mode, Mode::Prompt | Mode::Calc | Mode::Running) {
            return Err(CommandError::msg(format!("Can't switch to mode {n}.")));
        }
        self.set_mode(mode);
        self.message = format!("Mode {n}");
        Ok(())
    }

    /// Switches map; between maps a buffer is in (not prompts, query
    /// replace or the calculator), remembering the one left for
    /// `exit=previous`.
    pub(crate) fn set_mode(&mut self, mode: Mode) {
        if mode != self.mode && !mode.is_fixed() && !self.mode.is_fixed() {
            self.previous_mode = Some(self.mode);
        }
        self.mode = mode;
    }

    /// The map of the buffer being edited: under a prompt, query replace or
    /// the calculator, the one they return to.
    fn text_mode(&self) -> Mode {
        match self.mode {
            Mode::Prompt => self.prompt.as_ref().map_or(self.mode, |p| p.return_mode),
            Mode::Calc => self.calc.return_mode,
            m => m,
        }
    }

    pub(crate) fn last_key(&self) -> Key {
        self.last_key
    }

    pub(crate) fn read_literal(&mut self) {
        self.read_next = Some(ReadNext::InsertLiteral);
    }

    pub(crate) fn hug(&self) -> Option<usize> {
        self.hug
    }

    pub(crate) fn set_hug(&mut self, col: usize) {
        self.hug = Some(col);
    }

    pub(crate) fn clear_hug(&mut self) {
        self.hug = None;
    }

    /// The buffer's language's step, else the editor's.
    pub(crate) fn indent_step(&self) -> usize {
        self.language().indent_step.unwrap_or(self.indent_step)
    }

    // ---- Layout and drawing ------------------------------------------------

    /// After each event: files shown for the first time are read, and
    /// previews follow their buffers.
    pub(crate) fn update_shown(&mut self) {
        if self.is_diff_window(self.current) {
            self.last_diff = Some(self.current);
        }
        self.read_shown_files();
        self.update_previews();
    }

    /// Scrolls the windows to show their cursors: every window's top kept at
    /// a row's start, and any whose cursor has left it recentred, the cursor
    /// `(height-1)/2` rows from the top (`SCREEN.RAT:128-137`).
    ///
    /// The front end calls this before [`Editor::render`], once everything
    /// waiting has been handled: as in the original (`sc_update`,
    /// `UPDATE.RAT:120`), windows don't scroll between keys typed ahead, nor
    /// (it does nothing then) in the middle of a macro or repeat, so commands
    /// don't see windows scrolled or not by how fast one types or where a
    /// macro happens to pause. The mouse is different: it points at what's
    /// shown, so each of its events does this.
    pub fn place_windows(&mut self) {
        self.open_current_window();
        if self.next_input_index().is_some() {
            return;
        }
        for w in self.all_windows() {
            self.place_window(w);
        }
        self.align_previews();
        self.lead_sources();
        // And the others beside a file one led (the user's, 2026-12-31).
        self.align_previews();
    }

    /// The windows and their mode lines, and the cursor (column, row).
    pub(crate) fn render_windows(&self) -> (Vec<Row>, (u16, u16)) {
        let width = self.width as usize;
        let mut rows: Vec<Row> = Vec::with_capacity(self.height as usize);
        let mut cursor = (0, 0);
        for &lead in &self.window_order {
            let top = rows.len();
            let height = self.windows[lead].height;
            rows.extend((0..height).map(|_| Row::default()));
            let panes = self.panes_of(lead);
            let mut x = 0;
            for (n, &w) in panes.iter().enumerate() {
                let mut at = None;
                let pane = self.pane_rows(w, &mut at);
                for (row, piece) in rows[top..].iter_mut().zip(pane) {
                    row.spans.extend(piece.spans.into_iter().map(|mut span| {
                        span.col += x as u16;
                        span
                    }));
                    if let Some((from, to)) = piece.band {
                        row.band = Some((from + x as u16, to + x as u16));
                    }
                }
                if let Some((col, row)) = at {
                    cursor = ((x + col) as u16, (top + row) as u16);
                }
                x += self.windows[w].width;
                if n + 1 < panes.len() {
                    // Lit beside the current pane.
                    let style = match self.current == w || self.current == panes[n + 1] {
                        true => Style::CurrentDivider,
                        false => Style::Divider,
                    };
                    for row in &mut rows[top..] {
                        row.spans.push(Span {
                            col: x as u16,
                            text: "│".into(),
                            style,
                        });
                    }
                    x += 1;
                }
            }
            rows.push(self.mode_line(lead, width));
        }
        (rows, cursor)
    }

    /// The rows of a window, or a pane, as wide as it is; and where the
    /// cursor is in them, if it's the current one.
    fn pane_rows(&self, w: WindowId, cursor: &mut Option<(usize, usize)>) -> Vec<Row> {
        let mut rows: Vec<Row> = Vec::new();
        let win = &self.windows[w];
        let buffer = &self.buffers[win.buffer];
        let text = &buffer.text;
        let dot = buffer.pos(win.dot);
        let scope = self.scope_in(w);
        // A template's fields, as faint as where searches look; an empty
        // one on the character after it.
        let fields = self.fields_in(w);
        let in_field = |pos: usize| {
            fields
                .iter()
                .any(|&(a, z)| (a..z.max(a + 1)).contains(&pos))
        };
        let dragged = self.selection(w);
        // The find box's match when it's empty (`^`, `\b`), as the cursor
        // is in the box: the character after it, as if it were the cursor;
        // and so the template's field the cursor is in, empty, as a field
        // with text is selected.
        let empty_match = dragged
            .filter(|&(a, b)| a == b && self.find_window() == Some(w))
            .map(|(a, _)| a)
            .or(self.empty_field_in(w));
        let segments = self.segments(w);
        // From the first row of text: the find box may take the rows above.
        let kinds = match (
            segments.iter().flatten().next(),
            segments.iter().flatten().last(),
        ) {
            (Some(first), Some(last)) => {
                self.kinds_in(win.buffer, first.start, last.end.max(first.end))
            }
            _ => Vec::new(),
        };
        let mut next_kind = 0;
        // The find box's matches.
        let found = match (
            segments.iter().flatten().next(),
            segments.iter().flatten().last(),
        ) {
            (Some(first), Some(last)) => self.found_in(w, first.start, last.end.max(first.end)),
            _ => Vec::new(),
        };
        let mut next_found = 0;
        // What the find box replaced, in green.
        let replaced = match (
            segments.iter().flatten().next(),
            segments.iter().flatten().last(),
        ) {
            (Some(first), Some(last)) => self.replaced_in(w, first.start, last.end.max(first.end)),
            _ => Vec::new(),
        };
        let mut next_replaced = 0;
        // A diff's tints.
        let tints = match (
            segments.iter().flatten().next(),
            segments.iter().flatten().last(),
        ) {
            (Some(first), Some(last)) => self.tints_in(w, first.start, last.end.max(first.end) + 1),
            _ => Vec::new(),
        };
        let mut next_tint = 0;
        let gutter = self.window_gutter(w);
        // The cursor's line, highlighted where the map says (`line=tint`);
        // not in the Session log (the user's, 2026-12-31).
        let tinted = (w == self.current
            && self.insert_line
            && buffer.name != crate::shell::SESSION_LOG
            && self.bindings.settings(self.edit_mode()).line_tint)
            .then(|| text.line_of(dot));
        let numbered = self.numbers_shown(win.buffer);
        let changes = (gutter > 0).then(|| self.own_changes(w)).flatten();
        let marker = self.scroll_marker_in(w, &segments);
        let width = win.width;
        let text_width = width.saturating_sub(gutter);
        for seg in segments {
            let mut layout = LineLayout::new(text_width);
            let mut has_cursor = false;
            let mut number = None;
            // Its line's change mark, and whether this is its last row.
            let mut mark = None;
            if let (Some(c), Some(s)) = (changes, seg) {
                let line = text.line_of(s.start);
                let last = s.end == text.eol(s.start);
                mark = Some((c.number_tint(line), last && c.removed_below(line)));
            }
            if let Some(seg) = seg {
                has_cursor = seg.with_cursor;
                number = seg.number;
                layout.set_offset(seg.skip);
                if seg.dollar {
                    layout.push_left_marker();
                }
                // Columns before this are slid off (or under the `$`).
                let visible = seg.skip + usize::from(seg.dollar);
                layout.push_spaces(seg.indent.saturating_sub(visible));
                // Enough characters to fill the row, with room for
                // combining marks.
                let line = text.line_of(seg.start);
                let s: String = text
                    .line_chars(line, seg.start - text.line_start(line))
                    .take((seg.end - seg.start).min(visible + width * 8 + 64))
                    .collect();
                let (mut pos, mut col) = (seg.start, seg.indent);
                for g in s.graphemes(true) {
                    if layout.is_full() {
                        break;
                    }
                    let n = g.chars().count();
                    let w = columns(g, col);
                    if col < visible {
                        // Slid off, or partly: blanks for the rest.
                        layout.push_spaces((col + w).saturating_sub(visible));
                    } else {
                        if seg.with_cursor && dot >= pos && dot < pos + n {
                            layout.mark_cursor();
                        }
                        let marked = empty_match == Some(pos);
                        layout.set_selected(
                            marked || dragged.is_some_and(|(a, b)| pos >= a && pos < b),
                        );
                        layout.set_scoped(
                            scope.is_some_and(|(a, b)| pos >= a && pos < b) || in_field(pos),
                        );
                        // Past those that end here, but not an empty one
                        // here, which shows on this character.
                        while found
                            .get(next_found)
                            .is_some_and(|&(s, e)| e < pos || (e == pos && s < e))
                        {
                            next_found += 1;
                        }
                        let in_found = found.get(next_found).is_some_and(|&(s, _)| s <= pos);
                        layout.set_found(in_found);
                        while replaced.get(next_replaced).is_some_and(|&(_, e)| e <= pos) {
                            next_replaced += 1;
                        }
                        let in_replaced =
                            replaced.get(next_replaced).is_some_and(|&(s, _)| s <= pos);
                        layout.set_replaced(in_replaced);
                        layout.set_kind(kind_at(&kinds, &mut next_kind, pos));
                        layout.set_tint(kind_at(&tints, &mut next_tint, pos));
                        layout.push_grapheme(g);
                    }
                    col += w;
                    pos += n;
                }
                // At the end of its line, a space for it; for the others
                // found there too.
                let at_eol = text.eol(seg.start) == seg.end;
                if empty_match == Some(seg.end) && at_eol {
                    layout.set_selected(true);
                    layout.push_spaces(1);
                    layout.set_selected(false);
                } else if at_eol && fields.iter().any(|&(a, z)| a == z && a == seg.end) {
                    layout.set_selected(false);
                    layout.set_kind(None);
                    layout.set_scoped(true);
                    layout.push_spaces(1);
                    layout.set_scoped(false);
                } else if at_eol && found.contains(&(seg.end, seg.end)) {
                    layout.set_selected(false);
                    layout.set_replaced(false);
                    layout.set_scoped(false);
                    layout.set_kind(None);
                    layout.set_found(true);
                    layout.push_spaces(1);
                    layout.set_found(false);
                }
            }
            if has_cursor {
                layout.mark_cursor();
            }
            if w == self.current
                && has_cursor
                && let Some(col) = layout.cursor
            {
                *cursor = Some((col + gutter, rows.len()));
            }
            let mut row = layout.into_row();
            if tinted.is_some() && seg.is_some_and(|s| Some(text.line_of(s.start)) == tinted) {
                row.band = Some((gutter as u16, width as u16));
            }
            if gutter > 0 {
                for span in &mut row.spans {
                    span.col += gutter as u16;
                }
                let (tint, under) = mark.unwrap_or_default();
                let marked = Style::LineNumberChange(tint, under);
                // A change mark covers the number, up to its last digit,
                // not the space after it (the user's, 2026-12-31).
                let digits = gutter - 1;
                if let Some(n) = number.filter(|_| numbered) {
                    let style = match tint.is_some() || under {
                        true => marked,
                        false => Style::LineNumber,
                    };
                    let spans = [
                        (0, format!("{n:>digits$}"), style),
                        (digits, " ".to_string(), Style::LineNumber),
                    ];
                    for (i, (col, text, style)) in spans.into_iter().enumerate() {
                        let col = col as u16;
                        row.spans.insert(i, Span { col, text, style });
                    }
                } else if !numbered && (tint.is_some() || under) {
                    // New: with no numbers, their column, on every row of
                    // the line, a space after it (the user's, 2026-12-31).
                    let text = " ".to_string();
                    row.spans.insert(
                        0,
                        Span {
                            col: 0,
                            text,
                            style: marked,
                        },
                    );
                } else if under {
                    let text = " ".repeat(digits);
                    let style = Style::LineNumberChange(None, true);
                    row.spans.insert(
                        0,
                        Span {
                            col: 0,
                            text,
                            style,
                        },
                    );
                }
            }
            rows.push(row);
        }
        // Where a diff's changes are, under the marker (the user's,
        // 2026-12-29).
        if marker.is_some() {
            for (row, (top, bottom)) in rows.iter_mut().zip(self.change_marks(w)) {
                crate::screen::mark_change(row, width - 1, top, bottom);
            }
        }
        if let Some((at, n)) = marker {
            for row in rows.iter_mut().skip(at).take(n) {
                crate::screen::mark_scroll(row, width - 1);
            }
        }
        if let Some(l) = self.find_layout(w) {
            for (row, over) in rows.iter_mut().zip(&l.rows) {
                crate::screen::lay_over(row, l.left, over, l.width);
            }
            if l.cursor.is_some() {
                *cursor = l.cursor;
            }
        }
        rows
    }

    /// The screen as it should look now.
    pub fn render(&self) -> Frame {
        let width = self.width as usize;
        let (mut rows, mut cursor) = self.render_windows();
        while rows.len() + 1 < self.height as usize {
            rows.push(Row::default());
        }
        match &self.prompt {
            // The find box is in its window (find.rs).
            Some(p) if p.purpose.is_find() => {
                // Too long for the screen: a `$` at its edge says there's
                // more, as a line's does (the user's).
                let mut hint = self.find_message();
                if hint.width() > width && width > 0 {
                    let mut cut = String::new();
                    for c in hint.chars() {
                        if cut.width() + c.to_string().width() >= width {
                            break;
                        }
                        cut.push(c);
                    }
                    hint = cut + "$";
                }
                rows.push(plain_row(&hint, width, Style::Message, false));
            }
            Some(p) => {
                let p = &*self.shown_prompt(p);
                let (line, before, start) = answer_line(p, width);
                let last = width.saturating_sub(1);
                let mut col = across(&before);
                // What's selected: all of it as the question starts with it,
                // or what the text's keys selected; where in the line it
                // starts and ends, once the line's start is cut.
                let (from, to) = p.selection().map_or((usize::MAX, usize::MAX), |(a, b)| {
                    let at = |i: usize| {
                        let typed: String = p.text[..i].iter().collect();
                        let at = p.label.len() + p.shown(&typed).len();
                        match start > 0 {
                            true => at.saturating_sub(start) + "…".len(),
                            false => at,
                        }
                    };
                    (at(a), at(b))
                });
                let line = if start > 0 {
                    col = 1 + across(&before[start..]);
                    format!("…{}", &line[start..])
                } else {
                    line
                };
                cursor = (col.min(last) as u16, self.height.saturating_sub(1));
                let (to, from) = (to.min(line.len()), from.min(line.len()));
                let (rest, after) = line.split_at(to);
                let (asked, selected) = rest.split_at(from.min(rest.len()));
                let parts = [
                    (asked, Style::Message),
                    (selected, Style::Selected),
                    (after, Style::Message),
                ];
                rows.push(row_of(&parts, width, None));
            }
            None if self.mode == Mode::Calc => {
                let line = self.calc_display();
                cursor = (
                    (line.width()).min(width.saturating_sub(1)) as u16,
                    self.height.saturating_sub(1),
                );
                rows.push(plain_row(&line, width, Style::Message, false));
            }
            None => rows.push(plain_row(&self.message, width, Style::Message, false)),
        }
        rows.truncate(self.height as usize);
        self.draw_menu(&mut rows, &mut cursor);
        Frame {
            width: self.width,
            height: self.height,
            rows,
            cursor,
            cursor_shape: self.cursor_shape(),
        }
    }

    /// What each row of a window shows. In insert mode the rest of the
    /// cursor's line is shown on the row below, starting at the cursor's
    /// column, as the original did by inserting a line break and
    /// indentation while you typed (`INSERT.RAT:31-48`). Here only the
    /// screen changes, never the text.
    pub(crate) fn segments(&self, w: WindowId) -> Vec<Option<crate::mouse::Segment>> {
        use crate::mouse::Segment;
        let win = &self.windows[w];
        let b = win.buffer;
        let buffer = &self.buffers[b];
        let text = &buffer.text;
        let dot = buffer.pos(win.dot);
        let dot_line = text.line_of(dot);
        let current = w == self.current;
        let split = current && self.bindings.settings(self.edit_mode()).split;
        let v = self.view(w);
        let width = v.columns;
        let top = buffer.pos(win.top);
        let seg = |start, end, indent, with_cursor, number| Segment {
            start,
            end,
            indent,
            with_cursor,
            skip: 0,
            dollar: false,
            number,
        };
        let mut segments = Vec::with_capacity(win.height + 1);
        let mut line = text.line_of(top);
        while segments.len() < win.height {
            if line >= text.line_count()
                || matches!(
                    buffer.load_state,
                    LoadState::Reading | LoadState::Unread { .. }
                )
            {
                segments.push(None);
                line += 1;
                continue;
            }
            let number = Some(line + 1);
            let start = text.line_start(line);
            let end = text.eol(start);
            if buffer.wrap {
                // The rows of the line; in insert mode the text before the
                // cursor, then the rest from the cursor's column.
                let rows = if split && line == dot_line {
                    let room = width - 1;
                    let hang = self.line_rows(v, line).get(1).map_or(0, |r| r.indent);
                    let before = crate::rows::wrap(text, start, dot, 0, hang, room);
                    let &(s, _, indent) = before.last().expect("a row");
                    let col = crate::rows::advance(text, s, dot, indent);
                    let n = before.len();
                    let mut rows: Vec<Segment> = before
                        .into_iter()
                        .enumerate()
                        .map(|(i, (s, e, ind))| seg(s, e, ind, i + 1 == n, None))
                        .collect();
                    rows.extend(
                        crate::rows::wrap(text, dot, end, col, hang, room)
                            .into_iter()
                            .map(|(s, e, ind)| seg(s, e, ind, false, None)),
                    );
                    rows
                } else {
                    self.line_rows(v, line)
                        .iter()
                        .map(|r| {
                            seg(
                                r.start,
                                r.end,
                                r.indent,
                                line == dot_line && r.holds(dot),
                                None,
                            )
                        })
                        .collect()
                };
                for (i, mut r) in rows.into_iter().enumerate() {
                    // Rows of the top line above the window's top.
                    if r.start < top {
                        continue;
                    }
                    // The number on the line's first row only (in insert
                    // mode at its start, the rest starts there too).
                    r.number = (i == 0).then_some(line + 1);
                    segments.push(Some(r));
                }
            } else if current && line == dot_line {
                // The cursor's line slides to keep the cursor in view.
                let col = column::column_of(text, dot);
                let end_col = column::column_of(text, end);
                let skip = line_skip(win.hscroll, win.slide, col, end_col, width);
                let mut first = seg(start, if split { dot } else { end }, 0, true, number);
                first.skip = skip;
                first.dollar = skip > 0;
                segments.push(Some(first));
                if split {
                    let mut rest = seg(dot, end, col, false, None);
                    rest.skip = skip;
                    segments.push(Some(rest));
                }
            } else {
                // New: scrolled sideways with the window.
                let mut s = seg(start, end, 0, line == dot_line, number);
                s.skip = win.hscroll;
                s.dollar = win.hscroll > 0 && end > start;
                segments.push(Some(s));
            }
            line += 1;
        }
        // The find box takes rows of its own where it would hide text: as
        // few as leave none under it.
        let covered = |s: &Option<Segment>| {
            let Some(s) = s else {
                return false;
            };
            let long = s.end - s.start > s.skip + 4 * win.width;
            let end = match long {
                true => usize::MAX / 2,
                false => crate::rows::advance(text, s.start, s.end, s.indent),
            };
            let reach = self.window_gutter(w) + end.saturating_sub(s.skip) + usize::from(s.dollar);
            self.find_covers(w, reach)
        };
        let box_rows = self.find_rows(w);
        let pushed = (0..=box_rows)
            .find(|&n| !segments.iter().take(box_rows - n).any(covered))
            .unwrap_or(box_rows);
        for _ in 0..pushed {
            segments.insert(0, None);
        }
        segments.truncate(win.height);
        segments
    }

    /// The kinds of a buffer's text between `start` and `end`, as sorted
    /// ranges that don't overlap: the styles stored with it (text Zilch
    /// makes), else its highlighter's.
    pub(crate) fn kinds_in(
        &self,
        b: BufferId,
        start: usize,
        end: usize,
    ) -> Vec<(Range<usize>, Kind)> {
        let buffer = &self.buffers[b];
        if buffer.styles.is_empty()
            && let Some(h) = &buffer.highlighter
        {
            return h.borrow_mut().kinds(&buffer.text, start..end);
        }
        let styles = &buffer.styles;
        let first = styles.partition_point(|(r, _)| r.end <= start);
        styles[first..]
            .iter()
            .take_while(|(r, _)| r.start < end)
            .cloned()
            .collect()
    }

    /// The terminal's cursor: as the map says, except in a prompt, query
    /// replace or the calculator.
    pub fn cursor_shape(&self) -> CursorShape {
        self.bindings.settings(self.mode).cursor
    }

    /// The mode for editing text: under a prompt, the mode it returns to.
    fn edit_mode(&self) -> Mode {
        self.prompt.as_ref().map_or(self.mode, |p| p.return_mode)
    }

    /// A window's mode line. New: its buffer's map's indicator (`R`) is
    /// shown in every window, as each buffer has its own map.
    /// Whether a buffer's mode lines have a button: its map binds a click
    /// on it.
    pub(crate) fn has_button(&self, b: BufferId, area: Area) -> bool {
        let click = Key::Named(Named::Mouse(area, Gesture::Click));
        let map = self.map_of(b);
        self.bindings.lookup(map, &[click]) != Lookup::Unbound
    }

    fn mode_line(&self, w: WindowId, width: usize) -> Row {
        let current = self.row_of(self.current) == w;
        let looks = |lit: bool| match lit {
            true => (
                Style::ModeLine,
                Style::ModeLineButton,
                Style::ModeLineButtonOff,
            ),
            false => (
                Style::OtherModeLine,
                Style::OtherModeLineButton,
                Style::OtherModeLineButtonOff,
            ),
        };
        let style = looks(current).0;
        let parts = self.mode_line_layout(w, width);
        // The columns with nothing on them, for the marks of panes.
        let free: Vec<bool> = parts
            .iter()
            .flat_map(|(text, area, _)| {
                let blank = |c: char| area.is_none() && c == ' ';
                text.chars().flat_map(move |c| {
                    std::iter::repeat_n(
                        blank(c),
                        unicode_width::UnicodeWidthChar::width(c).unwrap_or(0),
                    )
                })
            })
            .collect();
        let free = |from: usize, to: usize| (from..to).all(|c| free.get(c) == Some(&true));
        // New: with panes, each pane's part in the current window's colour
        // if it's the current pane, else the others'; the window's buttons,
        // at the end, as the window is.
        let several = self.panes_of(w).len() > 1;
        // The window's buttons are the window's; the gaps before and
        // between them, the pane's they're over. A `│` or `×` is its pane's,
        // lit only if it's current, the rightmost's at the end too.
        let window_button = |t: &Part| match t.1 {
            Some(Area::Readonly | Area::Modified | Area::Name | Area::SplitPane | Area::Close)
            | None => false,
            Some(_) => true,
        };
        let parts: Vec<_> = parts
            .iter()
            .map(|part| {
                let (text, area, p) = part;
                let pane_part = !window_button(part);
                let lit = current && (!several || !pane_part || *p == self.current);
                let (plain, button, off) = looks(lit);
                let style = match area {
                    None => plain,
                    Some(Area::Name) => match self.names_are_buttons(*p) {
                        true => button,
                        false => plain,
                    },
                    Some(area) if self.button_works(*p, *area) => button,
                    Some(_) => off,
                };
                (text.as_str(), style)
            })
            .collect();
        let mut row = row_of(&parts, width, Some(style));
        // A `┴` where each divider meets it, lit beside the current pane, as
        // the divider is.
        let panes = self.panes_of(w);
        let mut x = 0;
        for (n, &p) in panes.iter().enumerate() {
            let right = x + self.windows[p].width;
            if n + 1 < panes.len() && free(right, right + 1) {
                let lit = current && (p == self.current || panes[n + 1] == self.current);
                let style = match lit {
                    true => Style::CurrentDivider,
                    false => Style::Divider,
                };
                let piece = plain_row("┴", 1, style, false);
                crate::screen::lay_over(&mut row, right, &piece, 1);
            }
            x = right + 1;
        }
        row
    }

    /// Whether window `w` can close: there's another, or a page to go to,
    /// or it shows help or the buffer list.
    pub(crate) fn window_closes(&self, w: WindowId) -> bool {
        let w = self.row_of(w);
        self.window_order.len() > 1
            || self.closes_special(w)
            || self.page_after_deleting().is_some()
    }

    /// Whether a button on `w`'s mode line has anything to do: with one
    /// window there are no others to size it with, and it can't be closed,
    /// unless it's the buffer list or help, or there's another page; and one
    /// too low can't be split. The `R` is bright if it's in a readonly map, or
    /// shows another's mark.
    fn button_works(&self, pane: WindowId, area: Area) -> bool {
        let w = self.row_of(pane);
        let several = self.window_order.len() > 1;
        match area {
            // A squashed one is opened first.
            Area::Split => self.new_windows_fit(w) > 0,
            // The pane's own, or the rightmost's at the end.
            Area::SplitPane => self.pane_splits(pane),
            Area::Equalize | Area::Maximise => several,
            // A pane's own.
            // Not on help, the buffer list or a preview, which can't be
            // made writable.
            Area::Readonly => {
                let b = self.windows[pane].buffer;
                let map = self.bindings.settings(self.map_of(b));
                (map.nowrite || !map.indicator.is_empty()) && self.buffers[b].preview.is_none()
            }
            Area::Modified => self.buffers[self.windows[pane].buffer].is_modified(),
            Area::Close => self.panes_of(w).len() > 1 || self.window_closes(w),
            _ => true,
        }
    }

    /// A window's mode line in parts, those that are buttons with which, and
    /// the pane each is over. Each pane's part (new: each, with panes) has
    /// an `R` for readonly and a `*` for changed, bright when it's changed,
    /// side by side so the name stays put, then the buffer's name (`Preview`
    /// for a preview beside its file); the window's buttons are at the end:
    /// `≡`, `—`, `│`, `=`, `+` (or `-`) and `×`. Each button is a block of
    /// three columns, the symbol in the middle, after a gap.
    pub(crate) fn mode_line_layout(&self, w: WindowId, width: usize) -> Vec<Part> {
        self.mode_line_parts(w, width).0
    }

    /// The same, and where each pane's sideways marker can go (marker.rs):
    /// the pane, the column its stretch starts at and how long it is.
    pub(crate) fn mode_line_parts(
        &self,
        w: WindowId,
        width: usize,
    ) -> (Vec<Part>, Vec<(WindowId, usize, usize)>) {
        let lead = self.row_of(w);
        let panes = self.panes_of(lead);
        // The window's buttons are its current pane's map's.
        let b = self.windows[self.current_pane_of(lead)].buffer;
        // ≡ opens the menu; │ splits the pane (new), — the window; = makes
        // them all the same size; + fits the window, - puts the sizes back
        // (`toggle_fill_window`): plain characters, as terminals draw some
        // symbols two columns wide.
        let fit = if self.would_restore(lead) { '-' } else { '+' };
        let all: Vec<_> = [
            ('≡', Area::Menu),
            ('│', Area::SplitPane),
            ('—', Area::Split),
            ('=', Area::Equalize),
            (fit, Area::Maximise),
            ('×', Area::Close),
        ]
        .into_iter()
        .filter(|&(_, area)| self.has_button(b, area))
        .collect();
        let mut most = all.clone();
        most.retain(|(_, area)| *area != Area::SplitPane);
        let mut few = most.clone();
        few.retain(|(_, area)| !matches!(area, Area::Split | Area::Equalize));
        // Where each pane is.
        let mut places = Vec::new();
        let mut x = 0;
        for &p in &panes {
            let right = (x + self.windows[p].width).min(width);
            places.push((p, x, right));
            x = right + 1;
        }
        // Everything, if there's room for all of the name; else without │;
        // else without — and = too, cutting it; else without the R and *
        // buttons either.
        let choices = [
            (true, &all, usize::MAX),
            (true, &most, usize::MAX),
            (true, &few, 8),
            (false, &few, 1),
        ];
        // With panes, as if the current one had the whole line, so they
        // stay put: a pane under them has its name cut.
        let chosen = choices.into_iter().find(|&(buttons, ends, least)| {
            let end = width.saturating_sub(ends.len() * 4);
            let p = match places.len() {
                1 => lead,
                _ => self.current_pane_of(lead),
            };
            let name = self.pane_name(p, panes.len());
            let least = least.min(name.width());
            let head: usize = self
                .pane_head(p, buttons, "")
                .iter()
                .map(|t| t.0.width())
                .sum();
            // And a column between it and the buttons.
            let sides = 2 * usize::from(self.names_are_buttons(p));
            end > head + least + sides
        });
        let Some((buttons, ends, _)) = chosen else {
            let name = self.pane_name(lead, panes.len());
            return (vec![(cut(&name, width), None, lead)], Vec::new());
        };
        let end = width - ends.len() * 4;
        // The window's `│` and `×` are its rightmost pane's, and the others
        // have their own, if there's room, at their right ends.
        let rightmost = self.rightmost_pane(lead);
        let own: Vec<(char, Area)> = all
            .iter()
            .filter(|(_, area)| matches!(area, Area::SplitPane | Area::Close))
            .copied()
            .collect();
        let mut parts: Vec<Part> = Vec::new();
        let mut tracks = Vec::new();
        for (n, &(p, x, right)) in places.iter().enumerate() {
            if x >= end {
                break;
            }
            let room = right.min(end) - x;
            let used = |head: &[Part]| head.iter().map(|t| t.0.width()).sum::<usize>();
            // In a narrow pane, the current one's `R`, with the mode's
            // letter, first; then a little of the name (a pane can show a
            // buffer of its own), then its own `×`, then its `│`, then the
            // `R` and `*` (the user's, 2026-12-28: they went first, and the
            // `│` and `×` with the name).
            let full = self.pane_name(p, panes.len());
            let some = cut(&full, full.width().min(4));
            let letter = buttons && p == self.current;
            let least = used(&self.pane_head_with(p, letter, false, &some));
            let own: &[(char, Area)] = match buttons && p != rightmost {
                true if room >= least + own.len() * 4 => &own,
                true if room >= least + 4 => {
                    let close = own.iter().position(|(_, area)| *area == Area::Close);
                    close.map_or(&[], |i| &own[i..=i])
                }
                _ => &[],
            };
            let room = room - own.len() * 4;
            let star = buttons && used(&self.pane_head(p, true, &some)) <= room;
            let r = star || letter && used(&self.pane_head_with(p, true, false, "")) <= room;
            let head_with = |name: &str| self.pane_head_with(p, r, star, name);
            let mut head = head_with("");
            // As much of the name as fits, or of the head.
            while used(&head) > room && !head.is_empty() {
                head.remove(0);
            }
            let mut fits = room - used(&head);
            head = head_with(&cut(&full, fits));
            // Less of the name for a `*` after it.
            while used(&head) > room && fits > 0 {
                fits -= 1;
                head = head_with(&cut(&full, fits));
            }
            while used(&head) > room && !head.is_empty() {
                head.remove(0);
            }
            // New: the encoding only if it isn't plain UTF-8, to stand out;
            // and if there's room.
            let buffer = &self.buffers[self.windows[p].buffer];
            let format = match buffer.format.is_plain() {
                true => String::new(),
                false => buffer.format.describe() + " ",
            };
            let left = room - used(&head);
            let format = if format.width() < left {
                format
            } else {
                String::new()
            };
            let mut gap = left - format.width();
            parts.extend(head);
            // A diff from a commit: its message, as much as fits, a column
            // from the name, and one from what's after.
            if let Some(message) = self.commit_message(p)
                && gap >= 6
            {
                // A name that's a button has a space each side already.
                let lead = match self.names_are_buttons(p) {
                    true => "",
                    false => " ",
                };
                let room = gap - 1 - lead.len();
                let shown = match message.width() > room {
                    true => format!("{}…", cut(message, room - 1)),
                    false => message.to_string(),
                };
                gap -= lead.len() + shown.width();
                parts.push((format!("{lead}{shown}"), None, p));
            }
            // New: the sideways marker, in the gap, a column from the name
            // and the encoding (marker.rs).
            let from = 1 + parts.iter().map(|t| t.0.width()).sum::<usize>();
            let track = gap.saturating_sub(1 + usize::from(!format.is_empty()));
            match self.side_marker(p, track) {
                Some(at) => {
                    let after = gap - 1 - at - crate::marker::SIDE_COLUMNS;
                    let marker = " ".repeat(crate::marker::SIDE_COLUMNS);
                    tracks.push((p, from, track));
                    parts.push((" ".repeat(1 + at), None, p));
                    parts.push((marker, Some(Area::SideMarker), p));
                    parts.push((" ".repeat(after) + &format, None, p));
                }
                None => parts.push((" ".repeat(gap) + &format, None, p)),
            }
            for &(c, area) in own {
                parts.push((" ".into(), None, p));
                parts.push((format!(" {c} "), Some(area), p));
            }
            // Its divider, where the `┴` goes.
            if n + 1 < places.len() && right < end {
                parts.push((" ".into(), None, p));
            }
        }
        let filled: usize = parts.iter().map(|t| t.0.width()).sum();
        if filled < end {
            let last = places.last().map_or(lead, |&(p, _, _)| p);
            parts.push((" ".repeat(end - filled), None, last));
        }
        // The gaps by them over the last pane, as the rest of its part is.
        let under = places
            .iter()
            .rev()
            .find(|&&(_, x, _)| x < end)
            .map_or(lead, |&(p, _, _)| p);
        for &(c, area) in ends {
            let owner = match area {
                Area::SplitPane | Area::Close => rightmost,
                _ => lead,
            };
            parts.push((" ".into(), None, under));
            parts.push((format!(" {c} "), Some(area), owner));
        }
        (parts, tracks)
    }

    /// A window's rightmost pane not squashed to nothing, whose the `│` and
    /// `×` at the end of its mode line are.
    fn rightmost_pane(&self, w: WindowId) -> WindowId {
        let panes = self.panes_of(w);
        let open = panes.iter().rev().find(|&&p| self.windows[p].width > 0);
        open.or(panes.last()).copied().unwrap_or(w)
    }

    /// Whether a pane's name on the mode line is a button: its map binds a
    /// click on it.
    pub(crate) fn names_are_buttons(&self, p: WindowId) -> bool {
        self.has_button(self.windows[p].buffer, Area::Name)
    }

    /// What a pane's part of the mode line calls it: its buffer's name, or
    /// `Preview` for a preview beside other panes, and for a diff what it's
    /// with, `Diff with b.txt` (`Diff` alone said nothing of it; the
    /// user's, 2026-12-29).
    /// New: a diff from a commit's message, for the mode line after its
    /// name, which is its hash (the user's, 2027-01-01: so a double-click
    /// on the name is the name's).
    fn commit_message(&self, p: WindowId) -> Option<&str> {
        let buffer = &self.buffers[self.windows[p].buffer];
        match buffer.preview.as_ref()?.compared_with()? {
            crate::preview::With::From(from) => Some(&from.of.subject),
            _ => None,
        }
    }

    fn pane_name(&self, p: WindowId, panes: usize) -> String {
        let buffer = &self.buffers[self.windows[p].buffer];
        match &buffer.preview {
            Some(d) if d.is_diff() && panes > 1 => {
                let flipped = match Self::preview_flipped(d) {
                    true => ", swapped",
                    false => "",
                };
                // From a commit, picked from `bdg`'s menu.
                let with = match d.compared_with() {
                    Some(crate::preview::With::From(_)) => "from",
                    _ => "with",
                };
                format!("Diff {with} {}{flipped}", self.diff_name(d))
            }
            Some(_) if panes > 1 => "Preview".into(),
            _ => buffer.name.clone(),
        }
    }

    /// A pane's part of the mode line before the gap: the `R` and `*`
    /// buttons (if `buttons`), its map's mark, and `name`.
    fn pane_head(&self, p: WindowId, buttons: bool, name: &str) -> Vec<Part> {
        self.pane_head_with(p, buttons, buttons, name)
    }

    /// The same, with the `R` button (`r`, the mode's letter on it) and the
    /// `*` one (`star`) chosen apart.
    fn pane_head_with(&self, p: WindowId, r: bool, star: bool, name: &str) -> Vec<Part> {
        let buttons = r || star;
        let b = self.windows[p].buffer;
        let buffer = &self.buffers[b];
        let map = self.bindings.settings(self.map_of(b));
        let button = |c: char, area| (format!(" {c} "), Some(area), p);
        // The map's mark, in the place of the R button or on it.
        let mark = map.indicator.as_str();
        let short = (mark.width() == 1).then(|| mark.chars().next()).flatten();
        let r = r && self.has_button(b, Area::Readonly);
        // A preview can't be changed.
        let star = star && self.has_button(b, Area::Modified) && buffer.preview.is_none();
        let mut parts = Vec::new();
        let mut text = String::new();
        if r {
            parts.push(button(short.unwrap_or('R'), Area::Readonly));
            text.push(' ');
        }
        if star {
            parts.push((text, None, p));
            parts.push(button('*', Area::Modified));
            text = " ".into();
        }
        // Too narrow for the buttons, a short mark goes with them, for the
        // name (default's `C` and `I`).
        if !mark.is_empty() && !(r && short.is_some()) && (buttons || short.is_none()) {
            // Where there's no button, a short mark is where it would be.
            let gap = if r || star || short.is_none() {
                ""
            } else {
                " "
            };
            text = format!("{text}{gap}{mark}{gap} ");
        }
        let mut name = name.to_string();
        if !name.is_empty() {
            if !star && buffer.is_modified() {
                name.push_str(" *");
            }
            // The same width in every window, so it stays put.
            if self.names_are_buttons(p) {
                name = format!(" {name} ");
            }
        }
        parts.push((text, None, p));
        parts.push((name, Some(Area::Name), p));
        parts.retain(|t| !t.0.is_empty());
        parts
    }

    // ---- For tests and front ends -----------------------------------------

    /// The current buffer's text.
    pub fn current_text(&self) -> String {
        self.text().to_string()
    }

    /// The cursor position in the current buffer, in characters.
    pub fn cursor_position(&self) -> usize {
        self.dot()
    }
}

/// A part of a mode line: its text, the button it is if it's one, and the
/// pane it's over.
pub(crate) type Part = (String, Option<Area>, WindowId);

/// Text cut to at most `width` columns.
fn cut(text: &str, width: usize) -> String {
    let mut out = String::new();
    for g in unicode_segmentation::UnicodeSegmentation::graphemes(text, true) {
        if out.width() + g.width() > width {
            break;
        }
        out.push_str(g);
    }
    out
}

/// Commands that keep the column for `u` and `i` (the original resets
/// `hugcol` after any other command, `KEY1.BND:72-76`).
const KEEPS_HUG_COLUMN: &[&str] = &[
    "next_line_and_hug_column",
    "previous_line_and_hug_column",
    "next_screen",
    "previous_screen",
    "repeat_count",
    "start_remembering",
    "stop_remembering",
];

/// What a folder has in it, or why it can't be read; None while it's being
/// read.
pub(crate) type Listing = Option<Result<Vec<FolderEntry>, IoError>>;

enum Outcome {
    Read(Result<Vec<u8>, IoError>),
    Commit(Result<String, IoError>),
    Back(Result<Option<usize>, IoError>),
    Log(Result<Vec<crate::requests::GitLogEntry>, IoError>),
    Written(Result<(), IoError>),
    Listed(Result<Vec<FolderEntry>, IoError>),
    Clipboard(Option<String>),
}

/// How far a line slid `old` columns left slides to show column `col` in
/// `width` columns: not at all while `col` is shown, else by half a row at
/// a time until it is. Shown are the columns up to the last but one (the
/// last is for the `$`), and when slid, after the `$` at the left.
///
/// However far the line the cursor came from was slid, one that fits, `end`
/// being the column after its last character, isn't slid at all, nor any
/// other further than it takes to show its end.
/// New: the columns the cursor's line is slid, with the window scrolled
/// `hscroll` sideways: as the other lines while the cursor shows there,
/// else slid on its own from `old` to show it.
pub(crate) fn line_skip(hscroll: usize, old: usize, col: usize, end: usize, width: usize) -> usize {
    let room = width.saturating_sub(2).max(1);
    let shows = (hscroll == 0 || col > hscroll) && col <= hscroll + room;
    match shows {
        true => hscroll,
        false => slide(old, col, end, width),
    }
}

pub(crate) fn slide(old: usize, col: usize, end: usize, width: usize) -> usize {
    if end < width {
        return 0;
    }
    let room = width.saturating_sub(2).max(1);
    let half = (room / 2).max(1);
    let old = old.min(end.saturating_sub(room).div_ceil(half) * half);
    if old > 0 && col <= old {
        // Off the left.
        return old.saturating_sub((old + 1 - col).div_ceil(half) * half);
    }
    if col > old + room {
        // Off the right.
        return old + (col - old - room).div_ceil(half) * half;
    }
    old
}

/// The kind of the character at `pos`, from sorted ranges, moving `next`
/// on as positions increase. (The insert-mode split line goes back to an
/// earlier position, so then it starts again.)
fn kind_at<T: Copy>(kinds: &[(Range<usize>, T)], next: &mut usize, pos: usize) -> Option<T> {
    if kinds.get(*next).is_some_and(|(r, _)| r.start > pos) {
        *next = kinds.partition_point(|(r, _)| r.end <= pos);
    }
    while kinds.get(*next).is_some_and(|(r, _)| r.end <= pos) {
        *next += 1;
    }
    kinds
        .get(*next)
        .filter(|(r, _)| r.start <= pos)
        .map(|&(_, k)| k)
}

/// Commands a run of which is one undo step.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Run {
    /// Typing, a word at a time, from a Return (which begins a run) to the
    /// next.
    Typing,
    Backspace,
    Delete,
}

/// How wide text is on the screen, a column at the least for each
/// character.
fn across(s: &str) -> usize {
    s.graphemes(true)
        .fold(0, |col, g| col + columns(g, col).max(1))
}

/// A question and its answer on the message line: the line, the part of it
/// before the cursor, and where it starts showing, a byte in it, if it's
/// too long for the screen (then a `…` goes before). Its end shows if the
/// cursor's there, or else what's before the cursor (new).
fn answer_line(p: &Prompt, width: usize) -> (String, String, usize) {
    let before: String = p.text[..p.cursor.min(p.text.len())].iter().collect();
    let before = format!("{}{}", p.label, p.shown(&before));
    let typed: String = p.text.iter().collect();
    let line = format!("{}{}", p.label, p.shown(&typed));
    let last = width.saturating_sub(1);
    let start_of = |s: &str| {
        let mut starts = s.grapheme_indices(true).map(|(i, _)| i);
        starts.find(|&i| across(&s[i..]) < last).unwrap_or(s.len())
    };
    let start = if across(&line) <= last {
        0
    } else if start_of(&line) <= before.len() {
        start_of(&line)
    } else if across(&before) <= last {
        0
    } else {
        start_of(&before)
    };
    (line, before, start)
}

/// New: the place in the answer a click at column `col` of the message line
/// is nearest, of those shown: the last before it.
pub(crate) fn answer_place(p: &Prompt, width: usize, col: usize) -> usize {
    let (line, _, start) = answer_line(p, width);
    let mut place = None;
    for i in 0..=p.text.len() {
        let typed: String = p.text[..i].iter().collect();
        let at = (p.label.len() + p.shown(&typed).len()).min(line.len());
        if at < start {
            continue;
        }
        let shown = match start > 0 {
            true => 1 + across(&line[start..at]),
            false => across(&line[..at]),
        };
        if shown > col && place.is_some() {
            break;
        }
        place = Some(i);
        if shown >= col {
            break;
        }
    }
    place.unwrap_or(0)
}

fn run_of(action: &Action) -> Option<Run> {
    let Action::Command(name) = action else {
        return None;
    };
    match name.as_str() {
        // A template too, or what `\` types with none (the user's,
        // 2026-12-31: `\` in insert mode, as the original).
        "in_self_insert" | "type_closing_bracket" | "newline_and_indent" | "get_mapping" => {
            Some(Run::Typing)
        }
        // From control mode too, where they enter insert mode.
        "delete_previous_character" | "delete_and_enter_insert_mode" => Some(Run::Backspace),
        "delete_next_character" | "delete_next_character_and_enter_insert_mode" => {
            Some(Run::Delete)
        }
        _ => None,
    }
}

fn is_return(action: &Action) -> bool {
    matches!(action, Action::Command(name) if name == "newline_and_indent")
}
