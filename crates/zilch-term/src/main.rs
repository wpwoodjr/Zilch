//! `zilch`: the terminal front end (architecture-plan.md section 4).

mod checkpoint;
mod input;
mod keytest;
mod save;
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
    Button, CursorShape, Editor, Frame, IoError, IoErrorKind, Kind, Mouse, MouseKind, Request,
    Response, Row, Style,
};

const USAGE: &str = "usage: zilch [OPTIONS] [FILE,FILE,... ...]

FILE,FILE,... share a page, a window each (at least 4 lines; files that
don't fit go on the next page). Each word starts a new page, so zilch *
puts each file on a page of its own: PAGE_KEYS go through them. Files are
read when their page is first shown. Folders are skipped.

With no files, Zilch restores the session saved when it last exited in
this folder (in .USERNAME.zil).

COMMAND | zilch shows what COMMAND writes, as it arrives, in readonly mode.
A FILE of - is the same, to open other files with it.

Options:
  --bindings NAME     Use the built-in key bindings NAME (default; og-zilch,
                      the original's; or new, still being written), or the
                      bindings file NAME, instead of ~/.config/zilch/zilch.md or, without that,
                      default (see bindings/README.md).
  --no-cross-lines    Deleting and word moves stop at line ends.
  --recover           Open files from their checkpoints (.~FILE), left by a
                      session that ended without saving.
  --session FILE      Restore and save the session in FILE instead.
  --no-session        Don't restore or save a session.
  --no-mouse          Leave the mouse to the terminal. (With the mouse, hold
                      Shift to select text the terminal's way.)
  --no-popup-menu     Don't pop up menus of the keys that can follow; they
                      open only when asked for (new's Alt+C, or ≡).
  --popup-menu-delay MS
                      Pop them up after MS milliseconds, instead of the
                      time the bindings give (750 in new).
  --macros FILE       The keyboard macro file for xw, xg and start-up,
                      instead of ~/.config/zilch/macros.json.
  --init FILE         Run the keys in FILE at start-up, written as in a
                      bindings file: ^M for Return, \\40 for a space,
                      # for comments.
  --test-keys FILE    Ask for each key in turn, those the bindings use first,
                      to find which ones this terminal and system pass on,
                      keeping the results in FILE. With the same FILE again,
                      it goes on from there.
  -h, --help          Show this, and the keys of the bindings Zilch would
                      start with: with --bindings NAME, that set's.
  -V, --version       Show the version.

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
}

fn parse_args() -> Result<Options, String> {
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
    let mut help = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            // Shown once the bindings are known, as --bindings can follow.
            "-h" | "--help" => help = true,
            "-V" | "--version" => {
                println!("zilch {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            "--bindings" => {
                bindings = Some(args.next().ok_or("--bindings needs a name or a file")?)
            }
            "--cross-lines" => cross_lines = true,
            "--no-cross-lines" => cross_lines = false,
            "--recover" => recover = true,
            "--session" => {
                session = Some(args.next().ok_or("--session needs a file")?.into());
            }
            "--no-session" => session = None,
            "--no-mouse" => mouse = false,
            "--no-popup-menu" => menus = MenuPopUp::Never,
            "--popup-menu-delay" => menus = MenuPopUp::After(milliseconds(args.next())?),
            "--macros" => macros = Some(args.next().ok_or("--macros needs a file")?.into()),
            "--init" => init = Some(args.next().ok_or("--init needs a file")?),
            "--test-keys" => {
                test_keys = Some(args.next().ok_or("--test-keys needs a file")?.into());
            }
            "--" => files.extend(args.by_ref()),
            // `-` is standard input, and `-,b` that and a file.
            s if s.starts_with('-') && s != "-" && !s.starts_with("-,") => {
                return Err(format!("unknown option {s}"));
            }
            _ => files.push(a),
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
    })
}

/// What `--popup-menu-delay` is given.
fn milliseconds(arg: Option<String>) -> Result<u64, String> {
    arg.and_then(|a| a.parse().ok())
        .ok_or_else(|| "--popup-menu-delay needs a time in milliseconds, such as 1500".into())
}

fn main() {
    let mut options = match parse_args() {
        Ok(o) => o,
        Err(e) => {
            let usage = USAGE.replace("PAGE_KEYS", "the page keys");
            eprintln!("zilch: {e}\n{usage}");
            std::process::exit(2);
        }
    };
    if !options.help {
        take_standard_input(&mut options);
    }
    let (width, height) = terminal::size().unwrap_or((80, 24));
    let mut editor = Editor::new(width, height);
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
        // The page keys of the set chosen.
        let keys = editor.page_keys();
        let usage = USAGE.replace("PAGE_KEYS", keys.as_deref().unwrap_or("the page keys"));
        println!("{usage}\n\n{}", editor.help_text(width as usize));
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
        words.any(|f| f == zilch_core::STANDARD_INPUT)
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
    if *SUPPORTED.get_or_init(|| matches!(terminal::supports_keyboard_enhancement(), Ok(true))) {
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
    setup_terminal()?;
    let start = Instant::now();
    let mut out = io::stdout();
    let mut screen = Screen::default();
    let mut events = input::Events::default();
    editor.set_cross_lines(options.cross_lines);
    editor.set_menu_pop_up(options.menus);
    let now = || start.elapsed().as_millis() as u64;
    let (groups, folders) = file_groups(&options.files, |f| Path::new(f).is_dir());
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
        screen.draw(&mut out, &editor.render())?;
        let mut timeout = editor
            .next_wakeup()
            .map(|t| Duration::from_millis(t.saturating_sub(now())));
        // A command's output, and what's piped in, is looked for 20 times a
        // second; at once if there was more of it than fits between keys.
        if shell::running() || stdin::reading() {
            let poll = Duration::from_millis(if more { 0 } else { 50 });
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

/// Command-line words to file groups: commas separate the files of a group,
/// which share the screen, unless a file of that name exists. (Each group
/// will be a page: the reverse of the original, `EDIT.RAT:146-165`, as a
/// shell expands `*` into words.) Folders are left out (`zilch *`); also returns how many.
fn file_groups(words: &[String], is_folder: impl Fn(&str) -> bool) -> (Vec<Vec<String>>, usize) {
    let mut folders = 0;
    let groups = words
        .iter()
        .map(|w| {
            let files: Vec<String> = if Path::new(w).exists() || !w.contains(',') {
                vec![w.clone()]
            } else {
                w.split(',')
                    .filter(|f| !f.is_empty())
                    .map(String::from)
                    .collect()
            };
            files
                .into_iter()
                .filter(|f| {
                    let folder = is_folder(f);
                    folders += usize::from(folder);
                    !folder
                })
                .collect::<Vec<_>>()
        })
        .filter(|g| !g.is_empty())
        .collect();
    (groups, folders)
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
                    let result = std::fs::read(&path).map_err(|e| {
                        // Windows says "access denied" for a folder.
                        if Path::new(&path).is_dir() {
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
                    let p = Path::new(&path);
                    // The config folder for the macro file may not exist yet.
                    if let Some(dir) = config_dir()
                        && p.starts_with(&dir)
                    {
                        let _ = std::fs::create_dir_all(&dir);
                    }
                    let result = save::write_file(p, &bytes).map_err(io_error);
                    editor.handle_response(Response::FileWritten { id, result });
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
    fn menu_delays_are_milliseconds() {
        assert_eq!(super::milliseconds(Some("0".into())), Ok(0));
        assert_eq!(super::milliseconds(Some("1500".into())), Ok(1500));
        for bad in [None, Some("soon"), Some("-1"), Some("1.5"), Some("")] {
            assert!(super::milliseconds(bad.map(String::from)).is_err());
        }
    }

    #[test]
    fn commas_make_groups() {
        let words = ["a".to_string(), "b,c".to_string(), ",".to_string()];
        let (groups, folders) = super::file_groups(&words, |_| false);
        assert_eq!(
            groups,
            [
                vec!["a".to_string()],
                vec!["b".to_string(), "c".to_string()]
            ]
        );
        assert_eq!(folders, 0);
    }

    #[test]
    fn folders_are_skipped() {
        let words = [
            "dir".to_string(),
            "a,dir2,b".to_string(),
            "dir3,dir4".to_string(),
        ];
        let (groups, folders) = super::file_groups(&words, |f| f.starts_with("dir"));
        assert_eq!(groups, [vec!["a".to_string(), "b".to_string()]]);
        assert_eq!(folders, 4);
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

/// How each style looks, in the terminal theme's own 16 colours, so it
/// follows the theme (`None` is the theme's plain text); the mode line is
/// darker where the terminal has 256 colours. Colour themes (plan section
/// 10) would replace this table.
fn look(style: Style) -> Option<ContentStyle> {
    let s = ContentStyle::new();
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
        Style::ModeLine if has_256_colours() => s.on(Color::AnsiValue(240)),
        Style::ModeLine => s.on(Color::DarkGrey),
        // Other windows' a little darker (236), so the current one stands
        // out; else the same grey, dimmed.
        Style::OtherModeLine if has_256_colours() => s.on(Color::AnsiValue(236)),
        Style::OtherModeLine => s.on(Color::DarkGrey).attribute(Attribute::Dim),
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
