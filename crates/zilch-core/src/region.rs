//! Marks, regions and the saved location (the original's `MARK.RAT`,
//! `REGION.RAT` and `EDFUNC.RAT:337-380`; plan section 3.10). Its `kill`
//! buffer and the commands that cut and put back the region through `Save`
//! went with `og-zilch` (2026-12-27): `default` copies, cuts and pastes.

use crate::commands::CommandResult;
use crate::editor::Editor;

/// `<` or `,` (mark 1), `>` or `.` (mark 2).
pub fn set_mark(e: &mut Editor, which: usize) -> CommandResult {
    let dot = e.dot();
    e.current_buffer().set_mark(which, dot);
    e.set_message(&format!("Mark {} set.", which + 1));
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

/// New, `default`'s `^V` at a prompt: `Save`, as `pr_paste` puts text in,
/// or where it can be read, the system clipboard. A whole line copied, with
/// nothing selected, goes without its line break.
pub fn pr_paste_copied(e: &mut Editor) -> CommandResult {
    e.read_clipboard_then(crate::selection::AfterClipboard::Prompt)
}

pub(crate) fn pr_paste_save(e: &mut Editor) -> CommandResult {
    let text = e.named_buffer("Save")?;
    let text = match e.save_is_line {
        true => text.strip_suffix('\n').unwrap_or(&text),
        false => &text,
    };
    e.prompt_paste(text)
}
