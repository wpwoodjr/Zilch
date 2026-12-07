//! `zilch`: the terminal front end (architecture-plan.md section 4).

mod input;
mod save;

use crossterm::event::{
    self, DisableBracketedPaste, EnableBracketedPaste, Event, KeyboardEnhancementFlags,
    PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use crossterm::style::{Attribute, Print, SetAttribute};
use crossterm::terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{cursor, execute, queue};
use std::io::{self, Write};
use std::path::Path;
use std::time::{Duration, Instant};
use zilch_core::{Editor, Frame, IoError, IoErrorKind, Request, Response, Row, Style};

const USAGE: &str = "usage: zilch [--bindings FILE] [--no-cross-lines] [FILE]

Control mode:
  j k (Down Up) line, u i line keeping the column, h l (Left Right)
  character, p o word, m ends of line, Home End, t e start/end of file,
  n y screen, Page Down/Up, b g half screen, ^J ^K scroll, wt top of window.
  Digits give a repeat count. r redraw.
  Esc or ` insert mode; Space and Rubout also enter it; ~ overstrike mode;
  Insert enters insert mode; Delete deletes and enters insert mode.
  ^Z undo, ^Y redo. ^T write the file, wa write all modified files.
  Return exit (asks before discarding changes); ^Q write everything and exit.
Insert mode: type text; Esc or ` back to control mode, \\` types a backtick.
  ^H ^L ^K ^J and the arrows move, ^T ^P words, ^U kills to the start of the
  line, ^F deletes spaces, Insert switches to overstrike.
Prompts: ^D ^F ^H ^E move, ^U Rubout delete, ^B recalls, ^G aborts.";

struct Options {
    files: Vec<String>,
    bindings: Option<String>,
    cross_lines: bool,
}

fn parse_args() -> Result<Options, String> {
    let mut files = Vec::new();
    let mut bindings = None;
    let mut cross_lines = true;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "-h" | "--help" => {
                println!("{USAGE}");
                std::process::exit(0);
            }
            "-V" | "--version" => {
                println!("zilch {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            "--bindings" => bindings = Some(args.next().ok_or("--bindings needs a file")?),
            "--cross-lines" => cross_lines = true,
            "--no-cross-lines" => cross_lines = false,
            "--" => files.extend(args.by_ref()),
            s if s.starts_with('-') && s.len() > 1 => return Err(format!("unknown option {s}")),
            _ => files.push(a),
        }
    }
    Ok(Options {
        files,
        bindings,
        cross_lines,
    })
}

fn main() {
    let options = match parse_args() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("zilch: {e}\n{USAGE}");
            std::process::exit(2);
        }
    };
    let (width, height) = terminal::size().unwrap_or((80, 24));
    let mut editor = Editor::new(width, height);
    if let Some(path) = &options.bindings {
        match std::fs::read_to_string(path) {
            Ok(source) => {
                let dir = Path::new(path)
                    .parent()
                    .map(Path::to_path_buf)
                    .unwrap_or_default();
                let include = move |name: &str| {
                    let p = dir.join(name);
                    std::fs::read_to_string(&p)
                        .or_else(|_| std::fs::read_to_string(p.with_extension("bnd")))
                        .ok()
                };
                editor.load_bindings(path, &source, &include);
            }
            Err(e) => {
                eprintln!("zilch: can't read {path}: {e}");
                std::process::exit(2);
            }
        }
    }
    let warnings = editor.binding_warnings().to_vec();
    if let Err(e) = run(&mut editor, &options, &warnings) {
        restore_terminal();
        eprintln!("zilch: {e}");
        std::process::exit(1);
    }
    restore_terminal();
    for w in &warnings {
        eprintln!("zilch: {w}");
    }
}

fn setup_terminal() -> io::Result<()> {
    terminal::enable_raw_mode()?;
    let mut out = io::stdout();
    execute!(out, EnterAlternateScreen, EnableBracketedPaste)?;
    // The kitty keyboard protocol tells Esc apart from escape sequences and
    // reports Ctrl-Shift-Z (plan section 4).
    let kitty = matches!(terminal::supports_keyboard_enhancement(), Ok(true));
    if kitty {
        execute!(
            out,
            PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES)
        )?;
    }
    KITTY.store(kitty, std::sync::atomic::Ordering::Relaxed);
    Ok(())
}

static KITTY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn restore_terminal() {
    let mut out = io::stdout();
    if KITTY.swap(false, std::sync::atomic::Ordering::Relaxed) {
        let _ = execute!(out, PopKeyboardEnhancementFlags);
    }
    let _ = execute!(
        out,
        DisableBracketedPaste,
        SetAttribute(Attribute::Reset),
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
    setup_terminal()?;
    let start = Instant::now();
    let mut out = io::stdout();
    let mut screen = Screen::default();
    editor.set_cross_lines(options.cross_lines);
    editor.open_files(&options.files);
    if !warnings.is_empty() && editor.message().is_empty() {
        editor.set_message(&format!(
            "{} problems in the bindings files; listed when Zilch exits.",
            warnings.len()
        ));
    }
    loop {
        if !service(editor, &mut screen, &mut out)? {
            return Ok(());
        }
        screen.draw(&mut out, &editor.render())?;
        let timeout = editor
            .next_wakeup()
            .map(|t| Duration::from_millis(t.saturating_sub(start.elapsed().as_millis() as u64)));
        let ready = match timeout {
            Some(t) => event::poll(t)?,
            None => true,
        };
        if !ready {
            editor.handle_tick(start.elapsed().as_millis() as u64);
            continue;
        }
        match event::read()? {
            Event::Key(k) => {
                for key in input::convert(k) {
                    editor.handle_key(key);
                }
            }
            Event::Paste(text) => editor.handle_paste(&text),
            Event::Resize(w, h) => {
                editor.handle_resize(w, h);
                screen.invalidate();
            }
            _ => {}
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
                    let result = std::fs::read(&path).map_err(io_error);
                    editor.handle_response(Response::FileRead { id, result });
                }
                Request::WriteFile { id, path, bytes } => {
                    let result = save::write_file(Path::new(&path), &bytes).map_err(io_error);
                    editor.handle_response(Response::FileWritten { id, result });
                }
                Request::Redraw => screen.invalidate(),
                Request::Bell => {
                    queue!(out, Print('\x07'))?;
                }
                Request::Exit => return Ok(false),
            }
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

/// What the terminal currently shows, so only changed rows are redrawn.
#[derive(Default)]
struct Screen {
    rows: Vec<Row>,
    size: (u16, u16),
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
                let reverse = span.style == Style::ModeLine;
                if reverse {
                    queue!(out, SetAttribute(Attribute::Reverse))?;
                }
                queue!(out, Print(&span.text))?;
                if reverse {
                    queue!(out, SetAttribute(Attribute::NoReverse))?;
                }
            }
            if let Some(r) = self.rows.get_mut(y) {
                *r = row.clone();
            }
        }
        queue!(
            out,
            cursor::MoveTo(frame.cursor.0, frame.cursor.1),
            cursor::Show
        )?;
        out.flush()
    }
}
