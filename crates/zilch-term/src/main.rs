//! `zilch`: the terminal front end (architecture-plan.md section 4).

mod checkpoint;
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
use zilch_core::menu::MenuPopUp;
use zilch_core::{
    Button, CursorShape, Editor, FolderEntry, Frame, IoError, IoErrorKind, Kind, Mouse, MouseKind,
    Request, Response, Row, Style,
};

const USAGE: &str = "usage: zilch [OPTIONS] [FILE,FILE,... ...]

FILE,FILE,... share a page, a window each (files that don't fit go on the
next page: see --min-window-lines). Each word starts a new page, so zilch *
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
        The key bindings: a built-in set (default; og-zilch, the original
        Zilch's keys; or new, still being written) or a bindings file of
        your own (see bindings/README.md).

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

  --min-window-lines N
        Give each window at least N lines when several files share a page,
        here or opened together in Zilch; those that don't fit go on new
        pages. Windows can be made smaller afterwards.

        DEFAULT_WINDOW_LINES

  --min-pane-columns N
        Split a pane side by side only if each half gets at least N
        columns. Panes can be made narrower afterwards.

        DEFAULT_PANE_COLUMNS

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
        Whether command menus pop up by themselves, or open only when asked
        for (eg. ≡).

        DEFAULT_POPUP_MENU

  --popup-menu-delay MS
        Pop them up after MS milliseconds, instead of the time the bindings
        give.

        DEFAULT_DELAY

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

  --defaults OPTIONS
        Save OPTIONS as the defaults, then exit; alone, clear them. Zilch
        reads them before the options given, so those override them.

  -h, --help
        Show this. For the keys, start Zilch and press HELP_KEYS.

  -V, --version
        Show the version.

Languages and their templates come from mapping files: built in, and any
~/.config/zilch/maps/*.map (see maps/README.md).";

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
    /// When menus pop up (`--no-popup-menu`, `--popup-menu-delay`).
    menus: MenuPopUp,
    /// The macro file for `xw`, `xg` and start-up.
    macros: Option<std::path::PathBuf>,
    /// Keys to run at start-up.
    init: Option<String>,
    /// Test which keys arrive instead of starting, with the results here.
    test_keys: Option<std::path::PathBuf>,
    /// Files that exist start in readonly mode (`--readonly`).
    readonly: bool,
    /// The fewest lines a window gets when several files share a page.
    window_lines: usize,
    pane_columns: usize,
    /// The options given that `--defaults` can save, each with its value.
    saveable: Vec<(String, Option<String>)>,
}

/// The options and files in `words`: the saved defaults, then the command
/// line's, so those given override those saved.
fn parse_args(words: Vec<String>) -> Result<Options, String> {
    let mut files = Vec::new();
    let mut bindings = None;
    let mut cross_lines = true;
    let mut recover = false;
    let mut session = Some(session::default_path());
    let mut macros = config_dir().map(|d| d.join("macros.json"));
    let mut init = None;
    let mut test_keys = None;
    let mut mouse = true;
    let mut menus = MenuPopUp::AsBound;
    let mut readonly = false;
    let mut window_lines = zilch_core::windows::WINDOW_LINES;
    let mut pane_columns = zilch_core::panes::PANE_COLUMNS;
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
            "--popup-menu" => {
                menus = MenuPopUp::AsBound;
                Some(None)
            }
            "--no-popup-menu" => {
                menus = MenuPopUp::Never;
                Some(None)
            }
            "--popup-menu-delay" => {
                let ms = args.next();
                menus = MenuPopUp::After(milliseconds(ms.clone())?);
                Some(ms)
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
            "--min-window-lines" => {
                let n = args.next();
                window_lines = count(n.clone(), "--min-window-lines", "lines")?;
                Some(n)
            }
            "--min-pane-columns" => {
                let n = args.next();
                pane_columns = count(n.clone(), "--min-pane-columns", "columns")?;
                Some(n)
            }
            "--test-keys" => {
                test_keys = Some(value("a file")?.into());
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
        mouse,
        menus,
        readonly,
        window_lines,
        pane_columns,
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

/// What `--popup-menu-delay` is given.
fn milliseconds(arg: Option<String>) -> Result<u64, String> {
    arg.and_then(|a| a.parse().ok())
        .ok_or_else(|| "--popup-menu-delay needs a time in milliseconds, such as 1500".into())
}

/// What `--min-window-lines` or `--min-pane-columns` is given.
fn count(arg: Option<String>, option: &str, of: &str) -> Result<usize, String> {
    arg.and_then(|a| a.parse::<u16>().ok())
        .filter(|&n| n > 0)
        .map(usize::from)
        .ok_or_else(|| format!("{option} needs a number of {of}, 1 or more, such as 10"))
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
fn settings(o: &Options, menus: &str) -> [(&'static str, String); 11] {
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
    let popup = flag(
        o.menus != MenuPopUp::Never,
        "--popup-menu",
        "--no-popup-menu",
    );
    let delay = match o.menus {
        MenuPopUp::After(ms) => format!("{ms} ms"),
        _ => menus.to_string(),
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
        ("DEFAULT_WINDOW_LINES", o.window_lines.to_string()),
        ("DEFAULT_PANE_COLUMNS", o.pane_columns.to_string()),
        ("DEFAULT_MOUSE", flag(o.mouse, "--mouse", "--no-mouse")),
        ("DEFAULT_POPUP_MENU", popup),
        ("DEFAULT_DELAY", delay),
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

/// The help for the options, each setting with its default: the one the
/// saved defaults give, else Zilch's own.
/// `menus` is the bindings' time for menus to pop up, as the help says it.
fn usage(page_keys: &str, help_keys: &str, menus: &str, saved: &[String]) -> String {
    let own = parse_args(Vec::new()).expect("no options");
    let saved = parse_args(saved.to_vec()).unwrap_or_else(|_| parse_args(Vec::new()).unwrap());
    let mut text = USAGE
        .replace("PAGE_KEYS", page_keys)
        .replace("HELP_KEYS", help_keys);
    for ((mark, now), (_, theirs)) in settings(&saved, menus)
        .into_iter()
        .zip(settings(&own, menus))
    {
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
        let usage = usage(
            "the page keys",
            "the help key",
            "the time the bindings give",
            &saved.1,
        );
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
    if !options.help {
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
    if options.help {
        // The keys of the set chosen.
        let (keys, help) = (editor.page_keys(), editor.help_keys());
        let help = help.as_deref().unwrap_or("the help key");
        let menus = match editor.menu_delay() {
            Some(ms) => format!("{ms} ms, from the bindings"),
            None => "none: these bindings' menus don't pop up".into(),
        };
        let keys = keys.as_deref().unwrap_or("the page keys");
        let usage = usage(keys, help, &menus, &saved.1);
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
    editor.set_readonly_files(options.readonly);
    editor.set_window_lines(options.window_lines);
    editor.set_min_pane_columns(options.pane_columns);
    editor.set_menu_pop_up(options.menus);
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
        if scheme::changed() {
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
                    editor.handle_response(Response::FileRead { id, result });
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
                    editor.handle_response(Response::FileWritten { id, result });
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
                Request::Shell { log } => {
                    out.flush()?;
                    restore_terminal();
                    match log {
                        None => {
                            let result = shell::interactive();
                            setup_terminal()?;
                            if let Err(e) = result {
                                editor.set_message(&format!("Can't start a shell: {e}"));
                            }
                        }
                        Some(id) => {
                            let (text, result) = shell::interactive_logged();
                            setup_terminal()?;
                            editor.handle_response(Response::CommandOutput { id, text });
                            editor.handle_response(Response::CommandFinished { id, result });
                        }
                    }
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
                    editor.handle_response(Response::FileRead { id, result });
                }
                Request::SetClipboard(text) => {
                    // OSC 52, which most modern terminals accept (tmux needs
                    // `set -g set-clipboard on`).
                    queue!(
                        out,
                        Print(format!("\x1b]52;c;{}\x07", base64(text.as_bytes())))
                    )?;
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

#[cfg(test)]
mod tests {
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

    #[test]
    fn menu_delays_are_milliseconds() {
        assert_eq!(super::milliseconds(Some("0".into())), Ok(0));
        assert_eq!(super::milliseconds(Some("1500".into())), Ok(1500));
        for bad in [None, Some("soon"), Some("-1"), Some("1.5"), Some("")] {
            assert!(super::milliseconds(bad.map(String::from)).is_err());
        }
    }

    #[test]
    fn window_lines_and_pane_columns_are_numbers() {
        let lines =
            |n: Option<&str>| super::count(n.map(String::from), "--min-window-lines", "lines");
        assert_eq!(lines(Some("1")), Ok(1));
        assert_eq!(lines(Some("10")), Ok(10));
        for bad in [None, Some("0"), Some("-1"), Some("a.txt"), Some("")] {
            assert!(lines(bad).is_err());
        }
        let o = super::parse_args(words("--min-window-lines 10 a.txt --min-window-lines 5"));
        let o = o.unwrap();
        assert_eq!((o.window_lines, o.files), (5, words("a.txt")));
        assert_eq!(
            super::write_defaults(&o.saveable),
            "--min-window-lines 10\n--min-window-lines 5\n"
        );
        let o = super::parse_args(words("--min-pane-columns 30")).unwrap();
        assert_eq!(o.pane_columns, 30);
        assert!(super::parse_args(words("--window-lines 5")).is_err());
    }

    fn words(s: &str) -> Vec<String> {
        s.split_whitespace().map(String::from).collect()
    }

    /// The defaults file: an option a line, with its value after it.
    #[test]
    fn defaults_are_read_and_written() {
        let text = "# mine\n\n--bindings new\n--no-mouse\n  --popup-menu-delay   1500 \n--session /a b/s.zil\n";
        assert_eq!(
            super::read_defaults(text),
            [
                "--bindings",
                "new",
                "--no-mouse",
                "--popup-menu-delay",
                "1500",
                "--session",
                "/a b/s.zil"
            ]
        );
        let options =
            super::parse_args(words("--bindings og-zilch --readonly --no-mouse")).unwrap();
        let text = super::write_defaults(&options.saveable);
        assert_eq!(text, "--bindings og-zilch\n--readonly\n--no-mouse\n");
        assert_eq!(
            super::read_defaults(&text),
            words("--bindings og-zilch --readonly --no-mouse")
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
        let options = super::parse_args(words("--recover a.txt --readonly")).unwrap();
        assert_eq!(options.saveable, [("--readonly".to_string(), None)]);
        assert_eq!(options.files, ["a.txt"]);
    }

    /// The help gives each setting's default, and says which are saved.
    #[test]
    fn the_help_gives_the_defaults() {
        let own = super::usage("the page keys", "F1 or Alt+?", "750 ms", &[]);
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
            "750 ms",
            &words("--no-mouse --popup-menu-delay 1500"),
        );
        assert!(saved.contains("Default: --mouse\n        Current: --no-mouse\n"));
        assert!(saved.contains("Default: 750 ms\n        Current: 1500 ms\n"));
        assert!(saved.contains("Default/Current: --popup-menu\n"));
        assert!(saved.lines().all(|l| l.chars().count() <= 80), "{saved}");
    }

    /// Options given come after those saved, and override them.
    #[test]
    fn options_given_override_the_defaults() {
        let saved = "--readonly --no-mouse --no-popup-menu --no-cross-lines --no-session";
        let o = super::parse_args(words(saved)).unwrap();
        assert!(o.readonly && !o.mouse && !o.cross_lines && o.session.is_none());
        assert_eq!(o.menus, super::MenuPopUp::Never);
        let given = " --no-readonly --mouse --popup-menu --cross-lines --session s.zil";
        let o = super::parse_args(words(&(saved.to_string() + given))).unwrap();
        assert!(!o.readonly && o.mouse && o.cross_lines);
        assert_eq!(o.session, Some("s.zil".into()));
        assert_eq!(o.menus, super::MenuPopUp::AsBound);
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
    *ANSWER.get_or_init(|| {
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
fn colour(c: scheme::Rgb) -> Color {
    static ALL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let all = *ALL.get_or_init(|| {
        let colorterm = std::env::var("COLORTERM").unwrap_or_default();
        colorterm.contains("truecolor") || colorterm.contains("24bit")
    });
    match all {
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
fn look(style: Style) -> Option<ContentStyle> {
    let s = ContentStyle::new();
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
        // A grey (240 of the 256), else the theme's grey ("bright black");
        // either is quieter than reverse video.
        Style::ModeLine | Style::CurrentDivider if has_256_colours() => s.on(Color::AnsiValue(240)),
        Style::ModeLine | Style::CurrentDivider => s.on(Color::DarkGrey),
        // Other windows' a little darker (236), so the current one stands
        // out; else the same grey, dimmed.
        Style::OtherModeLine | Style::Divider if has_256_colours() => s.on(Color::AnsiValue(236)),
        Style::OtherModeLine | Style::Divider => s.on(Color::DarkGrey).attribute(Attribute::Dim),
        // The buttons on them: bold, on a block a little lighter (245 and
        // 239), else on the theme's light grey.
        Style::ModeLineButton if has_256_colours() => {
            s.on(Color::AnsiValue(245)).attribute(Attribute::Bold)
        }
        Style::ModeLineButton => s
            .with(Color::Black)
            .on(Color::Grey)
            .attribute(Attribute::Bold),
        Style::OtherModeLineButton if has_256_colours() => {
            s.on(Color::AnsiValue(239)).attribute(Attribute::Bold)
        }
        Style::OtherModeLineButton => s
            .with(Color::Black)
            .on(Color::Grey)
            .attribute(Attribute::Dim),
        // One with nothing to do: no block, the symbol just showing.
        Style::ModeLineButtonOff if has_256_colours() => {
            s.with(Color::AnsiValue(246)).on(Color::AnsiValue(240))
        }
        Style::OtherModeLineButtonOff if has_256_colours() => {
            s.with(Color::AnsiValue(242)).on(Color::AnsiValue(236))
        }
        Style::ModeLineButtonOff | Style::OtherModeLineButtonOff => {
            s.on(Color::DarkGrey).attribute(Attribute::Dim)
        }
        Style::Selected | Style::MenuSelected => s.attribute(Attribute::Reverse),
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
            Kind::Markup => s.with(Color::DarkGrey),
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
            self.rows = vec![Row { spans: vec![] }; frame.rows.len()];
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
            for span in &row.spans {
                // Explicit positioning before every span: non-ASCII characters
                // each have their own span, so a terminal that draws one at an
                // unexpected width can't shift what follows.
                queue!(out, cursor::MoveTo(span.col, y as u16))?;
                match look(span.style) {
                    Some(style) => {
                        queue!(out, PrintStyledContent(style.apply(span.text.as_str())))?
                    }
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
