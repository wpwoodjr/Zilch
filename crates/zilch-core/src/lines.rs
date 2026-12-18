//! Commands on whole lines (new; the original had none of them): moving
//! lines up and down, commenting them, and going to one by its number.
//!
//! They act on the lines the selection touches, or with none the cursor's.

use crate::column::{column_of, pos_at_column};
use crate::commands::{CommandError, CommandResult};
use crate::editor::Editor;
use crate::prompt::Purpose;

/// The starts of the lines from `start` to `end`. A line that `end` is at
/// the start of isn't taken, unless it's the only one.
pub(crate) fn line_starts(e: &Editor, start: usize, end: usize) -> Vec<usize> {
    let t = e.text();
    let first = t.line_of(start);
    let mut last = t.line_of(end);
    if last > first && t.line_start(last) == end {
        last -= 1;
    }
    (first..=last).map(|l| t.line_start(l)).collect()
}

/// The selection, or with none the cursor, as a range.
fn range(e: &Editor) -> (usize, usize) {
    let dot = e.dot();
    e.selection(e.current)
        .filter(|(a, b)| a < b)
        .unwrap_or((dot, dot))
}

/// `move_lines_up` and `move_lines_down`: the lines past the one above or
/// below, the cursor and selection going with them, as one undo step. At
/// the file's start or end, nothing. The empty line after the last line
/// break isn't a line to move, or to move past.
pub(crate) fn move_lines(e: &mut Editor, down: bool) -> CommandResult {
    e.check_changeable()?;
    let (start, end) = range(e);
    let starts = line_starts(e, start, end);
    let t = e.text();
    let size = t.len();
    // The lines are `from..to`, with the last one's line break if it has one.
    let from = starts[0];
    let to = (t.eol(starts[starts.len() - 1]) + 1).min(size);
    if from == size || (down && to == size) || (!down && from == 0) {
        return Ok(());
    }
    let dot = e.dot();
    let ends = e.selection_ends();
    e.seal_groups();
    // It's the other line that's moved. A file's last line may have no line
    // break: then the one before it goes along instead.
    let shift = if down {
        let next = e.text().eol(to);
        let line = e.text().slice_string(to..next) + "\n";
        if next == size {
            e.delete(to - 1, next);
        } else {
            e.delete(to, next + 1);
        }
        e.set_dot(from);
        e.insert_text(&line);
        line.chars().count() as isize
    } else {
        let above = e.text().bol(from - 1);
        let line = e.text().slice_string(above..from - 1);
        let whole = e.text().char_at(to - 1) == Some('\n');
        e.delete(above, from);
        e.set_dot(to - (from - above));
        e.insert_text(&if whole {
            line + "\n"
        } else {
            format!("\n{line}")
        });
        -((from - above) as isize)
    };
    let moved = |p: usize| p.saturating_add_signed(shift).min(size);
    match ends {
        Some((anchor, head)) => {
            e.select_on_undo(ends);
            e.select_ends(moved(anchor), moved(head));
            e.select_on_redo();
        }
        None => e.set_dot(moved(dot)),
    }
    e.seal_groups();
    e.scroll_to_dot(down);
    Ok(())
}

/// `delete_line`: the lines, or with nothing selected and a count that many
/// from the cursor's, as one undo step. Unlike a cut, it leaves what was
/// copied alone.
pub(crate) fn delete_line(e: &mut Editor) -> CommandResult {
    e.check_changeable()?;
    let (start, end) = range(e);
    let starts = line_starts(e, start, end);
    let count = if start < end {
        starts.len()
    } else {
        e.count_arg()
    };
    if count == 0 {
        return Ok(());
    }
    let (to, _) = end_of_lines(e, starts[0], count);
    if starts[0] == to {
        return Err(CommandError::msg("There's no line here to delete."));
    }
    e.seal_groups();
    e.delete_region_text(starts[0], to);
    e.seal_groups();
    Ok(())
}

/// The end of `count` lines from the one starting at `start`, the last
/// one's line break included, as far as the file goes; and how many that is.
pub(crate) fn end_of_lines(e: &Editor, start: usize, count: usize) -> (usize, usize) {
    let t = e.text();
    let after = |p: usize| (t.eol(p) + 1).min(t.len());
    let mut end = after(start);
    let mut lines = 1;
    while lines < count && end < t.len() {
        end = after(end);
        lines += 1;
    }
    (end, lines)
}

/// A line to comment or uncomment.
struct Line {
    bol: usize,
    /// Its first character that isn't a space or tab, and the end of its
    /// last.
    text: (usize, usize),
}

/// `toggle_comment`: comments the lines as their language's `%comment_with`
/// says, lined up at the least indented one; or, if they're all comments
/// already, takes that away. Blank lines are left alone, unless there's
/// nothing else.
pub(crate) fn toggle_comment(e: &mut Editor) -> CommandResult {
    e.check_changeable()?;
    let Some((open, close)) = e.language().comment_with.clone() else {
        let name = &e.language().name;
        return Err(CommandError::msg(format!(
            "No comments are set for {name}."
        )));
    };
    let (start, end) = range(e);
    let t = e.text();
    let mut lines: Vec<Line> = line_starts(e, start, end)
        .into_iter()
        .map(|bol| {
            let s = t.slice_string(bol..t.eol(bol));
            let blank = |c: char| c == ' ' || c == '\t';
            let before = s.chars().take_while(|&c| blank(c)).count();
            let length = s.trim_end_matches(blank).chars().count();
            Line {
                bol,
                text: (bol + before, bol + length.max(before)),
            }
        })
        .collect();
    if lines.iter().any(|l| l.text.0 < l.text.1) {
        lines.retain(|l| l.text.0 < l.text.1);
    }
    let width = |s: &str| s.chars().count();
    let commented = lines.iter().all(|l| {
        let s = t.slice_string(l.text.0..l.text.1);
        s.strip_prefix(open.as_str())
            .is_some_and(|rest| rest.ends_with(close.as_str()))
    });
    let column = lines
        .iter()
        .map(|l| column_of(t, l.text.0))
        .min()
        .unwrap_or(0);

    let mut dot = e.dot();
    let ends = e.selection_ends();
    e.seal_groups();
    // From the last line up, and each line's end first, so the positions
    // still to be used stay right. The cursor stays with its text.
    for l in lines.iter().rev() {
        let (first, last) = l.text;
        if commented {
            // With the space after the opening and the one before the closing.
            let space = |at: usize| e.text().char_at(at) == Some(' ');
            let mut a = first + width(&open);
            let mut z = last - width(&close);
            if !close.is_empty() && z > a + 1 && space(z - 1) {
                z -= 1;
            }
            if space(a) {
                a += 1;
            }
            let mut cut = |from: usize, to: usize| {
                if from < to {
                    e.delete(from, to);
                    dot = if dot >= to {
                        dot - (to - from)
                    } else {
                        dot.min(from)
                    };
                }
            };
            cut(z, last);
            cut(first, a);
        } else {
            if !close.is_empty() {
                let s = format!(" {close}");
                e.set_dot(last);
                e.insert_text(&s);
                if dot > last {
                    dot += width(&s);
                }
            }
            let at = pos_at_column(e.text(), l.bol, column).min(first);
            let s = format!("{open} ");
            e.set_dot(at);
            e.insert_text(&s);
            if dot >= at {
                dot += width(&s);
            }
        }
    }
    e.set_dot(dot);
    if ends.is_some() {
        e.select_on_undo(ends);
        e.cursor_to_selection_head();
        e.select_on_redo();
    }
    e.seal_groups();
    Ok(())
}

/// `goto_line`: asks for the number.
pub(crate) fn goto_line(e: &mut Editor) -> CommandResult {
    e.ask("Line number? ", Purpose::Line);
    Ok(())
}

/// The start of line `answer`, counting from 1 as the line numbers do; past
/// the end, the last line.
pub(crate) fn goto_line_answer(e: &mut Editor, answer: &str) -> CommandResult {
    let answer = answer.trim();
    if answer.is_empty() {
        return Err(CommandError::msg("Aborted."));
    }
    let Some(n) = answer.parse::<usize>().ok().filter(|&n| n > 0) else {
        return Err(CommandError::msg(format!(
            "\"{answer}\" isn't a line number."
        )));
    };
    let t = e.text();
    let pos = t.line_start(n.min(t.line_count()) - 1);
    e.set_dot(pos);
    Ok(())
}
