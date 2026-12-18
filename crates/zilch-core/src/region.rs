//! Marks, regions, the `kill` and `Save` buffers, and the saved location
//! (the original's `MARK.RAT`, `REGION.RAT` and `EDFUNC.RAT:337-380`; plan
//! section 3.10).

use crate::commands::{CommandError, CommandResult};
use crate::editor::Editor;

fn count(n: usize, what: &str) -> String {
    let s = if n == 1 { "" } else { "s" };
    format!("{what} {n} character{s}.")
}

/// `<` or `,` (mark 1), `>` or `.` (mark 2).
pub fn set_mark(e: &mut Editor, which: usize) -> CommandResult {
    let dot = e.dot();
    e.current_buffer().set_mark(which, dot);
    e.set_message(&format!("Mark {} set.", which + 1));
    Ok(())
}

/// `s`: copies the region to `Save`, and to the system clipboard (new).
pub fn save_text(e: &mut Editor) -> CommandResult {
    let (start, end) = e.region()?;
    let text = e.text().slice_string(start..end);
    e.save_copy(text, false);
    e.set_message(&count(end - start, "Saved"));
    Ok(())
}

/// `^E`: moves the region to `Save`, and copies it to the system clipboard
/// (new). Clears the marks.
pub fn extract_text(e: &mut Editor) -> CommandResult {
    let (start, end) = e.region()?;
    let text = e.text().slice_string(start..end);
    e.save_copy(text, false);
    e.delete_region_text(start, end);
    e.current_buffer().clear_marks();
    e.set_message(&count(end - start, "Extracted"));
    Ok(())
}

/// `^D`: deletes the region without saving it. Clears the marks.
pub fn delete_text(e: &mut Editor) -> CommandResult {
    let (start, end) = e.region()?;
    e.delete_region_text(start, end);
    e.current_buffer().clear_marks();
    e.set_message(&count(end - start, "Deleted"));
    Ok(())
}

/// Inserts a named buffer at the cursor, leaving the cursor after it (the
/// original's `yank_buffer`). Returns where the text starts.
fn yank(e: &mut Editor, name: &str) -> Result<usize, CommandError> {
    let text = e.named_buffer(name)?;
    let start = e.dot();
    e.insert_text(&text);
    Ok(start)
}

/// Control `^A`: inserts `Save` after the cursor, with the marks around it.
pub fn add_text_after_cursor(e: &mut Editor) -> CommandResult {
    add_text(e)?;
    let m1 = e.current_buffer().mark(0).unwrap_or(0);
    e.set_dot(m1);
    Ok(())
}

/// Insert-mode `^A`: inserts `Save` before the cursor, with the marks around
/// it.
pub fn add_text(e: &mut Editor) -> CommandResult {
    let start = yank(e, "Save")?;
    let end = e.dot();
    let b = e.current_buffer();
    b.set_mark(0, start);
    b.set_mark(1, end);
    Ok(())
}

/// Control `^R`: inserts `kill` after the cursor.
pub fn add_kill_after_cursor(e: &mut Editor) -> CommandResult {
    let start = yank(e, "kill")?;
    e.set_dot(start);
    Ok(())
}

/// Insert-mode `^R`: inserts `kill` before the cursor.
pub fn add_kill_before_cursor(e: &mut Editor) -> CommandResult {
    yank(e, "kill").map(|_| ())
}

/// Control `^U`: deletes through the end of the line, line break included,
/// into `kill`.
pub fn kill_through_end_of_line(e: &mut Editor) -> CommandResult {
    let dot = e.dot();
    let len = e.text().len();
    if dot >= len {
        return Err(CommandError::msg("You're at the end of the buffer."));
    }
    let end = (e.text().eol(dot) + 1).min(len);
    e.kill(dot, end);
    Ok(())
}

/// Deletes to the end of the line, leaving the line break, into `kill`.
pub fn kill_to_end_of_line(e: &mut Editor) -> CommandResult {
    let dot = e.dot();
    if dot >= e.text().len() {
        return Err(CommandError::msg("You're at the end of the buffer."));
    }
    let end = e.text().eol(dot);
    e.kill(dot, end);
    Ok(())
}

/// `=`: remembers the cursor and the top of the window.
pub fn save_location(e: &mut Editor) -> CommandResult {
    let (dot, top) = (e.dot(), e.top());
    let b = e.current_buffer();
    match b.saved_location {
        Some((d, t)) => {
            b.set_pos(d, dot);
            b.set_pos(t, top);
        }
        None => {
            let d = b.new_position(dot);
            let t = b.new_position(top);
            b.saved_location = Some((d, t));
        }
    }
    e.set_message("Current location saved.");
    Ok(())
}

/// The saved location; the start of the buffer if none was saved.
fn saved(e: &mut Editor) -> (usize, usize) {
    let b = e.current_buffer();
    b.saved_location
        .map_or((0, 0), |(d, t)| (b.pos(d), b.pos(t)))
}

/// `^`: returns to the saved location.
pub fn goto_save_location(e: &mut Editor) -> CommandResult {
    let (dot, top) = saved(e);
    e.set_dot(dot);
    let top = e.text().bol(top);
    e.set_top(top);
    Ok(())
}

/// `*`: swaps the cursor with the saved location.
pub fn exchange_dot_and_save_location(e: &mut Editor) -> CommandResult {
    let (dot, top) = saved(e);
    save_location(e)?;
    e.set_message("");
    e.set_dot(dot);
    let top = e.text().bol(top);
    e.set_top(top);
    Ok(())
}

/// `x^`: makes the region lower case, or upper case in an upper-case
/// buffer (`TEXT.RAT` `tx_case_change`).
pub fn change_case(e: &mut Editor) -> CommandResult {
    let (start, end) = e.region()?;
    let text = e.text().slice_string(start..end);
    let changed = if e.upper_case() {
        text.to_uppercase()
    } else {
        text.to_lowercase()
    };
    if changed != text {
        let ends = e.selection_ends();
        e.seal_groups();
        e.replace(start, end, &changed);
        e.select_on_undo(ends);
        e.select_on_redo();
        e.seal_groups();
    }
    Ok(())
}

/// `w^`: switches upper-case typing on or off (`BUFFER.RAT` `bu_switch_case`).
pub fn toggle_buffer_case(e: &mut Editor) -> CommandResult {
    let b = e.current_buffer();
    b.upper_case = !b.upper_case;
    let msg = if b.upper_case {
        "Buffer is now in upper case mode."
    } else {
        "Buffer is now in lower/upper case mode."
    };
    e.set_message(msg);
    Ok(())
}

/// New, `default`'s `^V` at a prompt: `Save`, as `pr_paste` puts text in. A
/// whole line copied, with nothing selected, goes without its line break.
pub fn pr_paste_copied(e: &mut Editor) -> CommandResult {
    let text = e.named_buffer("Save")?;
    let text = match e.save_is_line {
        true => text.strip_suffix('\n').unwrap_or(&text),
        false => &text,
    };
    e.prompt_paste(text)
}

/// Prompt `^A`: inserts `Save` into the answer.
pub fn pr_add_text_before_cursor(e: &mut Editor) -> CommandResult {
    let text = e.named_buffer("Save")?;
    let p = e.prompt_mut()?;
    for c in text.chars() {
        p.insert(c);
    }
    Ok(())
}
