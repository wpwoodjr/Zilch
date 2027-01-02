//! New (the original kept a line's indentation, and moved its indent column
//! by keys): indenting as code is typed, in `default`. Return goes a step
//! deeper after an opener (the language's `%indent_after`), and between a
//! pair puts the closer on a line of its own; a closing bracket typed first
//! on its line goes under the line that opened it; Tab before a line's text
//! goes to where the lines above say it should be.

use crate::brackets::pair_of;
use crate::column::column_of;
use crate::commands::{CommandResult, first_nonblank, indent_selection, typed};
use crate::editor::Editor;

/// Whether `text`, a line's from `start`, ends in an opener
/// (`%indent_after`) that isn't in a comment or a string: `# Steps:` and
/// `// if x {` aren't.
fn opens(e: &Editor, start: usize, text: &str) -> bool {
    let Some(re) = &e.language().indent_after else {
        return false;
    };
    re.find(text).is_some_and(|m| {
        let at = start + text[..m.start()].chars().count();
        e.string_or_comment_at(at).is_none()
    })
}

/// Whether the line up to `dot` ends in an opener (`%indent_after`), and if
/// so, whether `dot` is between a bracket and the one that closes it.
pub(crate) fn after_opener(e: &Editor, dot: usize) -> (bool, bool) {
    let t = e.text();
    let bol = t.bol(dot);
    let before = t.slice_string(bol..dot);
    if !opens(e, bol, &before) {
        return (false, false);
    }
    let lang = e.language();
    let last = before.trim_end().chars().last();
    let pair = last
        .and_then(|c| pair_of(&lang.brackets, c))
        .filter(|p| p.1);
    let between = pair.is_some_and(|(i, _)| t.char_at(dot) == Some(lang.brackets[i].1));
    (true, between)
}

/// The column the text of the line starting at `bol` should start at: under
/// the line that opened it if it starts with a closing bracket, else as the
/// line above with text, a step more if that ends in an opener.
fn expected_column(e: &Editor, bol: usize, text_start: usize) -> Option<usize> {
    let t = e.text();
    let lang = e.language();
    let closes = t
        .char_at(text_start)
        .and_then(|c| pair_of(&lang.brackets, c))
        .is_some_and(|p| !p.1);
    if closes && let Some(m) = e.match_of(text_start) {
        return Some(text_column(e, t.bol(m)));
    }
    let mut line = t.line_of(bol);
    while line > 0 {
        line -= 1;
        let start = t.line_start(line);
        let text = t.slice_string(start..t.eol(start));
        if text.trim().is_empty() {
            continue;
        }
        let step = if opens(e, start, &text) {
            e.indent_step()
        } else {
            0
        };
        return Some(text_column(e, start) + step);
    }
    None
}

/// Where a template starts its lines from (the user's, 2026-12-31): the
/// line's indentation where it has text before the cursor; else where Tab
/// would go, or the cursor's column if that's further. Where blocks end by
/// indentation (`%blocks_by_indentation`, the user's, 2027-01-01), the
/// cursor's column: where Tab would go after a Python block is in it, so
/// `else:` went under the `if`'s body; there Return and Shift+Tab choose.
pub(crate) fn template_level(e: &Editor) -> usize {
    let t = e.text();
    let dot = e.dot();
    let bol = t.bol(dot);
    let text_start = first_nonblank(e);
    if text_start < dot {
        return text_column(e, bol);
    }
    let col = column_of(t, dot);
    if e.language().blocks_by_indentation {
        return col;
    }
    expected_column(e, bol, text_start).map_or(col, |want| want.max(col))
}

/// The column the text of the line starting at `bol` starts at.
fn text_column(e: &Editor, bol: usize) -> usize {
    let t = e.text();
    let mut p = bol;
    while matches!(t.char_at(p), Some(' ' | '\t')) {
        p += 1;
    }
    column_of(t, p)
}

/// Gives the line starting at `bol`, whose text starts at `text_start`,
/// the indentation to `col`; the cursor goes to its text.
fn reindent_to(e: &mut Editor, bol: usize, text_start: usize, col: usize) {
    let fill = e.fill_to(0, col);
    e.set_dot(bol);
    e.delete(bol, text_start);
    e.insert_text(&fill);
}

/// `tab_to_expected_indent`: before the line's text, and short of where it
/// should start, to there; else a tab, or spaces to the next step. With a
/// selection, indents its lines.
pub(crate) fn tab_to_expected_indent(e: &mut Editor) -> CommandResult {
    // In a template, its next field.
    if e.next_field(true) {
        return Ok(());
    }
    if indent_selection(e, true)? {
        return Ok(());
    }
    let dot = e.dot();
    let text_start = first_nonblank(e);
    let bol = e.text().bol(dot);
    let have = column_of(e.text(), text_start);
    if dot <= text_start
        && let Some(want) = expected_column(e, bol, text_start)
        && have < want
    {
        reindent_to(e, bol, text_start, want);
        return Ok(());
    }
    let col = column_of(e.text(), dot);
    let s = match e.language().tabs {
        true => "\t".to_string(),
        false => {
            let step = e.indent_step().max(1);
            " ".repeat(step - col % step)
        }
    };
    e.insert_text(&s);
    Ok(())
}

/// `type_closing_bracket`: types the character, and if it's a closing
/// bracket first on its line, the line goes under the one that opened it.
pub(crate) fn type_closing_bracket(e: &mut Editor) -> CommandResult {
    let s = typed(e)?;
    e.go_to_shell_input();
    e.delete_selection();
    let dot = e.dot();
    let bol = e.text().bol(dot);
    let first = e.text().slice_string(bol..dot).trim().is_empty();
    e.insert_text(&s);
    let lang = e.language();
    let closes = s.chars().next().and_then(|c| pair_of(&lang.brackets, c));
    if !first || !closes.is_some_and(|p| !p.1) {
        return Ok(());
    }
    let Some(m) = e.match_of(dot) else {
        return Ok(());
    };
    let want = text_column(e, e.text().bol(m));
    if column_of(e.text(), dot) != want {
        reindent_to(e, bol, dot, want);
        let after = e.dot() + 1;
        e.set_dot(after);
    }
    Ok(())
}
