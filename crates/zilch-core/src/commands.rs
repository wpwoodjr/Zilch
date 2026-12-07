//! Built-in commands, by name (the bodies of the original's `KEY1.BND`).
//!
//! Each command says how it uses a repeat count, as in the original: most
//! simply repeat, some take the count as an argument, some ignore it.

use crate::editor::Editor;
use crate::requests::Request;

#[derive(Debug, PartialEq, Eq)]
pub struct CommandError(pub String);

impl CommandError {
    /// An error with no message: just the bell.
    pub fn bell() -> Self {
        CommandError(String::new())
    }

    pub fn msg(m: impl Into<String>) -> Self {
        CommandError(m.into())
    }
}

pub type CommandResult = Result<(), CommandError>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CountRule {
    /// Run the command count times, stopping at the first error.
    Repeat,
    /// Run once; the command reads the count itself.
    Argument,
    /// Run once.
    Ignore,
}

pub struct Command {
    pub name: &'static str,
    pub count: CountRule,
    pub run: fn(&mut Editor) -> CommandResult,
}

pub fn find(name: &str) -> Option<&'static Command> {
    COMMANDS.iter().find(|c| c.name == name)
}

use CountRule::*;

macro_rules! commands {
    ($($name:literal, $count:expr, $run:expr;)*) => {
        pub static COMMANDS: &[Command] = &[
            $(Command { name: $name, count: $count, run: $run },)*
        ];
    };
}

commands! {
    // Handled by the dispatcher; listed so bindings files can name it.
    "repeat_count", Ignore, |_| Err(CommandError::bell());
    "redraw", Ignore, redraw;
    "exit", Ignore, Editor::exit_command;
    "write_current_buffer", Ignore, Editor::write_current_buffer;
    "goto_beginning_of_file", Ignore, goto_beginning_of_file;
    "goto_last_lines_of_file", Ignore, goto_last_lines_of_file;
    "previous_character", Repeat, previous_character;
    "next_character", Repeat, next_character;
    "previous_line", Repeat, scroll_previous_line;
    "next_line", Repeat, scroll_next_line;
    "scroll_one_line_down", Repeat, scroll_one_line_down_command;
    "scroll_one_line_up", Repeat, scroll_one_line_up_command;
    "previous_half_screen", Repeat, previous_half_screen;
    "next_half_screen", Repeat, next_half_screen;
    "previous_screen", Repeat, previous_screen;
    "next_screen", Repeat, next_screen;
    "ends_of_line", Repeat, ends_of_line;
    "beginning_of_window", Ignore, beginning_of_window;
    // Named in the original but left unbound there (KEY1.BND:492-497).
    "beginning_of_line", Ignore, beginning_of_line_command;
    "end_of_line", Ignore, end_of_line_command;
    "goto_end_of_file", Ignore, goto_end_of_file;
    "delete_next_character", Repeat, delete_next_character;
}

// ---- Movement, after the original's EDFUNC.RAT ----------------------------
//
// The original counted positions from 1 and kept hidden newlines after the
// end of every buffer. Here positions count from 0 and `Text::eol` returns
// the end of the text on the last line, which gives the same results.

fn redraw(e: &mut Editor) -> CommandResult {
    e.request(Request::Redraw);
    Ok(())
}

fn previous_character(e: &mut Editor) -> CommandResult {
    let p = e.text().prev_grapheme(e.dot());
    e.set_dot(p);
    Ok(())
}

fn next_character(e: &mut Editor) -> CommandResult {
    let p = e.text().next_grapheme(e.dot());
    e.set_dot(p);
    Ok(())
}

fn next_line(e: &mut Editor) {
    let t = e.text();
    let p = (t.eol(e.dot()) + 1).min(t.len());
    e.set_dot(p);
}

fn previous_line(e: &mut Editor) {
    let t = e.text();
    let p = t.bol(t.bol(e.dot()).saturating_sub(1));
    e.set_dot(p);
}

fn beginning_of_line(e: &mut Editor) {
    let p = e.text().bol(e.dot());
    e.set_dot(p);
}

fn end_of_line(e: &mut Editor) {
    let p = e.text().eol(e.dot());
    e.set_dot(p);
}

fn is_bol(e: &Editor) -> bool {
    let d = e.dot();
    d == 0 || e.text().char_at(d - 1) == Some('\n')
}

/// Makes the line containing dot the top line of the window.
fn line_to_top_of_window(e: &mut Editor) {
    let p = e.text().bol(e.dot());
    e.set_top(p);
}

fn scroll_next_line(e: &mut Editor) -> CommandResult {
    next_line(e);
    if !e.dot_is_visible() {
        scroll_one_line_up(e);
    }
    Ok(())
}

fn scroll_previous_line(e: &mut Editor) -> CommandResult {
    previous_line(e);
    if !e.dot_is_visible() {
        scroll_one_line_down(e);
    }
    Ok(())
}

/// Moves the text up one line in the window (the top line scrolls off).
fn scroll_one_line_up(e: &mut Editor) {
    let t = e.text();
    let next = (t.eol(e.top()) + 1).min(t.len());
    let p = t.bol(next);
    e.set_top(p);
}

/// Moves the text down one line in the window.
fn scroll_one_line_down(e: &mut Editor) {
    let t = e.text();
    let p = t.bol(t.bol(e.top()).saturating_sub(1));
    e.set_top(p);
}

fn scroll_one_line_down_command(e: &mut Editor) -> CommandResult {
    scroll_one_line_down(e);
    if !e.dot_is_visible() {
        previous_line(e);
    }
    Ok(())
}

fn scroll_one_line_up_command(e: &mut Editor) -> CommandResult {
    scroll_one_line_up(e);
    if !e.dot_is_visible() {
        next_line(e);
    }
    Ok(())
}

fn next_half_screen(e: &mut Editor) -> CommandResult {
    let n = e.window_height().div_ceil(2);
    for _ in 0..n {
        next_line(e);
    }
    if !e.dot_is_visible() {
        let dot = e.dot();
        e.set_dot(e.top());
        for _ in 0..n {
            next_line(e);
        }
        line_to_top_of_window(e);
        e.set_dot(dot);
    }
    Ok(())
}

fn backup_lines(e: &mut Editor, n: usize) {
    for _ in 0..n {
        previous_line(e);
    }
    if !e.dot_is_visible() {
        let dot = e.dot();
        e.set_dot(e.top());
        for _ in 0..n {
            previous_line(e);
        }
        line_to_top_of_window(e);
        e.set_dot(dot);
    }
}

fn previous_half_screen(e: &mut Editor) -> CommandResult {
    let n = e.window_height().div_ceil(2);
    backup_lines(e, n);
    Ok(())
}

fn previous_screen(e: &mut Editor) -> CommandResult {
    let n = e.window_height().saturating_sub(1);
    backup_lines(e, n);
    Ok(())
}

/// The first `n` brings the cursor's line to the top of the window; after
/// that, each `n` moves down a screen.
fn next_screen(e: &mut Editor) -> CommandResult {
    let t = e.dot();
    beginning_of_line(e);
    if e.dot() == e.top() {
        for _ in 1..e.window_height() {
            next_line(e);
        }
    } else {
        e.set_dot(t);
    }
    line_to_top_of_window(e);
    Ok(())
}

fn goto_beginning_of_file(e: &mut Editor) -> CommandResult {
    e.set_dot(0);
    line_to_top_of_window(e);
    Ok(())
}

/// Shows the last screenful of the file, with the cursor on its top line.
fn goto_last_lines_of_file(e: &mut Editor) -> CommandResult {
    let end = e.text().len();
    e.set_dot(end);
    let p = e.text().prev_grapheme(end);
    e.set_dot(p);
    beginning_of_line(e);
    for _ in 1..e.window_height() {
        previous_line(e);
    }
    line_to_top_of_window(e);
    Ok(())
}

/// Moves the cursor to the top line of the window (`wt`).
fn beginning_of_window(e: &mut Editor) -> CommandResult {
    e.set_dot(e.top());
    Ok(())
}

fn beginning_of_line_command(e: &mut Editor) -> CommandResult {
    beginning_of_line(e);
    Ok(())
}

fn end_of_line_command(e: &mut Editor) -> CommandResult {
    end_of_line(e);
    Ok(())
}

/// Shows the last screenful of the file, with the cursor at the very end.
fn goto_end_of_file(e: &mut Editor) -> CommandResult {
    let end = e.text().len();
    e.set_dot(end);
    for _ in 1..e.window_height() {
        previous_line(e);
    }
    line_to_top_of_window(e);
    e.set_dot(end);
    Ok(())
}

/// Deletes the character after the cursor (KEY1.BND:483-487). Without
/// cross-lines it won't delete the line break at the end of a line.
fn delete_next_character(e: &mut Editor) -> CommandResult {
    let dot = e.dot();
    let t = e.text();
    if dot >= t.len() || (!e.cross_lines() && t.char_at(dot) == Some('\n')) {
        return Ok(());
    }
    let next = t.next_grapheme(dot);
    e.delete(dot, next);
    Ok(())
}

/// Toggles between the start and the end of the line.
fn ends_of_line(e: &mut Editor) -> CommandResult {
    if is_bol(e) {
        end_of_line(e);
    } else {
        beginning_of_line(e);
    }
    Ok(())
}
