//! `zilch`: the terminal front end (architecture-plan.md section 4).

mod checkpoint;
mod clipboard;
mod files;
mod input;
mod keytest;
#[cfg(unix)]
mod log_shell;
mod save;
mod scheme;
mod session;
mod shell;
mod stdin;

use crossterm::event::{
    self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
    Event, KeyboardEnhancementFlags, MouseButton, MouseEventKind, PopKeyboardEnhancementFlags,
    PushKeyboardEnhancementFlags,
};
use crossterm::style::{
    Attribute, Color, ContentStyle, Print, PrintStyledContent, SetAttribute, Stylize,
};
use crossterm::terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{cursor, execute, queue};
use std::io::{self, Write};
use std::path::Path;
use std::time::{Duration, Instant};
use zilch_core::{
    Button, CursorShape, Editor, FileStamp, FolderEntry, Frame, IoError, IoErrorKind, Kind, Mouse,
    MouseKind, Request, Response, Row, Style, Tint,
};

const USAGE: &str = "usage: zilch [OPTIONS] [FILE,FILE,... ...]

FILE,FILE,... share a page, a window each (files that don't fit go on the
next page: see --window-lines). Each word starts a new page, so zilch *
puts each file on a page of its own: PAGE_KEYS go through them. Files are
read when their page is first shown. Folders are skipped.

In zilch keys*,x.x the first file that matches shares its page with x.x, and
the others have pages of their own. Spaces after a comma don't matter, but
put it right after the *, or the shell expands that first, and x.x goes with
the last match. Some shells (zsh) need quotes: 'keys*,x.x'.

With no files, Zilch restores the session saved when it last exited in
this folder (in .USERNAME.zil).

COMMAND | zilch shows what COMMAND writes, as it arrives, in readonly mode.
A FILE of - is the same, to open other files with it.

Options:
  --bindings NAME
        The key bindings: the built-in set, default, or a bindings file
        of your own (see bindings/README.md).

        DEFAULT_BINDINGS

  --cross-lines
  --no-cross-lines
        Whether deleting and word moves go on past line ends, or stop at
        them.

        DEFAULT_CROSS_LINES

  --readonly
  --no-readonly
        Whether files that exist start in readonly mode. New files never
        do, and a session's keep the mode they were left in.

        DEFAULT_READONLY

  --initial-edit-mode MODE
        The mode files and buffers start in, one of the bindings' (control
        or insert in default), and that leaving readonly mode goes to for a
        file that started readonly; others go back to the mode they came
        from. readonly leaves no way out of it.

        DEFAULT_INITIAL_EDIT_MODE

  --window-lines N
        Give each window at least N lines when several files share a page,
        here or opened together in Zilch; those that don't fit go on new
        pages. Windows can be made smaller afterwards.

        DEFAULT_WINDOW_LINES

  --session FILE
  --no-session
        Restore and save the session in FILE, or don't restore or save one.

        DEFAULT_SESSION

  --mouse
  --no-mouse
        Whether Zilch takes the mouse, or leaves it to the terminal. (With
        the mouse, hold Shift to select text the terminal's way.)

        DEFAULT_MOUSE

  --popup-menu
  --no-popup-menu
        Whether command menus pop up by themselves, at once after a key such
        as Alt+Z, in bindings that have them (default), or open only when
        asked for (eg. ≡).

        DEFAULT_POPUP_MENU

  --ogz-keys
  --no-ogz-keys
        Whether most of the original Zilch's control-mode keys that default
        dropped are on, such as j and k, / and \\, where default leaves the
        key free. Alt+Z o z turns them on or off, and a session restored
        keeps what it was left with, whatever this says.

        DEFAULT_OGZ_KEYS

  --truecolor
  --no-truecolor
        Whether to show every colour, not only the 256, for a terminal that
        can but doesn't say so (COLORTERM=truecolor says so). Alt+Z o t turns
        it on or off, and a session restored keeps what that chose.

        DEFAULT_TRUECOLOR

  --macros FILE
        The keyboard macro file for xw, xg and start-up.

        DEFAULT_MACROS

  --init FILE
        Run the keys in FILE at start-up, written as in a bindings file: ^M
        for Return, \\40 for a space, # for comments.

        DEFAULT_INIT

  --recover
        Open files from their checkpoints (.~FILE), left by a session that
        ended without saving.

  --test-keys FILE
        Ask for each key in turn, those the bindings use first, to find
        which ones this terminal and system pass on, keeping the results in
        FILE. With the same FILE again, it goes on from there.

  --update-key-report FILE...
        Write key test results again for the bindings as they are now: for
        each key they use that didn't work there, the keys that do what it
        does, and what's left with none. The results stay as they were.

  --defaults OPTIONS
        Save OPTIONS as the defaults, then exit; alone, clear them. Zilch
        reads them before the options given, so those override them.

  -h, --help
        Show this. For the keys, start Zilch and press HELP_KEYS.

  -V, --version
        Show the version.

Languages and their templates come from mapping files: built in, and any
~/.config/zilch/maps/*.map (see maps/README.md). The characters insert-mode
\\? offers are built in, with any in ~/.config/zilch/characters.md (see
bindings/characters.md).";

struct Options {
    /// Show the help instead of starting.
    help: bool,
    files: Vec<String>,
    bindings: Option<String>,
    cross_lines: bool,
    recover: bool,
    /// The session file; `None` with `--no-session`.
    session: Option<std::path::PathBuf>,
    /// Clicks, drags and the wheel (`--no-mouse` turns them off).
    mouse: bool,
    /// Whether menus pop up (`--popup-menu`, `--no-popup-menu`).
    menus: bool,
    /// The original Zilch's keys (`--ogz-keys`), where a session doesn't
    /// say.
    ogz_keys: bool,
    /// Every colour (`--truecolor`), where a session doesn't say.
    truecolor: bool,
    /// The macro file for `xw`, `xg` and start-up.
    macros: Option<std::path::PathBuf>,
    /// Keys to run at start-up.
    init: Option<String>,
    /// Test which keys arrive instead of starting, with the results here.
    test_keys: Option<std::path::PathBuf>,
    /// `--update-key-report`: the files are key test reports to update.
    update_key_reports: bool,
    /// Files that exist start in readonly mode (`--readonly`).
    readonly: bool,
    /// The mode buffers start in (`--initial-edit-mode`), by name.
    initial_edit_mode: Option<String>,
    /// The fewest lines a window gets when several files share a page.
    window_lines: usize,
    /// The options given that `--defaults` can save, each with its value.
    saveable: Vec<(String, Option<String>)>,
}

/// `--option=value` as `--option value`, before any `--`.
fn split_equals(words: Vec<String>) -> Vec<String> {
    let mut files = false;
    let mut out = Vec::new();
    for w in words {
        files |= w == "--";
        match w.split_once('=') {
            Some((name, value)) if !files && name.starts_with("--") => {
                out.extend([name.to_string(), value.to_string()]);
            }
            _ => out.push(w),
        }
    }
    out
}

/// The options and files in `words`: the saved defaults, then the command
/// line's, so those given override those saved.
fn parse_args(words: Vec<String>) -> Result<Options, String> {
    let words = split_equals(words);
    let mut files = Vec::new();
    let mut bindings = None;
    let mut cross_lines = true;
    let mut recover = false;
    let mut session = Some(session::default_path());
    let mut macros = config_dir().map(|d| d.join("macros.json"));
    let mut init = None;
    let mut test_keys = None;
    let mut update_key_reports = false;
    let mut mouse = true;
    let mut menus = true;
    let mut ogz_keys = false;
    let mut truecolor = false;
    let mut readonly = false;
    let mut initial_edit_mode = None;
    let mut window_lines = zilch_core::windows::WINDOW_LINES;
    let mut help = false;
    let mut saveable = Vec::new();
    let mut args = words.into_iter();
    while let Some(a) = args.next() {
        let mut value = |what: &str| args.next().ok_or(format!("{a} needs {what}"));
        let given = match a.as_str() {
            // Shown once the bindings are known, as --bindings can follow.
            "-h" | "--help" => {
                help = true;
                None
            }
            "-V" | "--version" => {
                println!("zilch {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            "--bindings" => {
                let name = value("a name or a file")?;
                bindings = Some(name.clone());
                Some(Some(name))
            }
            "--cross-lines" | "--no-cross-lines" => {
                cross_lines = a == "--cross-lines";
                Some(None)
            }
            "--recover" => {
                recover = true;
                None
            }
            "--session" => {
                let file = value("a file")?;
                session = Some(file.clone().into());
                Some(Some(file))
            }
            "--no-session" => {
                session = None;
                Some(None)
            }
            "--mouse" | "--no-mouse" => {
                mouse = a == "--mouse";
                Some(None)
            }
            "--popup-menu" | "--no-popup-menu" => {
                menus = a == "--popup-menu";
                Some(None)
            }
            "--ogz-keys" | "--no-ogz-keys" => {
                ogz_keys = a == "--ogz-keys";
                Some(None)
            }
            "--truecolor" | "--no-truecolor" => {
                truecolor = a == "--truecolor";
                Some(None)
            }
            "--macros" => {
                let file = value("a file")?;
                macros = Some(file.clone().into());
                Some(Some(file))
            }
            "--init" => {
                let file = value("a file")?;
                init = Some(file.clone());
                Some(Some(file))
            }
            "--readonly" | "--no-readonly" => {
                readonly = a == "--readonly";
                Some(None)
            }
            "--initial-edit-mode" => {
                let mode = value("a mode")?;
                initial_edit_mode = Some(mode.clone());
                Some(Some(mode))
            }
            "--window-lines" => {
                let n = args.next();
                window_lines = lines(n.clone())?;
                Some(n)
            }
            "--test-keys" => {
                test_keys = Some(value("a file")?.into());
                None
            }
            "--update-key-report" => {
                update_key_reports = true;
                None
            }
            "--defaults" => return Err("--defaults goes alone or with options to save".into()),
            "--" => {
                files.extend(args.by_ref());
                None
            }
            // `-` is standard input, and `-,b` that and a file.
            s if s.starts_with('-') && s != "-" && !s.starts_with("-,") => {
                return Err(format!("unknown option {s}"));
            }
            _ => {
                files.push(a);
                continue;
            }
        };
        if let Some(value) = given {
            saveable.push((a, value));
        }
    }
    Ok(Options {
        help,
        files,
        bindings,
        cross_lines,
        recover,
        session,
        macros,
        init,
        test_keys,
        update_key_reports,
        mouse,
        menus,
        ogz_keys,
        truecolor,
        readonly,
        initial_edit_mode,
        window_lines,
        saveable,
    })
}

/// The file `--defaults` saves options in.
fn defaults_path() -> Option<std::path::PathBuf> {
    config_dir().map(|d| d.join("defaults"))
}

/// The saved defaults, as words: each line is an option, then its value
/// if it takes one (the rest of the line). Blank lines and lines starting
/// with `#` are left out.
fn read_defaults(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match line.split_once([' ', '\t']) {
            Some((option, value)) => words.extend([option.to_string(), value.trim().to_string()]),
            None => words.push(line.to_string()),
        }
    }
    words
}

/// The defaults file's text for these options: one a line. A file named
/// is saved with its full path, so it's the same file from any folder.
fn write_defaults(options: &[(String, Option<String>)]) -> String {
    let mut text = String::new();
    for (option, value) in options {
        text += option;
        if let Some(value) = value {
            let is_file = match option.as_str() {
                "--bindings" => zilch_core::md_bindings::built_in(value).is_none(),
                "--session" | "--macros" | "--init" => true,
                _ => false,
            };
            let value = match std::path::absolute(value) {
                Ok(full) if is_file => full.to_string_lossy().into_owned(),
                _ => value.clone(),
            };
            text += &format!(" {value}");
        }
        text += "\n";
    }
    text
}

/// `zilch --defaults OPTIONS`: saves the options as the defaults, or with
/// none clears them, and says what they are now.
fn save_defaults(words: Vec<String>) -> Result<String, String> {
    let path = defaults_path().ok_or("there's no configuration folder to save them in")?;
    let options = parse_args(words)?;
    if !options.files.is_empty() {
        return Err(format!(
            "--defaults saves options, not files: leave out {}",
            options.files.join(" ")
        ));
    }
    for (given, option) in [
        (options.help, "--help"),
        (options.recover, "--recover"),
        (options.test_keys.is_some(), "--test-keys"),
        (options.update_key_reports, "--update-key-report"),
    ] {
        if given {
            return Err(format!("{option} can't be a default"));
        }
    }
    let shown = path.display();
    if options.saveable.is_empty() {
        return match std::fs::remove_file(&path) {
            Ok(()) => Ok(format!("Cleared the defaults ({shown}).")),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok("There were no defaults.".into()),
            Err(e) => Err(format!("can't remove {shown}: {e}")),
        };
    }
    let text = write_defaults(&options.saveable);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("can't make {}: {e}", dir.display()))?;
    }
    std::fs::write(&path, &text).map_err(|e| format!("can't write {shown}: {e}"))?;
    Ok(format!(
        "Saved as the defaults, in {shown}; options given override them:\n\n{text}"
    ))
}

/// What `--window-lines` is given.
fn lines(arg: Option<String>) -> Result<usize, String> {
    arg.and_then(|a| a.parse::<u16>().ok())
        .filter(|&n| n > 0)
        .map(usize::from)
        .ok_or_else(|| "--window-lines needs a number of lines, 1 or more, such as 10".into())
}

/// A path in the home folder as `~/...`, for showing.
fn tilde(path: &Path) -> String {
    let home = std::env::var_os("HOME").filter(|_| !cfg!(windows));
    match home.and_then(|h| path.strip_prefix(h).ok().map(Path::to_path_buf)) {
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

/// The settings the help gives defaults for, by their place in it.
fn settings(o: &Options) -> [(&'static str, String); 12] {
    let flag = |on: bool, yes: &str, no: &str| if on { yes } else { no }.to_string();
    let file = |f: Option<String>| f.unwrap_or_else(|| "none".into());
    let bindings = match (&o.bindings, config_dir()) {
        (Some(name), _) => name.clone(),
        (None, Some(dir)) => {
            let own = tilde(&dir.join("zilch.md"));
            format!("{own} if there is one, else default")
        }
        (None, None) => "default".into(),
    };
    let session = match &o.session {
        Some(p) => format!("--session {}", p.display()),
        None => "--no-session".into(),
    };
    [
        ("DEFAULT_BINDINGS", bindings),
        (
            "DEFAULT_CROSS_LINES",
            flag(o.cross_lines, "--cross-lines", "--no-cross-lines"),
        ),
        ("DEFAULT_SESSION", session),
        (
            "DEFAULT_READONLY",
            flag(o.readonly, "--readonly", "--no-readonly"),
        ),
        (
            "DEFAULT_INITIAL_EDIT_MODE",
            o.initial_edit_mode
                .clone()
                .unwrap_or_else(|| "the bindings' first mode".into()),
        ),
        ("DEFAULT_WINDOW_LINES", o.window_lines.to_string()),
        ("DEFAULT_MOUSE", flag(o.mouse, "--mouse", "--no-mouse")),
        (
            "DEFAULT_POPUP_MENU",
            flag(o.menus, "--popup-menu", "--no-popup-menu"),
        ),
        (
            "DEFAULT_OGZ_KEYS",
            flag(o.ogz_keys, "--ogz-keys", "--no-ogz-keys"),
        ),
        (
            "DEFAULT_TRUECOLOR",
            flag(o.truecolor, "--truecolor", "--no-truecolor"),
        ),
        ("DEFAULT_MACROS", file(o.macros.as_deref().map(tilde))),
        ("DEFAULT_INIT", file(o.init.clone())),
    ]
}

/// A line of the options' help in rows within 80 columns, those after the
/// first indented as it is (8 columns), breaking between words.
fn wrap_help(line: &str) -> String {
    let mut out = String::new();
    let mut row = 8;
    for word in line.split(' ') {
        let n = word.chars().count();
        if row > 8 && row + 1 + n > 80 {
            out += "\n        ";
            row = 8;
        } else if row > 8 {
            out.push(' ');
            row += 1;
        }
        out += word;
        row += n;
    }
    out
}

/// The words of `paragraph` in lines of at most `width` characters.
fn reflow(paragraph: &str, width: usize) -> String {
    let mut lines: Vec<String> = Vec::new();
    for word in paragraph.split_whitespace() {
        match lines.last_mut() {
            Some(line) if line.chars().count() + 1 + word.chars().count() <= width => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines.join("\n")
}

/// The help for the options, each setting with its default: the one the
/// saved defaults give, else Zilch's own.
fn usage(page_keys: &str, help_keys: &str, saved: &[String]) -> String {
    let own = parse_args(Vec::new()).expect("no options");
    let saved = parse_args(saved.to_vec()).unwrap_or_else(|_| parse_args(Vec::new()).unwrap());
    // The page keys are as many as the set binds, so their paragraph is
    // wrapped again, as wide as it was.
    let paragraphs = USAGE.split("\n\n").map(|p| match p.contains("PAGE_KEYS") {
        true => {
            let width = p.lines().map(|l| l.chars().count()).max().unwrap_or(76);
            reflow(&p.replace("PAGE_KEYS", page_keys), width)
        }
        false => p.to_string(),
    });
    let mut text = paragraphs
        .collect::<Vec<_>>()
        .join("\n\n")
        .replace("HELP_KEYS", help_keys);
    for ((mark, now), (_, theirs)) in settings(&saved).into_iter().zip(settings(&own)) {
        // Zilch's own, and the saved one where it differs.
        let said = if now == theirs {
            wrap_help(&format!("Default/Current: {now}"))
        } else {
            let (default, current) = (format!("Default: {theirs}"), format!("Current: {now}"));
            format!("{}\n        {}", wrap_help(&default), wrap_help(&current))
        };
        text = text.replace(mark, &said);
    }
    text
}

fn main() {
    let given: Vec<String> = std::env::args().skip(1).collect();
    let saved = defaults_path()
        .and_then(|p| {
            std::fs::read_to_string(&p)
                .ok()
                .map(|t| (p, read_defaults(&t)))
        })
        .unwrap_or_default();
    let fail = |e: String| -> ! {
        let usage = usage("the page keys", "the help key", &saved.1);
        eprintln!("zilch: {e}\n{usage}");
        std::process::exit(2);
    };
    // --defaults, before any `--` (after which all are files).
    let options_given = given.iter().take_while(|w| *w != "--");
    if options_given.clone().any(|w| w == "--defaults") {
        let words = given.into_iter().filter(|w| w != "--defaults").collect();
        match save_defaults(words) {
            Ok(said) => print!("{said}{}", if said.ends_with('\n') { "" } else { "\n" }),
            Err(e) => fail(e),
        }
        return;
    }
    if let Err(e) = parse_args(saved.1.clone()) {
        fail(format!(
            "in {}: {e}; `zilch --defaults` clears them",
            saved.0.display()
        ));
    }
    let mut options = match parse_args(saved.1.iter().cloned().chain(given).collect()) {
        Ok(o) => o,
        Err(e) => fail(e),
    };
    // Updating key reports reads no keys: the files are the reports.
    if !options.help && !options.update_key_reports {
        let term = std::env::var("TERM").ok();
        if let Err(e) = full_screen(term.as_deref(), io::IsTerminal::is_terminal(&io::stdout())) {
            eprintln!("zilch: {e}");
            std::process::exit(2);
        }
        take_standard_input(&mut options);
    }
    let (width, height) = terminal::size().unwrap_or((80, 24));
    let mut editor = Editor::new(width, height);
    if let Ok(here) = std::env::current_dir() {
        editor.set_current_folder(&here.to_string_lossy());
    }
    if let Some(dir) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
        editor.set_home_folder(&dir.to_string_lossy());
    }
    // Bindings: a built-in set by name, or a file, from --bindings; else
    // zilch.md in the config folder; else the built-in default (plan
    // section 3.6).
    let chosen = options.bindings.clone().or_else(|| {
        config_dir()
            .map(|d| d.join("zilch.md"))
            .filter(|p| p.is_file())
            .map(|p| p.to_string_lossy().into_owned())
    });
    if let Some(name) = &chosen {
        match zilch_core::md_bindings::built_in(name) {
            Some(source) => editor.load_markdown_bindings(name, source),
            None => match std::fs::read_to_string(name) {
                Ok(source) => editor.load_markdown_bindings(name, &source),
                Err(e) => {
                    eprintln!("zilch: can't read {name}: {e}");
                    std::process::exit(2);
                }
            },
        }
    }
    // The original Zilch's keys, unless the session restored says.
    editor.set_binding_option("ogz", options.ogz_keys);
    // Every colour, as the terminal or the option says, unless the session
    // restored says.
    editor.true_colour_default = options.truecolor || terminal_says_truecolor();
    if let Some(mode) = &options.initial_edit_mode
        && let Err(e) = editor.set_initial_edit_mode(mode)
    {
        eprintln!("zilch: --initial-edit-mode: {e}");
        std::process::exit(2);
    }
    if options.help {
        // The keys of the set chosen.
        let (keys, help) = (editor.page_keys(), editor.help_keys());
        let help = help.as_deref().unwrap_or("the help key");
        let keys = keys.as_deref().unwrap_or("the page keys");
        let usage = usage(keys, help, &saved.1);
        let defaults = if saved.1.is_empty() {
            String::new()
        } else {
            let (path, words) = (tilde(&saved.0), saved.1.join(" "));
            format!("\n\nCurrent configured defaults, from {path}: {words}")
        };
        println!("{usage}{defaults}");
        return;
    }
    if let Some(path) = &options.test_keys {
        test_keys(&editor, chosen.as_deref().unwrap_or("default"), path);
    }
    if options.update_key_reports {
        update_key_reports(
            &editor,
            chosen.as_deref().unwrap_or("default"),
            &options.files,
        );
    }
    // The user's mapping files, which replace or add languages
    // (architecture-plan.md section 3.11).
    if let Some(dir) = config_dir().map(|d| d.join("maps"))
        && let Ok(entries) = std::fs::read_dir(&dir)
    {
        let mut files: Vec<_> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "map"))
            .collect();
        files.sort();
        for path in files {
            match std::fs::read_to_string(&path) {
                Ok(source) => editor.load_mapping(&path.to_string_lossy(), &source),
                Err(e) => eprintln!("zilch: can't read {}: {e}", path.display()),
            }
        }
    }
    // The user's characters for \?'s menu, with the built-in ones.
    if let Some(path) = config_dir().map(|d| d.join("characters.md"))
        && path.is_file()
    {
        match std::fs::read_to_string(&path) {
            Ok(source) => editor.load_characters(&path.to_string_lossy(), &source),
            Err(e) => eprintln!("zilch: can't read {}: {e}", path.display()),
        }
    }
    let mut warnings = editor.binding_warnings().to_vec();
    warnings.extend_from_slice(editor.mapping_warnings());
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        run(&mut editor, &options, &warnings)
    }));
    // The session is saved however Zilch ends (WOOD/ZREL.DOC item 6).
    let saved = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        save_session(&editor, &options)
    }));
    shell::stop_all();
    match outcome {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            restore_terminal();
            eprintln!("zilch: {e}");
            std::process::exit(1);
        }
        Err(_) => {
            // The panic hook has restored the terminal and reported the
            // panic. Save the work as checkpoints (plan section 4).
            restore_terminal();
            let n = emergency_checkpoints(&mut editor);
            if n > 0 {
                eprintln!("zilch: wrote {n} checkpoints; zilch --recover FILE opens them.");
            }
            std::process::exit(101);
        }
    }
    restore_terminal();
    if let Ok(Err(e)) = saved {
        eprintln!("zilch: can't save the session: {e}");
    }
    for w in &warnings {
        eprintln!("zilch: {w}");
    }
}

/// Whether Zilch can show its screen (notes.txt, the user's, 2026-12-30):
/// not in a terminal that says it can only print lines, as Zilch's own
/// session shell and Emacs's shell do (`TERM=dumb`), nor with its output
/// going to a file or a pipe, where it would run unseen.
fn full_screen(term: Option<&str>, output_is_terminal: bool) -> Result<(), String> {
    if term == Some("dumb") {
        return Err(
            "this terminal only prints lines (TERM is dumb), as Zilch's own \
            session shell and Emacs's do: run zilch in a terminal of its own"
                .into(),
        );
    }
    if !output_is_terminal {
        return Err("the output isn't a terminal: zilch shows a whole screen, \
            so its output can't go to a file or a pipe"
            .into());
    }
    Ok(())
}

/// Takes what's piped in, if anything is, for the files asked for: it's
/// what to open if there are none, and dropped if they don't include `-`,
/// as `less` does. Keys come from the terminal.
fn take_standard_input(options: &mut Options) {
    let asked = |files: &[String]| {
        let mut words = files.iter().flat_map(|w| w.split(','));
        words.any(|f| f.trim() == zilch_core::STANDARD_INPUT)
    };
    let error = match stdin::take() {
        Ok(Some(input)) => {
            if options.files.is_empty() {
                options.files.push(zilch_core::STANDARD_INPUT.into());
            }
            if asked(&options.files) && options.test_keys.is_none() {
                stdin::read(input);
            }
            return;
        }
        Ok(None) if asked(&options.files) => {
            "- is for text piped in, as in COMMAND | zilch -, and there is none".into()
        }
        Ok(None) => return,
        Err(e) => format!("can't take keys from the terminal: {e}"),
    };
    eprintln!("zilch: {error}");
    std::process::exit(2);
}

/// `--test-keys`, in place of the editor.
fn test_keys(editor: &Editor, bindings: &str, path: &Path) -> ! {
    // Just the file's name, as the results may be passed on.
    let name = Path::new(bindings).file_name().unwrap_or_default();
    let result = setup_terminal()
        .map_err(|e| e.to_string())
        .and_then(|()| keytest::run(editor, &name.to_string_lossy(), path, reports()));
    restore_terminal();
    match result {
        Ok(said) => {
            println!("{said}");
            std::process::exit(0);
        }
        Err(e) => {
            eprintln!("zilch: {e}");
            std::process::exit(1);
        }
    }
}

/// `--update-key-report`, in place of the editor: each file in turn.
fn update_key_reports(editor: &Editor, bindings: &str, files: &[String]) -> ! {
    let name = Path::new(bindings).file_name().unwrap_or_default();
    let name = name.to_string_lossy();
    if files.is_empty() {
        eprintln!("zilch: --update-key-report needs the reports to update");
        std::process::exit(1);
    }
    let mut failed = false;
    for file in files {
        match keytest::update(editor, &name, Path::new(file)) {
            Ok(said) => println!("{said}"),
            Err(e) => {
                eprintln!("zilch: {e}");
                failed = true;
            }
        }
    }
    std::process::exit(i32::from(failed));
}

/// Zilch's configuration folder: `~/.config/zilch`, or `%APPDATA%\\zilch`.
fn config_dir() -> Option<std::path::PathBuf> {
    let base = if cfg!(windows) {
        std::path::PathBuf::from(std::env::var_os("APPDATA")?)
    } else if let Some(c) = std::env::var_os("XDG_CONFIG_HOME") {
        std::path::PathBuf::from(c)
    } else {
        std::path::PathBuf::from(std::env::var_os("HOME")?).join(".config")
    };
    Some(base.join("zilch"))
}

fn save_session(editor: &Editor, options: &Options) -> io::Result<()> {
    match (&options.session, editor.session()) {
        (Some(path), Some(s)) => session::save(path, s),
        _ => Ok(()),
    }
}

/// Writes checkpoints for every modified buffer, guarding against a second
/// panic. Returns how many were written.
fn emergency_checkpoints(editor: &mut Editor) -> usize {
    let requests = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        editor.checkpoint_all();
        editor.take_requests()
    }))
    .unwrap_or_default();
    requests
        .into_iter()
        .filter(|r| match r {
            Request::WriteCheckpoint { path, bytes } => checkpoint::write(path, bytes).is_ok(),
            _ => false,
        })
        .count()
}

fn setup_terminal() -> io::Result<()> {
    terminal::enable_raw_mode()?;
    let mut out = io::stdout();
    execute!(
        out,
        EnterAlternateScreen,
        EnableBracketedPaste,
        event::EnableFocusChange
    )?;
    if MOUSE.load(std::sync::atomic::Ordering::Relaxed) {
        execute!(out, EnableMouseCapture)?;
    }
    // The kitty keyboard protocol tells Esc apart from escape sequences and
    // reports Ctrl-Shift-Z (plan section 4). It names the key, so we ask for
    // the shifted character too: Shift+`,` is `<` on some keyboards only.
    // Asked once: the answer can take a while (after `dcl`, it's set up again).
    static SUPPORTED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let supported = || {
        // Its colours are asked for with it, so it takes no longer.
        if SCHEME.load(std::sync::atomic::Ordering::Relaxed)
            && execute!(io::stdout(), Print(scheme::QUESTION)).is_ok()
        {
            scheme::asked();
        }
        matches!(terminal::supports_keyboard_enhancement(), Ok(true))
    };
    if *SUPPORTED.get_or_init(supported) {
        execute!(
            out,
            PushKeyboardEnhancementFlags(
                KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
                    | KeyboardEnhancementFlags::REPORT_ALTERNATE_KEYS
            )
        )?;
        KITTY.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    Ok(())
}

/// Whether to ask the terminal for its colours.
static SCHEME: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether to capture the mouse (`--no-mouse`).
static MOUSE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether the kitty keyboard flags are pushed.
static KITTY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn restore_terminal() {
    let mut out = io::stdout();
    if KITTY.swap(false, std::sync::atomic::Ordering::Relaxed) {
        let _ = execute!(out, PopKeyboardEnhancementFlags);
    }
    // New (the user's, 2026-12-26): the cursor to the start of the message
    // line, cleared, so a terminal without an alternate screen, which
    // leaves Zilch's screen as it was, has the shell's prompt below the
    // text, not in it. Where there is one, its cursor goes with it.
    if let Ok((_, rows)) = terminal::size() {
        let _ = execute!(
            out,
            cursor::MoveTo(0, rows.saturating_sub(1)),
            Clear(ClearType::CurrentLine)
        );
    }
    let _ = execute!(
        out,
        DisableMouseCapture,
        DisableBracketedPaste,
        event::DisableFocusChange,
        SetAttribute(Attribute::Reset),
        cursor::SetCursorStyle::DefaultUserShape,
        cursor::Show,
        LeaveAlternateScreen
    );
    let _ = terminal::disable_raw_mode();
}

fn run(editor: &mut Editor, options: &Options, warnings: &[String]) -> io::Result<()> {
    let previous_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore_terminal();
        previous_hook(info);
    }));
    MOUSE.store(options.mouse, std::sync::atomic::Ordering::Relaxed);
    // Windows' console keeps the answer to itself.
    let ask = cfg!(unix) && has_256_colours();
    SCHEME.store(ask, std::sync::atomic::Ordering::Relaxed);
    setup_terminal()?;
    let start = Instant::now();
    let mut out = io::stdout();
    let mut screen = Screen::default();
    let mut events = input::Events::default();
    events.take_answers()?;
    editor.set_cross_lines(options.cross_lines);
    editor.set_shell_in_log(cfg!(unix));
    editor.set_clipboard_readable(clipboard::start());
    editor.set_readonly_files(options.readonly);
    editor.set_window_lines(options.window_lines);
    editor.set_menus_pop_up(options.menus);
    let now = || start.elapsed().as_millis() as u64;
    let files::Files {
        groups,
        folders,
        unmatched,
    } = files::file_groups(&options.files, &Disk);
    if let Some(m) = &options.macros {
        editor.set_macro_file(&m.to_string_lossy());
    }
    let mut restored = false;
    if options.files.is_empty() {
        // No files: the session (EDIT.RAT:160-161).
        if let Some(path) = &options.session {
            match session::load(path) {
                Ok(Some(s)) => {
                    editor.restore_session(&s, options.recover);
                    restored = true;
                }
                Ok(None) => {}
                Err(e) => editor.set_message(&format!(
                    "Can't restore the session from {}: {e}",
                    path.display()
                )),
            }
        }
    } else {
        editor.open_file_groups(&groups, options.recover);
    }
    // A restored session brings its own macros (EDIT.RAT:153-159).
    if !restored {
        editor.read_macro_file();
    }
    service(editor, &mut screen, &mut out)?;
    if let Some(init) = &options.init {
        match std::fs::read_to_string(init) {
            Ok(keys) => editor.run_keys(&keys),
            Err(e) => editor.set_message(&format!("Can't read {init}: {e}")),
        }
        service(editor, &mut screen, &mut out)?;
    }
    if folders > 0 {
        let s = if folders == 1 { "" } else { "s" };
        let note = format!("Skipped {folders} folder{s}.");
        let message = match editor.message() {
            "" => note,
            m => format!("{m} {note}"),
        };
        editor.set_message(&message);
    }
    if !unmatched.is_empty() {
        let note = format!(
            "No files match {}. {}",
            unmatched.join(", "),
            editor.message()
        );
        editor.set_message(note.trim_end());
    }
    if !options.recover
        && let Some(f) = groups.iter().flatten().find(|f| checkpoint::exists(f))
    {
        editor.set_message(&format!(
            "{f} has a checkpoint from a session that didn't save; zilch --recover {f} opens it."
        ));
    }
    if !warnings.is_empty() && editor.message().is_empty() {
        editor.set_message(&format!(
            "{} problems in the bindings or mapping files; listed when Zilch exits.",
            warnings.len()
        ));
    }
    loop {
        for r in shell::poll() {
            editor.handle_response(r);
        }
        let more = stdin::poll(|r| editor.handle_response(r));
        // Long repeats and macros run in slices; between them, keys are
        // read so the interrupt key (^C) can stop them. Nothing is drawn
        // until they're done, whatever started them: an event, or a file
        // they waited for.
        loop {
            if !service(editor, &mut screen, &mut out)? {
                return Ok(());
            }
            if !editor.is_busy() {
                break;
            }
            while events.poll(Duration::ZERO)? {
                let e = events.read(reports())?;
                handle_event(editor, &mut screen, e);
            }
            editor.resume();
        }
        editor.place_windows();
        if scheme::changed() | follow_true_colour(editor) {
            screen.invalidate();
        }
        screen.draw(&mut out, &editor.render())?;
        let mut timeout = editor
            .next_wakeup()
            .map(|t| Duration::from_millis(t.saturating_sub(now())));
        // A command's output, and what's piped in, is looked for 20 times a
        // second or so; at once if there was more piped in than fits between
        // keys.
        let reading = stdin::reading().then_some(Duration::from_millis(if more { 0 } else { 50 }));
        if let Some(poll) = shell::wait().into_iter().chain(reading).min() {
            timeout = Some(timeout.map_or(poll, |t| t.min(poll)));
        }
        let ready = match timeout {
            Some(t) => events.poll(t),
            None => Ok(true),
        };
        let event = match ready {
            Ok(false) => {
                editor.handle_tick(now());
                continue;
            }
            Ok(true) => events.read(reports()),
            Err(e) => Err(e),
        };
        let event = match event {
            Ok(e) => e,
            Err(e) => {
                // The terminal has gone (hang-up): save the work as
                // checkpoints (plan section 1).
                editor.checkpoint_all();
                let _ = service(editor, &mut screen, &mut io::sink());
                return Err(e);
            }
        };
        editor.handle_tick(now());
        handle_event(editor, &mut screen, event);
        // Everything already waiting goes in before the next draw, so a
        // burst (a drag, fast typing) can't fall behind the screen: a drag
        // past a window's edge stops when the button is let go.
        while !editor.is_exiting() && events.poll(Duration::ZERO)? {
            let e = events.read(reports())?;
            editor.handle_tick(now());
            handle_event(editor, &mut screen, e);
        }
    }
}

/// What's in a folder (empty: the current one), for the list of files at a
/// prompt: a link to a folder counts as a folder.
fn list_folder(path: &str) -> std::io::Result<Vec<FolderEntry>> {
    let folder = if path.is_empty() {
        ".".into()
    } else {
        home(path)
    };
    let mut entries = Vec::new();
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        let folder = std::fs::metadata(entry.path()).is_ok_and(|m| m.is_dir());
        let name = entry.file_name().to_string_lossy().into_owned();
        entries.push(FolderEntry { name, folder });
    }
    Ok(entries)
}

/// The file system, for the command line's files.
struct Disk;

impl files::Disk for Disk {
    fn exists(&self, name: &str) -> bool {
        home(name).exists()
    }
    fn is_folder(&self, name: &str) -> bool {
        home(name).is_dir()
    }
    fn list(&self, folder: &str) -> Vec<FolderEntry> {
        list_folder(folder).unwrap_or_default()
    }
    fn here(&self) -> String {
        let here = std::env::current_dir().unwrap_or_default();
        here.to_string_lossy().into_owned()
    }
}

/// What the terminal, once set up, says about keys.
fn reports() -> input::Reports {
    if cfg!(windows) {
        input::Reports::Console
    } else if KITTY.load(std::sync::atomic::Ordering::Relaxed) {
        input::Reports::Keys
    } else {
        input::Reports::Bytes
    }
}

fn handle_event(editor: &mut Editor, screen: &mut Screen, event: Event) {
    match event {
        Event::Key(k) => {
            for key in input::convert(k, reports()) {
                editor.handle_key(key);
            }
        }
        Event::Paste(text) => editor.handle_paste(&text),
        Event::FocusGained => editor.handle_focus(true),
        Event::FocusLost => editor.handle_focus(false),
        Event::Mouse(m) => {
            let button = |b| match b {
                MouseButton::Left => Button::Left,
                MouseButton::Middle => Button::Middle,
                MouseButton::Right => Button::Right,
            };
            let (kind, button) = match m.kind {
                MouseEventKind::Down(b) => (MouseKind::Press, button(b)),
                MouseEventKind::Drag(MouseButton::Left) => (MouseKind::Drag, Button::Left),
                MouseEventKind::Up(MouseButton::Left) => (MouseKind::Release, Button::Left),
                MouseEventKind::Moved => (MouseKind::Move, Button::Left),
                MouseEventKind::ScrollUp => (MouseKind::ScrollUp, Button::Left),
                MouseEventKind::ScrollDown => (MouseKind::ScrollDown, Button::Left),
                MouseEventKind::ScrollLeft => (MouseKind::ScrollLeft, Button::Left),
                MouseEventKind::ScrollRight => (MouseKind::ScrollRight, Button::Left),
                _ => return,
            };
            editor.handle_mouse(Mouse {
                kind,
                button,
                mods: input::mods(m.modifiers),
                row: m.row,
                col: m.column,
            });
        }
        Event::Resize(w, h) => {
            editor.handle_resize(w, h);
            screen.invalidate();
        }
    }
}

/// A file's name as the file system takes it: `~` (alone, or before a
/// separator) is the home folder, which the core leaves as typed.
pub fn home(path: &str) -> std::path::PathBuf {
    let rest = match path {
        "~" => Some(""),
        _ => path.strip_prefix("~/").or_else(|| path.strip_prefix("~\\")),
    };
    let dir = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));
    match (rest, dir) {
        (Some(rest), Some(dir)) => std::path::PathBuf::from(dir).join(rest),
        _ => std::path::PathBuf::from(path),
    }
}

/// Carries out the editor's requests. Returns false when it asks to exit.
fn service(editor: &mut Editor, screen: &mut Screen, out: &mut impl Write) -> io::Result<bool> {
    loop {
        let requests = editor.take_requests();
        if requests.is_empty() {
            return Ok(true);
        }
        for r in requests {
            match r {
                Request::ReadFile { id, path } => {
                    let path = home(&path);
                    // Before reading, so a change while it's read is
                    // noticed afterwards.
                    let stamp = file_stamp(&path).ok();
                    let result = std::fs::read(&path).map_err(|e| {
                        // Windows says "access denied" for a folder.
                        if path.is_dir() {
                            IoError {
                                kind: IoErrorKind::IsFolder,
                                message: "is a folder".into(),
                            }
                        } else {
                            io_error(e)
                        }
                    });
                    editor.handle_response(Response::FileRead { id, result, stamp });
                }
                Request::ReadGitFile { id, path, back } => {
                    let result = git_show(&home(&path), back);
                    editor.handle_response(Response::FileRead {
                        id,
                        result,
                        stamp: None,
                    });
                }
                Request::GitCommit { id, path, back } => {
                    let rev = format!("HEAD~{back}");
                    let result = git(&home(&path), &["rev-parse", &rev])
                        .map(|out| String::from_utf8_lossy(&out).trim().to_string());
                    editor.handle_response(Response::GitCommit { id, result });
                }
                Request::GitLog { id, path } => {
                    let result = git_log(&home(&path));
                    editor.handle_response(Response::GitLog { id, result });
                }
                Request::ReadGitFileAt {
                    id,
                    path,
                    commit,
                    in_repo,
                } => {
                    let result = git(&home(&path), &["show", &format!("{commit}:{in_repo}")]);
                    editor.handle_response(Response::FileRead {
                        id,
                        result,
                        stamp: None,
                    });
                }
                Request::GitBack { id, path, commit } => {
                    // Not past a thousand commits back.
                    let args = ["rev-list", "--first-parent", "--max-count=1000", "HEAD"];
                    let result = git(&home(&path), &args).map(|out| {
                        let out = String::from_utf8_lossy(&out);
                        out.lines().position(|c| c.trim() == commit)
                    });
                    editor.handle_response(Response::GitBack { id, result });
                }
                Request::WriteFile { id, path, bytes } => {
                    let p = &home(&path);
                    // The config folder for the macro file may not exist yet.
                    if let Some(dir) = config_dir()
                        && p.starts_with(&dir)
                    {
                        let _ = std::fs::create_dir_all(&dir);
                    }
                    let result = save::write_file(p, &bytes).map_err(io_error);
                    let stamp = file_stamp(p).ok();
                    editor.handle_response(Response::FileWritten { id, result, stamp });
                }
                Request::CheckFiles { id, paths } => {
                    let stamps = paths
                        .iter()
                        .map(|p| file_stamp(&home(p)).map_err(io_error))
                        .collect();
                    editor.handle_response(Response::FilesChecked { id, stamps });
                }
                Request::ListFolder { id, path } => {
                    let result = list_folder(&path).map_err(io_error);
                    editor.handle_response(Response::FolderListed { id, result });
                }
                Request::Redraw => screen.invalidate(),
                Request::Bell => {
                    queue!(out, Print('\x07'))?;
                }
                Request::Exit => return Ok(false),
                Request::RunCommand { id, command } => {
                    if let Some(r) = shell::run(id, &command) {
                        editor.handle_response(r);
                    }
                }
                Request::StopCommand { id } => shell::stop(id),
                #[cfg(unix)]
                Request::StartShell { id, columns } => {
                    if let Some(r) = log_shell::run(id, columns) {
                        editor.handle_response(r);
                    }
                }
                #[cfg(unix)]
                Request::ShellInput { id, text, columns } => log_shell::send(id, &text, columns),
                // The editor is told there's none (`set_shell_in_log`).
                #[cfg(not(unix))]
                Request::StartShell { .. } | Request::ShellInput { .. } => {}
                Request::Shell { id } => {
                    out.flush()?;
                    restore_terminal();
                    let (text, result) = shell::interactive_logged();
                    setup_terminal()?;
                    editor.handle_response(Response::CommandOutput { id, text });
                    editor.handle_response(Response::CommandFinished { id, result });
                    screen.invalidate();
                }
                Request::WriteCheckpoint { path, bytes } => {
                    // A checkpoint that can't be written is only a lost
                    // safety net; editing goes on.
                    let _ = checkpoint::write(&path, &bytes);
                }
                Request::DeleteCheckpoint { path } => checkpoint::delete(&path),
                Request::ReadCheckpoint { id, path } => {
                    let result = checkpoint::read(&path).map_err(io_error);
                    let stamp = None;
                    editor.handle_response(Response::FileRead { id, result, stamp });
                }
                Request::SetClipboard(text) => {
                    // OSC 52, which most modern terminals accept (tmux needs
                    // `set -g set-clipboard on`), and the system's tools.
                    queue!(
                        out,
                        Print(format!("\x1b]52;c;{}\x07", base64(text.as_bytes())))
                    )?;
                    clipboard::copy(text);
                }
                Request::ReadClipboard { id } => {
                    let text = clipboard::paste();
                    editor.handle_response(Response::ClipboardRead { id, text });
                }
            }
        }
    }
}

/// Standard base64, for OSC 52.
fn base64(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = u32::from(b[0]) << 16 | u32::from(b[1]) << 8 | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(ABC[(n >> (18 - 6 * i) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// How a file is on disk, for the core to notice it changing outside: when
/// it was last modified and its size.
fn file_stamp(path: &std::path::Path) -> io::Result<FileStamp> {
    let meta = std::fs::metadata(path)?;
    let since = meta.modified()?.duration_since(std::time::UNIX_EPOCH);
    let modified = since.map_or(0, |d| d.as_nanos() as u64);
    Ok(FileStamp {
        modified,
        len: meta.len(),
    })
}

/// The file at `path` as git has it `back` commits before HEAD: `git show
/// HEAD~BACK:./NAME`, run in its folder. An error's message is git's first
/// line, without its `fatal: `.
fn git_show(path: &Path, back: usize) -> Result<Vec<u8>, IoError> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    git(path, &["show", &format!("HEAD~{back}:./{name}")])
}

/// The commits that changed the file at `path`, newest first, following it
/// through renames: each with its message's first line and the file's path
/// then from the top of the repository (`git log --follow --name-only`).
/// Not past three hundred.
fn git_log(path: &Path) -> Result<Vec<zilch_core::GitLogEntry>, IoError> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let args = [
        "log",
        "--follow",
        "--max-count=300",
        "--format=%x00%H%x09%s",
        "--name-only",
        "--",
        &name,
    ];
    let out = git(path, &args)?;
    Ok(parse_git_log(&String::from_utf8_lossy(&out)))
}

/// `git log`'s output as [`git_log`] asks for it: a NUL before each
/// commit, its hash and subject split by a tab, then the file's name. One
/// with no name (a merge) has the one after it, or else before.
fn parse_git_log(out: &str) -> Vec<zilch_core::GitLogEntry> {
    let mut log: Vec<zilch_core::GitLogEntry> = Vec::new();
    for commit in out.split('\0').filter(|c| !c.trim().is_empty()) {
        let mut lines = commit.lines();
        let (hash, subject) = lines
            .next()
            .unwrap_or_default()
            .split_once('\t')
            .unwrap_or_default();
        let in_repo = lines
            .map(str::trim)
            .find(|l| !l.is_empty())
            .unwrap_or_default();
        log.push(zilch_core::GitLogEntry {
            commit: hash.trim().to_string(),
            subject: subject.trim().to_string(),
            in_repo: in_repo.to_string(),
        });
    }
    let mut known = String::new();
    for c in log.iter_mut().rev() {
        match c.in_repo.is_empty() {
            true => c.in_repo = known.clone(),
            false => known = c.in_repo.clone(),
        }
    }
    let mut known = String::new();
    for c in log.iter_mut() {
        match c.in_repo.is_empty() {
            true => c.in_repo = known.clone(),
            false => known = c.in_repo.clone(),
        }
    }
    log
}

/// Runs git with `args` in the folder of the file at `path`: what it
/// writes, or the first line of its error, without git's `fatal: `.
fn git(path: &Path, args: &[&str]) -> Result<Vec<u8>, IoError> {
    let other = |message: String| IoError {
        kind: IoErrorKind::Other,
        message,
    };
    let dir = (path.parent())
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let output = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .stdin(std::process::Stdio::null())
        .output();
    match output {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Err(other("git isn't installed".into())),
        Err(e) => Err(other(e.to_string())),
        Ok(out) if out.status.success() => Ok(out.stdout),
        Ok(out) => {
            let said = String::from_utf8_lossy(&out.stderr);
            let line = said.lines().next().unwrap_or("git failed").trim();
            Err(other(line.strip_prefix("fatal: ").unwrap_or(line).into()))
        }
    }
}

fn io_error(e: io::Error) -> IoError {
    IoError {
        kind: if e.kind() == io::ErrorKind::NotFound {
            IoErrorKind::NotFound
        } else {
            IoErrorKind::Other
        },
        message: e.to_string(),
    }
}

/// Whether the terminal says it has 256 colours (or more), by `TERM` or
/// `COLORTERM`. Windows' console has. Without them, a 256-colour code is
/// ignored by some terminals and misread by others (as blinking, say).
fn has_256_colours() -> bool {
    static ANSWER: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    // Every colour has the 256 too.
    truecolor()
        || *ANSWER.get_or_init(|| {
            let var = |name| std::env::var(name).unwrap_or_default().to_lowercase();
            let (term, colorterm) = (var("TERM"), var("COLORTERM"));
            cfg!(windows)
                || colorterm.contains("truecolor")
                || colorterm.contains("24bit")
                || term.contains("256color")
                || term.contains("direct")
                || term.contains("kitty")
        })
}

/// A colour, or the nearest of the 256 if the terminal doesn't say it has
/// them all.
/// Whether the terminal says it shows every colour (`COLORTERM`), not
/// only 256.
/// Every colour shown, as the editor says (`Editor::true_colour`): the
/// terminal's `COLORTERM`, `--truecolor`, or `Alt+Z o t`.
static TRUE_COLOUR: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn truecolor() -> bool {
    TRUE_COLOUR.load(std::sync::atomic::Ordering::Relaxed)
}

/// Whether the terminal says it shows every colour (`COLORTERM`).
fn terminal_says_truecolor() -> bool {
    let colorterm = std::env::var("COLORTERM").unwrap_or_default();
    colorterm.contains("truecolor") || colorterm.contains("24bit")
}

/// Shows every colour or not, as the editor now says: whether that changed.
fn follow_true_colour(editor: &Editor) -> bool {
    let on = editor.true_colour();
    TRUE_COLOUR.swap(on, std::sync::atomic::Ordering::Relaxed) != on
}

fn colour(c: scheme::Rgb) -> Color {
    match truecolor() {
        true => Color::Rgb {
            r: c.0,
            g: c.1,
            b: c.2,
        },
        false => Color::AnsiValue(c.nearest()),
    }
}

/// How each style looks, in the terminal theme's own 16 colours, so it
/// follows the theme (`None` is the theme's plain text); mode lines and
/// menus are shades of it, if the terminal has said what it is (scheme.rs),
/// else a grey where it has 256 colours. Colour themes (plan section
/// 10) would replace this table.
/// Words a diff shows taken out, struck through.
fn struck(s: ContentStyle, t: Tint) -> ContentStyle {
    match t {
        Tint::Deleted => s.attribute(Attribute::CrossedOut),
        _ => s,
    }
}

/// A change mark's colour, as [`look`] puts one behind the text.
fn change_colour(t: Tint) -> Color {
    (look(Style::ChangeMark(t, None)).and_then(|s| s.background_color)).unwrap_or(Color::Reset)
}

fn look(style: Style) -> Option<ContentStyle> {
    let s = ContentStyle::new();
    // The find box as a mode line, where what's typed is a darker field,
    // as other windows' mode lines are, and a toggle that's on and the
    // arrows buttons.
    match style {
        Style::FindBox => return look(Style::ModeLine),
        Style::FindField => return look(Style::OtherModeLine),
        // Its name while empty: grey on the field.
        Style::FindPlaceholder => {
            let grey = match has_256_colours() {
                true => Color::AnsiValue(245),
                false => Color::Grey,
            };
            return look(Style::OtherModeLine).map(|s| s.with(grey));
        }
        Style::FindOn | Style::FindButton => return look(Style::ModeLineButton),
        // A line number with a change mark: the mark's colour behind it, as
        // the scroll column's are, and a red line under it for lines taken
        // out after it.
        Style::LineNumberChange(tint, under) => {
            let number = look(Style::LineNumber).unwrap_or(s);
            let mut s = match tint {
                Some(t) => number.on(change_colour(t)),
                None => number,
            };
            if under {
                s = s.attribute(Attribute::Underlined);
                s.underline_color = Some(Color::Red);
            }
            return Some(s);
        }
        // A change mark of two halves, as a half block (`▀`, or `▄` with
        // only the bottom): its own colour, and the other half's behind it.
        Style::ChangeHalves(top, bottom) => {
            let (fore, back) = match top {
                Some(t) => (Some(t), bottom),
                None => (bottom, None),
            };
            let mut s = s;
            if let Some(t) = fore {
                s = s.with(change_colour(t));
            }
            if let Some(t) = back {
                s = s.on(change_colour(t));
            }
            return Some(s);
        }
        _ => {}
    }
    if let Some(shades) = scheme::shades() {
        let on = |p: scheme::Pair| s.with(colour(p.text)).on(colour(p.back));
        match style {
            Style::ModeLine => return Some(on(shades.bar)),
            Style::OtherModeLine | Style::Divider => return Some(on(shades.other_bar)),
            Style::CurrentDivider => return Some(on(shades.bar)),
            Style::ModeLineButton => return Some(on(shades.button).attribute(Attribute::Bold)),
            Style::OtherModeLineButton => {
                return Some(on(shades.other_button).attribute(Attribute::Bold));
            }
            Style::ModeLineButtonOff => return Some(on(shades.button_off)),
            Style::OtherModeLineButtonOff => return Some(on(shades.other_button_off)),
            Style::Menu => return Some(on(shades.menu)),
            Style::LineNumber | Style::Kind(Kind::Comment | Kind::Markup) => {
                return Some(s.with(colour(shades.quiet)));
            }
            // Where searches look: a shade off the background, brighter
            // than the other windows' mode lines, behind the text's own
            // colours.
            Style::SearchScope(k) => {
                let text = k.and_then(|k| look(Style::Kind(k))).unwrap_or(s);
                return Some(text.on(colour(shades.scope.back)));
            }
            // The scroll marker: the other windows' buttons' shade, a step
            // from the dividers it may be beside, behind the text's colours.
            Style::ScrollMarker(k) => {
                let text = k.and_then(|k| look(Style::Kind(k))).unwrap_or(s);
                return Some(text.on(colour(shades.other_button.back)));
            }
            // A diff's changes: the background a little green or red,
            // behind the text's colours; words taken out struck through.
            // Change marks the same, yellow where they do both.
            Style::Diff(t, k) | Style::ChangeMark(t, k) => {
                let text = k.and_then(|k| look(Style::Kind(k))).unwrap_or(s);
                let (back, of_256) = match t {
                    Tint::Added => (shades.added, shades.added_256),
                    Tint::Removed | Tint::Deleted => (shades.removed, shades.removed_256),
                    Tint::Changed => (shades.changed, shades.changed_256),
                };
                let back = match truecolor() {
                    true => colour(back),
                    false => Color::AnsiValue(of_256),
                };
                return Some(struck(text.on(back), t));
            }
            Style::MenuKey => {
                return Some(
                    s.with(Color::DarkYellow)
                        .on(colour(shades.menu.back))
                        .attribute(Attribute::Bold),
                );
            }
            _ => {}
        }
    }
    Some(match style {
        Style::Text | Style::Escape | Style::Message => return None,
        // Where a line is cut off or slid sideways: a dark `$` on a soft
        // yellow (186 of the 256, else the theme's dark yellow), unlike any
        // syntax colour, which are all foregrounds.
        Style::Truncated if has_256_colours() => s.with(Color::Black).on(Color::AnsiValue(186)),
        Style::Truncated => s.with(Color::Black).on(Color::DarkYellow),
        Style::LineNumber => s.with(Color::DarkGrey),
        // A grey (242 of the 256), quieter than reverse video. With the 16
        // there are two greys: the current window's the light one ("white"),
        // with black on it, and the others' the dark ("bright black").
        Style::ModeLine | Style::CurrentDivider if has_256_colours() => s.on(Color::AnsiValue(242)),
        Style::ModeLine | Style::CurrentDivider => s.with(Color::Black).on(Color::Grey),
        // Other windows' darker (236), so the current one stands out.
        Style::OtherModeLine | Style::Divider if has_256_colours() => s.on(Color::AnsiValue(236)),
        Style::OtherModeLine | Style::Divider => s.on(Color::DarkGrey),
        // The buttons on them: bold, on a block a little lighter (247 and
        // 239); with 16 colours, the next lighter of white, light grey and
        // dark grey.
        Style::ModeLineButton if has_256_colours() => {
            s.on(Color::AnsiValue(247)).attribute(Attribute::Bold)
        }
        Style::ModeLineButton => s
            .with(Color::Black)
            .on(Color::White)
            .attribute(Attribute::Bold),
        Style::OtherModeLineButton if has_256_colours() => {
            s.on(Color::AnsiValue(239)).attribute(Attribute::Bold)
        }
        Style::OtherModeLineButton => s
            .with(Color::Black)
            .on(Color::Grey)
            .attribute(Attribute::Bold),
        // One with nothing to do: no block, the symbol just showing.
        Style::ModeLineButtonOff if has_256_colours() => {
            s.with(Color::AnsiValue(248)).on(Color::AnsiValue(242))
        }
        Style::OtherModeLineButtonOff if has_256_colours() => {
            s.with(Color::AnsiValue(242)).on(Color::AnsiValue(236))
        }
        Style::ModeLineButtonOff => s.with(Color::DarkGrey).on(Color::Grey),
        Style::OtherModeLineButtonOff => s.on(Color::DarkGrey).attribute(Attribute::Dim),
        Style::Selected | Style::MenuSelected => s.attribute(Attribute::Reverse),
        // Where searches look: a grey (239), brighter than the other
        // windows' mode lines (the user's, 2026-12-31), behind the text's own colours; with 16,
        // the dark grey, comments in it the light grey, as they're dark grey
        // too.
        // A diff's changes: a dark green (22) or red (52) behind the text's
        // colours; with 16, whose dark green and red would hide text of
        // those colours, the text green or red instead.
        Style::Diff(t, k) => {
            let text = k.and_then(|k| look(Style::Kind(k))).unwrap_or(s);
            let tinted = match (has_256_colours(), t) {
                (true, Tint::Added) => text.on(Color::AnsiValue(22)),
                (true, _) => text.on(Color::AnsiValue(52)),
                (false, Tint::Added) => s.with(Color::Green),
                (false, _) => s.with(Color::Red),
            };
            struck(tinted, t)
        }
        // Change marks: the same, and a dark gold (136) where they do both,
        // as 58, the cube's dark yellow, looks grey;
        // with 16, only a column, so behind the text: dark green, red or
        // yellow.
        Style::ChangeMark(t, k) => {
            let text = k.and_then(|k| look(Style::Kind(k))).unwrap_or(s);
            text.on(match (has_256_colours(), t) {
                (true, Tint::Added) => Color::AnsiValue(22),
                (true, Tint::Changed) => Color::AnsiValue(136),
                (true, _) => Color::AnsiValue(52),
                (false, Tint::Added) => Color::DarkGreen,
                (false, Tint::Changed) => Color::DarkYellow,
                (false, _) => Color::DarkRed,
            })
        }
        // Drawn above, as all themes do.
        Style::ChangeHalves(..) | Style::LineNumberChange(..) => s,
        // The scroll marker: the other windows' buttons' grey (239), a step
        // from the dividers; with 16, the dark grey.
        Style::ScrollMarker(k) => {
            let text = k.and_then(|k| look(Style::Kind(k))).unwrap_or(s);
            match has_256_colours() {
                true => text.on(Color::AnsiValue(239)),
                false => text.on(Color::DarkGrey),
            }
        }
        Style::SearchScope(k) => {
            let text = k.and_then(|k| look(Style::Kind(k))).unwrap_or(s);
            match (has_256_colours(), k) {
                (true, _) => text.on(Color::AnsiValue(239)),
                (false, Some(Kind::Comment | Kind::Markup)) => {
                    s.with(Color::Grey).on(Color::DarkGrey)
                }
                (false, _) => text.on(Color::DarkGrey),
            }
        }
        // The find box's matches: black on a light orange (215 of the
        // 256, else the theme's dark yellow), as VS Code's are orange, and
        // to be read on any theme.
        Style::Found(_) if has_256_colours() => s.with(Color::Black).on(Color::AnsiValue(215)),
        Style::Found(_) => s.with(Color::Black).on(Color::DarkYellow),
        // What it replaced: black on a soft green (151), as a diff shows
        // what's added, else the theme's dark green.
        Style::Replaced(_) if has_256_colours() => s.with(Color::Black).on(Color::AnsiValue(151)),
        Style::Replaced(_) => s.with(Color::Black).on(Color::DarkGreen),
        Style::FindBox | Style::FindField | Style::FindOn | Style::FindButton => return None,
        // The find box's count: on the text's own background.
        Style::FindCount | Style::FindPlaceholder => return None,
        // Between the theme's background and the mode line's grey.
        Style::Menu if has_256_colours() => s.on(Color::AnsiValue(235)),
        Style::Menu => return None,
        Style::MenuKey if has_256_colours() => s
            .with(Color::DarkYellow)
            .on(Color::AnsiValue(235))
            .attribute(Attribute::Bold),
        Style::MenuKey => s.with(Color::DarkYellow).attribute(Attribute::Bold),
        Style::Kind(k) => match k {
            Kind::Keyword => s.with(Color::DarkYellow),
            Kind::Type => s.with(Color::DarkCyan),
            Kind::Function => s.with(Color::Blue),
            Kind::Comment => s.with(Color::DarkGrey),
            Kind::String => s.with(Color::DarkGreen),
            Kind::Number | Kind::Constant => s.with(Color::DarkMagenta),
            Kind::Operator | Kind::Punctuation => return None,
            Kind::Heading => s.with(Color::DarkYellow).attribute(Attribute::Bold),
            Kind::Emphasis => s.attribute(Attribute::Italic),
            Kind::Strong => s.attribute(Attribute::Bold),
            Kind::Code => s.with(Color::DarkCyan),
            Kind::Link => s.with(Color::Blue).attribute(Attribute::Underlined),
            Kind::Quote => s.attribute(Attribute::Italic),
            Kind::Strikethrough => s.attribute(Attribute::CrossedOut),
            Kind::Markup => s.with(Color::DarkGrey),
            // A diff's lines, as git colours them.
            Kind::Added => s.with(Color::Green),
            Kind::Removed => s.with(Color::Red),
            // A changed line's mark.
            Kind::Changed => s.with(Color::Yellow),
        },
    })
}

/// What the terminal currently shows, so only changed rows are redrawn.
#[derive(Default)]
struct Screen {
    rows: Vec<Row>,
    size: (u16, u16),
    /// The cursor shape set, once one has been.
    shape: Option<CursorShape>,
}

impl Screen {
    fn invalidate(&mut self) {
        self.rows.clear();
    }

    fn draw(&mut self, out: &mut impl Write, frame: &Frame) -> io::Result<()> {
        if self.size != (frame.width, frame.height) || self.rows.is_empty() {
            queue!(out, Clear(ClearType::All))?;
            self.rows = vec![Row::default(); frame.rows.len()];
            // Force every row to be drawn.
            for r in &mut self.rows {
                r.spans.push(zilch_core::Span {
                    col: u16::MAX,
                    text: String::new(),
                    style: Style::Text,
                });
            }
            self.size = (frame.width, frame.height);
        }
        queue!(out, cursor::Hide)?;
        for (y, row) in frame.rows.iter().enumerate() {
            if self.rows.get(y) == Some(row) {
                continue;
            }
            queue!(
                out,
                cursor::MoveTo(0, y as u16),
                Clear(ClearType::CurrentLine)
            )?;
            // The cursor's line shaded, behind what has no background.
            // The menus' shade: of the terminal's background where its
            // colours are known (the user's, 2026-12-31), else grey 235.
            let shade = match scheme::shades() {
                Some(shades) => Some(colour(shades.menu.back)),
                None => has_256_colours().then_some(Color::AnsiValue(235)),
            };
            let band = row.band.zip(shade);
            let shade = shade.unwrap_or(Color::Reset);
            if let Some(((from, to), _)) = band {
                let blank = " ".repeat(to.saturating_sub(from) as usize);
                queue!(
                    out,
                    cursor::MoveTo(from, y as u16),
                    PrintStyledContent(ContentStyle::new().on(shade).apply(blank))
                )?;
            }
            for span in &row.spans {
                // Explicit positioning before every span: non-ASCII characters
                // each have their own span, so a terminal that draws one at an
                // unexpected width can't shift what follows.
                queue!(out, cursor::MoveTo(span.col, y as u16))?;
                // A divider between panes is a shaded column, where the shade
                // shows the side that's lit.
                let blank;
                let text = match span.style {
                    Style::Divider | Style::CurrentDivider => {
                        blank = " ".repeat(span.text.chars().count());
                        blank.as_str()
                    }
                    Style::ChangeHalves(Some(_), _) => "▀",
                    Style::ChangeHalves(None, _) => "▄",
                    _ => span.text.as_str(),
                };
                let mut look = look(span.style);
                if let Some(((from, to), _)) = band
                    && (from..to).contains(&span.col)
                {
                    let mut s = look.unwrap_or_default();
                    if s.background_color.is_none() {
                        s.background_color = Some(shade);
                    }
                    look = Some(s);
                }
                match look {
                    Some(style) => queue!(out, PrintStyledContent(style.apply(text)))?,
                    None => queue!(out, Print(&span.text))?,
                }
            }
            if let Some(r) = self.rows.get_mut(y) {
                *r = row.clone();
            }
        }
        if self.shape != Some(frame.cursor_shape) {
            // Not until a map asks for one: the terminal's own till then.
            if self.shape.is_some() || frame.cursor_shape != CursorShape::Default {
                let style = match frame.cursor_shape {
                    CursorShape::Default => cursor::SetCursorStyle::DefaultUserShape,
                    CursorShape::Block => cursor::SetCursorStyle::SteadyBlock,
                    CursorShape::Bar => cursor::SetCursorStyle::SteadyBar,
                    CursorShape::Underline => cursor::SetCursorStyle::SteadyUnderScore,
                    CursorShape::BlinkingBlock => cursor::SetCursorStyle::BlinkingBlock,
                    CursorShape::BlinkingBar => cursor::SetCursorStyle::BlinkingBar,
                    CursorShape::BlinkingUnderline => cursor::SetCursorStyle::BlinkingUnderScore,
                };
                queue!(out, style)?;
            }
            self.shape = Some(frame.cursor_shape);
        }
        queue!(
            out,
            cursor::MoveTo(frame.cursor.0, frame.cursor.1),
            cursor::Show
        )?;
        out.flush()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_needs_a_terminal_that_shows_a_screen() {
        use super::full_screen;
        assert!(full_screen(Some("xterm-256color"), true).is_ok());
        assert!(full_screen(None, true).is_ok(), "Windows sets no TERM");
        assert!(
            full_screen(Some("dumb"), true)
                .unwrap_err()
                .contains("TERM is dumb")
        );
        let piped = full_screen(Some("xterm"), false).unwrap_err();
        assert!(piped.contains("isn't a terminal"), "{piped}");
    }

    #[test]
    fn tilde_is_the_home_folder() {
        use super::home;
        use std::path::PathBuf;
        let Some(dir) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) else {
            return;
        };
        let dir = PathBuf::from(dir);
        assert_eq!(home("~/x/y"), dir.join("x/y"));
        assert_eq!(home("~"), dir.join(""));
        assert_eq!(home("~x"), PathBuf::from("~x"));
        assert_eq!(home("a/~/b"), PathBuf::from("a/~/b"));
    }

    /// `bdg`: a file as git has it, from this checkout, if it is one.
    #[test]
    fn git_shows_a_file_as_it_has_it() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let checkout = std::process::Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(dir)
            .output()
            .is_ok_and(|o| o.status.success());
        if !checkout {
            return;
        }
        let toml = super::git_show(&dir.join("Cargo.toml"), 0).expect("HEAD's");
        assert!(String::from_utf8_lossy(&toml).contains("name = \"zilch-term\""));
        let none = super::git_show(&dir.join("none.txt"), 0).unwrap_err();
        assert!(none.message.contains("none.txt"), "{}", none.message);
        assert!(!none.message.starts_with("fatal"), "{}", none.message);
        // The commit HEAD is, first in the history back by first parents.
        let toml = dir.join("Cargo.toml");
        let head = super::git(&toml, &["rev-parse", "HEAD~0"]).expect("HEAD");
        let head = String::from_utf8_lossy(&head).trim().to_string();
        assert_eq!(head.len(), 40, "{head}");
        let args = ["rev-list", "--first-parent", "--max-count=1000", "HEAD"];
        let log = super::git(&toml, &args).expect("the history");
        assert_eq!(
            String::from_utf8_lossy(&log).lines().next(),
            Some(head.as_str())
        );
        // The commits that changed it, with its name in the repository
        // then, at which it can be read.
        let log = super::git_log(&toml).expect("its commits");
        let last = log.first().expect("one at least");
        assert_eq!(last.in_repo, "crates/zilch-term/Cargo.toml");
        assert!(!last.subject.is_empty());
        let at = format!("{}:{}", last.commit, last.in_repo);
        let then = super::git(&toml, &["show", &at]).expect("then");
        assert!(String::from_utf8_lossy(&then).contains("zilch-term"));
    }

    /// A merge has no name of the file: the one after it's, or before.
    #[test]
    fn git_log_gives_each_commit_the_file_s_name() {
        let out = "\0c3\tRenamed\n\nb/new.rs\n\0c2\tMerge\n\0c1\tFirst: a\ttab\n\nold.rs\n";
        let log = super::parse_git_log(out);
        let got: Vec<_> = (log.iter())
            .map(|c| (c.commit.as_str(), c.subject.as_str(), c.in_repo.as_str()))
            .collect();
        assert_eq!(
            got,
            [
                ("c3", "Renamed", "b/new.rs"),
                ("c2", "Merge", "old.rs"),
                ("c1", "First: a\ttab", "old.rs"),
            ]
        );
        assert!(super::parse_git_log("").is_empty());
    }

    #[test]
    fn window_lines_are_a_number() {
        assert_eq!(super::lines(Some("1".into())), Ok(1));
        assert_eq!(super::lines(Some("10".into())), Ok(10));
        for bad in [None, Some("0"), Some("-1"), Some("a.txt"), Some("")] {
            assert!(super::lines(bad.map(String::from)).is_err());
        }
        let o = super::parse_args(words("--window-lines 10 a.txt --window-lines 5")).unwrap();
        assert_eq!((o.window_lines, o.files), (5, words("a.txt")));
        assert_eq!(
            super::write_defaults(&o.saveable),
            "--window-lines 10\n--window-lines 5\n"
        );
    }

    fn words(s: &str) -> Vec<String> {
        s.split_whitespace().map(String::from).collect()
    }

    /// The defaults file: an option a line, with its value after it.
    #[test]
    fn defaults_are_read_and_written() {
        let text =
            "# mine\n\n--bindings new\n--no-mouse\n  --macros   m.json \n--session /a b/s.zil\n";
        assert_eq!(
            super::read_defaults(text),
            [
                "--bindings",
                "new",
                "--no-mouse",
                "--macros",
                "m.json",
                "--session",
                "/a b/s.zil"
            ]
        );
        let options = super::parse_args(words("--bindings default --readonly --no-mouse")).unwrap();
        let text = super::write_defaults(&options.saveable);
        assert_eq!(text, "--bindings default\n--readonly\n--no-mouse\n");
        assert_eq!(
            super::read_defaults(&text),
            words("--bindings default --readonly --no-mouse")
        );
        // Files are saved with their full paths.
        let options = super::parse_args(words("--macros m.json --bindings mine.md")).unwrap();
        let text = super::write_defaults(&options.saveable);
        let here = std::env::current_dir().unwrap();
        let full = |f: &str| here.join(f).to_string_lossy().into_owned();
        assert_eq!(
            text,
            format!(
                "--macros {}\n--bindings {}\n",
                full("m.json"),
                full("mine.md")
            )
        );
        // Not saved: files, and what's only for one run.
        // --initial-edit-mode, with = or without, saved as given.
        for given in ["--initial-edit-mode=insert", "--initial-edit-mode insert"] {
            let options = super::parse_args(words(given)).unwrap();
            assert_eq!(options.initial_edit_mode.as_deref(), Some("insert"));
            let text = super::write_defaults(&options.saveable);
            assert_eq!(text, "--initial-edit-mode insert\n");
        }
        // After --, a file's name with = in it is a file.
        let options = super::parse_args(words("-- --a=b")).unwrap();
        assert_eq!(options.files, ["--a=b"]);
        let options = super::parse_args(words("--recover a.txt --readonly")).unwrap();
        assert_eq!(options.saveable, [("--readonly".to_string(), None)]);
        assert_eq!(options.files, ["a.txt"]);
    }

    /// The help gives each setting's default, and says which are saved.
    #[test]
    fn the_help_gives_the_defaults() {
        let own = super::usage("the page keys", "F1 or Alt+?", &[]);
        assert!(!own.contains("DEFAULT_"), "{own}");
        assert!(
            own.contains("start Zilch and press F1 or Alt+?.\n"),
            "{own}"
        );
        assert!(
            own.contains("\n\n        Default/Current: --mouse\n"),
            "{own}"
        );
        assert!(own.contains("Default/Current: --no-readonly\n"), "{own}");
        let saved = super::usage(
            "the page keys",
            "F1 or Alt+?",
            &words("--no-mouse --no-popup-menu"),
        );
        assert!(saved.contains("Default: --mouse\n        Current: --no-mouse\n"));
        assert!(
            saved.contains("Default: --popup-menu\n        Current: --no-popup-menu\n"),
            "{saved}"
        );
        assert!(saved.lines().all(|l| l.chars().count() <= 80), "{saved}");
    }

    /// Options given come after those saved, and override them.
    #[test]
    fn options_given_override_the_defaults() {
        let saved = "--readonly --no-mouse --no-popup-menu --no-cross-lines --no-session";
        let o = super::parse_args(words(saved)).unwrap();
        assert!(o.readonly && !o.mouse && !o.cross_lines && o.session.is_none());
        assert!(!o.menus);
        let given = " --no-readonly --mouse --popup-menu --cross-lines --session s.zil";
        let o = super::parse_args(words(&(saved.to_string() + given))).unwrap();
        assert!(!o.readonly && o.mouse && o.cross_lines);
        assert_eq!(o.session, Some("s.zil".into()));
        assert!(o.menus);
        assert!(super::parse_args(words("--defaults")).is_err());
    }

    #[test]
    fn base64() {
        assert_eq!(super::base64(b""), "");
        assert_eq!(super::base64(b"f"), "Zg==");
        assert_eq!(super::base64(b"fo"), "Zm8=");
        assert_eq!(super::base64(b"foo"), "Zm9v");
        assert_eq!(super::base64("é".as_bytes()), "w6k=");
    }
}
