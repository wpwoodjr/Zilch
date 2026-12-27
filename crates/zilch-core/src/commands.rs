//! Built-in commands, by name (the bodies of the original's `KEY1.BND`).
//!
//! Each command says how it uses a repeat count, as in the original: most
//! simply repeat, some take the count as an argument, some ignore it.

use crate::bindings::Mode;
use crate::calc;
use crate::checkpoint;
use crate::column::{column_of, pos_at_column};
use crate::editor::Editor;
use crate::region;
use crate::requests::Request;
use crate::search;
use crate::word;
use crate::{files, log_shell, macros, mappings, pages, shell, windows};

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

#[derive(Debug)]
pub struct Command {
    pub name: &'static str,
    pub count: CountRule,
    pub run: fn(&mut Editor) -> CommandResult,
}

pub fn find(name: &str) -> Option<&'static Command> {
    COMMANDS.iter().find(|c| c.name == name)
}

/// Commands that only move the cursor: `select_` before one's name
/// (`select_next_line`) extends the selection as it moves (selection.rs).
pub const MOVEMENTS: &[&str] = &[
    "previous_character",
    "next_character",
    "previous_line",
    "next_line",
    "previous_line_and_hug_column",
    "next_line_and_hug_column",
    "previous_word",
    "next_word",
    "previous_section",
    "next_section",
    "ends_of_line",
    "beginning_of_line",
    "beginning_of_text_or_line",
    "end_of_line",
    "beginning_of_window",
    "goto_beginning_of_file",
    "goto_last_lines_of_file",
    "goto_end_of_file",
    "previous_screen",
    "next_screen",
    "page_up",
    "page_down",
    "previous_half_screen",
    "next_half_screen",
];

/// The movement a `select_` name moves by.
pub fn selecting(name: &str) -> Option<&'static Command> {
    let base = name.strip_prefix("select_")?;
    MOVEMENTS.contains(&base).then(|| find(base)).flatten()
}

/// Whether a bindings file can name a command.
pub fn known(name: &str) -> bool {
    find(name).is_some() || selecting(name).is_some()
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
    "end_of_whole_line", Ignore, end_of_whole_line;
    "beginning_of_text_or_line", Ignore, beginning_of_text_or_line;
    "goto_end_of_file", Ignore, goto_end_of_file;
    "goto_matching_bracket", Ignore, crate::brackets::goto_matching_bracket;
    "select_to_matching_bracket", Ignore, crate::brackets::select_to_matching_bracket;
    "delete_next_character", Repeat, delete_next_character;
    "kill_to_beginning_of_line", Repeat, kill_to_beginning_of_line;
    "delete_to_beginning_of_line", Repeat, delete_to_beginning_of_line;
    "delete_to_end_of_line", Repeat, delete_to_end_of_line;

    // Control mode (KEY1.BND).
    "previous_line_and_hug_column", Repeat, |e| hug_move(e, false);
    "next_line_and_hug_column", Repeat, |e| hug_move(e, true);
    "previous_word", Repeat, previous_word;
    "next_word", Repeat, next_word;
    "enter_insert_mode", Ignore, enter_insert_mode;
    "enter_overstrike_mode", Ignore, |e| {
        e.set_mode(Mode::Overstrike);
        Ok(())
    };
    "delete_and_enter_insert_mode", Repeat, delete_and_enter_insert_mode;
    "delete_white_space", Ignore, |e| {
        delete_white_space(e);
        enter_insert_mode(e)
    };
    "write_all_modified_files", Ignore, |e| e.write_all_modified(false);
    // The original's ^Z, now ^Q (architecture-plan.md section 8).
    "write_all_modified_files_and_exit", Ignore, |e| e.write_all_modified(true);
    "leave_view_or_write_all_and_exit", Ignore, Editor::leave_view_or_write_all_and_exit;
    // New.
    "goto_line", Ignore, crate::lines::goto_line;
    "move_lines_up", Repeat, |e| crate::lines::move_lines(e, false);
    "move_lines_down", Repeat, |e| crate::lines::move_lines(e, true);
    "toggle_comment", Ignore, crate::lines::toggle_comment;
    "select_all", Ignore, Editor::select_all;
    "undo", Repeat, Editor::undo;
    "redo", Repeat, Editor::redo;
    // The VT keyboard's Prev Screen and Next Screen (WOOD/VT.BND: WTY, WTN),
    // as commands so they work in every mode.
    "page_up", Repeat, |e| {
        beginning_of_window(e)?;
        previous_screen(e)
    };
    "page_down", Repeat, |e| {
        beginning_of_window(e)?;
        next_screen(e)
    };
    // The VT Remove key in control mode (WOOD/VT.BND macro_7).
    "delete_next_character_and_enter_insert_mode", Repeat, |e| {
        delete_next_character(e)?;
        enter_insert_mode(e)
    };

    // Insert mode (KEY1.BND, INSERT.RAT). The original's in_ versions of
    // the movement commands, in_newline and in_delete_previous_character
    // wrapped the plain ones in insert-display bookkeeping; with the rest of
    // the line shown on the next row by the screen rather than moved in the
    // text, they're the plain commands, bound in insert mode.
    "in_self_insert", Repeat, self_insert;
    // New: the `<Paste>` key, a paste from the system. A paste is one undo
    // step.
    "paste", Ignore, |e| {
        e.seal_groups();
        let text = e.pasted();
        e.go_to_shell_input();
        e.delete_selection();
        e.insert_text(&text);
        e.seal_groups();
        Ok(())
    };
    "in_delete_white_space", Ignore, |e| {
        delete_white_space(e);
        Ok(())
    };
    "tab_to_indent", Repeat, tab_to_indent;
    "tab_to_expected_indent", Repeat, crate::indent::tab_to_expected_indent;
    "type_closing_bracket", Repeat, crate::indent::type_closing_bracket;
    // Esc: the next held-back part of a template, else control mode
    // (INSERT.RAT:79-87).
    "exit_insert_mode", Ignore, exit_insert_mode;
    "exit_insert_mode_without_popping_mappings", Ignore, |e| leave_mode(e, Mode::Insert);
    // New (the user's, 2026-12-27): for a macro, control mode from wherever
    // it starts, keeping the selection: out of readonly mode (making the
    // file writable), then out of insert mode, where their `exit=` say.
    "enter_control_mode", Ignore, |e| {
        if e.mode == Mode::ReadOnly {
            e.exit_readonly()?;
        }
        leave_mode(e, Mode::Insert)
    };
    "get_mapping", Ignore, |e| {
        e.read_literal();
        Ok(())
    };

    // Overstrike mode (KEY1.BND).
    "overstrike", Repeat, |e| {
        let c = typed(e)?;
        e.go_to_shell_input();
        if e.delete_selection() {
            e.insert_text(&c);
        } else {
            overstrike_text(e, &c);
        }
        Ok(())
    };
    // New: a paste typed over the text, as `overstrike` and `newline` would
    // type it.
    "paste_over", Ignore, |e| {
        e.seal_groups();
        let text = e.pasted();
        e.go_to_shell_input();
        if e.delete_selection() {
            e.insert_text(&text);
            e.seal_groups();
            return Ok(());
        }
        for line in text.split_inclusive('\n') {
            let (chars, newline) = match line.strip_suffix('\n') {
                Some(l) => (l, true),
                None => (line, false),
            };
            for c in chars.chars() {
                overstrike_text(e, c.encode_utf8(&mut [0; 4]));
            }
            if newline {
                e.insert_text("\n");
            }
        }
        e.seal_groups();
        Ok(())
    };
    "newline", Repeat, |e| {
        if e.shell_return() {
            return Ok(());
        }
        e.delete_selection();
        // A Return begins a run of typing, one undo step with what's typed
        // after it (Editor::dispatch).
        e.insert_text("\n");
        Ok(())
    };
    // New: as other editors' Return.
    "newline_and_indent", Repeat, newline_and_indent;
    "overstrike_tab", Repeat, overstrike_tab;
    "delete_previous_character", Repeat, delete_previous_character;
    "exit_overstrike_mode", Ignore, |e| leave_mode(e, Mode::Overstrike);
    // New: the mouse's events (mouse.rs).
    "move_to_pointer", Ignore, |e| e.move_to_pointer();
    "move_mode_line", Ignore, |e| e.move_mode_line_to_pointer();
    "move_divider", Ignore, |e| e.move_divider_to_pointer();
    "delete_window_at_pointer", Ignore, |e| e.delete_window_at_pointer();
    "switch_to_window_at_pointer", Ignore, |e| e.switch_to_window_at_pointer();
    "scroll_up_at_pointer", Ignore, |e| e.scroll_at_pointer(false);
    "scroll_down_at_pointer", Ignore, |e| e.scroll_at_pointer(true);
    // New: sideways, in a buffer that doesn't wrap.
    "scroll_left_at_pointer", Ignore, |e| e.scroll_sideways_at_pointer(false);
    "scroll_right_at_pointer", Ignore, |e| e.scroll_sideways_at_pointer(true);
    "scroll_screen_left", Ignore, |e| e.scroll_screen(false);
    "scroll_screen_right", Ignore, |e| e.scroll_screen(true);
    "scroll_sideways_to_start", Ignore, |e| e.scroll_sideways_all_the_way(false);
    "scroll_sideways_to_end", Ignore, |e| e.scroll_sideways_all_the_way(true);
    // New: the `running` map's command, before the original's ^C was a key.
    "interrupt", Ignore, Editor::interrupt;
    // New: selection (selection.rs).
    "end_selection", Ignore, Editor::end_selection_command;
    "end_selection_or_close", Ignore, Editor::end_selection_or_close;
    // New: Esc in `default`'s insert mode.
    "end_selection_or_exit_insert_mode", Ignore, |e| {
        if e.ends_selection()? {
            return Ok(());
        }
        exit_insert_mode(e)
    };
    // New: Esc in `default`'s control mode (the user's, 2026-12-27).
    "end_selection_or_enter_insert_mode", Ignore, |e| {
        if e.selection(e.current).is_some_and(|(a, b)| a < b) {
            return e.end_selection_command();
        }
        enter_insert_mode(e)
    };
    "select_to_pointer", Ignore, |e| e.select_to_pointer();
    "select_word", Ignore, |e| e.select_at_pointer(false);
    "select_line", Ignore, |e| e.select_at_pointer(true);
    "copy", Argument, Editor::copy_command;
    "cut", Argument, Editor::cut_command;
    "delete_line", Argument, crate::lines::delete_line;
    "paste_copied", Argument, Editor::paste_copied;
    "clipboard_may_be_stale", Ignore, Editor::clipboard_may_be_stale;
    // New: map 5.
    "enter_readonly_mode", Ignore, |e| e.enter_readonly();
    "exit_readonly_mode", Ignore, |e| e.exit_readonly();
    "close_view", Ignore, Editor::close_view;
    "close_view_or_exit", Ignore, Editor::close_view_or_exit;
    "leave_view", Ignore, Editor::leave_view;
    "leave_view_or_exit", Ignore, Editor::leave_view_or_exit;
    "say_readonly", Ignore, Editor::say_readonly;
    "say_control_mode", Ignore, Editor::say_control_mode;

    // Marks, regions, kill and Save (MARK.RAT, REGION.RAT).
    "set_mark1", Repeat, |e| region::set_mark(e, 0);
    "select_between_marks", Ignore, Editor::select_between_marks;
    "set_mark2", Repeat, |e| region::set_mark(e, 1);
    "save_text", Repeat, region::save_text;
    "extract_text", Repeat, region::extract_text;
    "delete_text", Repeat, region::delete_text;
    "add_text_after_cursor", Repeat, region::add_text_after_cursor;
    "add_text_before_cursor", Repeat, region::add_text;
    "add_kill_after_cursor", Repeat, region::add_kill_after_cursor;
    "add_kill_before_cursor", Repeat, region::add_kill_before_cursor;
    "kill_through_end_of_line", Repeat, region::kill_through_end_of_line;
    "kill_to_end_of_line", Repeat, region::kill_to_end_of_line;
    "write_text", Ignore, Editor::write_text;
    "save_location", Ignore, region::save_location;
    "goto_save_location", Ignore, region::goto_save_location;
    "exchange_dot_and_save_location", Ignore, region::exchange_dot_and_save_location;
    "change_case", Repeat, region::change_case;
    "toggle_buffer_case", Repeat, region::toggle_buffer_case;
    "pr_add_text_before_cursor", Ignore, region::pr_add_text_before_cursor;

    // Search and query replace (SEARCH.RAT, CHANGE.BND).
    "search_forward", Argument, search::search_forward;
    "search_reverse", Argument, search::search_reverse;
    "search_again", Argument, search::search_again;
    "query_replace_string", Argument, search::query_replace_string;
    // New: VS Code's find box (find.rs).
    "find", Ignore, crate::find::find;
    "find_previous", Ignore, crate::find::find_previous;
    "find_match_case", Ignore, crate::find::find_match_case;
    "find_whole_word", Ignore, crate::find::find_whole_word;
    "find_regex", Ignore, crate::find::find_regex;
    "find_in_selection", Ignore, crate::find::find_in_selection;
    "find_replace_all", Ignore, crate::find::find_replace_all;
    "find_other_field", Ignore, crate::find::find_other_field;
    "find_keep_case", Ignore, crate::find::find_keep_case;
    "find_come_back_here", Ignore, crate::find::find_come_back_here;
    "find_skip", Ignore, crate::find::find_skip;
    "sr_replace", Ignore, search::sr_replace;
    "sr_replace_all", Ignore, search::sr_replace_all;
    "sr_no_replace", Ignore, search::sr_no_replace;
    "sr_replace_and_stop", Ignore, search::sr_replace_and_stop;
    "sr_return_here", Ignore, search::sr_return_here;
    "sr_undo", Ignore, search::sr_undo;
    "sr_redo", Ignore, search::sr_redo;
    "sr_scroll_one_line_down", Ignore, |e| {
        scroll_one_line_down(e);
        if !e.dot_is_visible() {
            scroll_one_line_up(e);
        }
        Ok(())
    };
    "sr_scroll_one_line_up", Ignore, |e| {
        scroll_one_line_up(e);
        if !e.dot_is_visible() {
            scroll_one_line_down(e);
        }
        Ok(())
    };

    // Indentation (INDENT.RAT, INSERT.RAT).
    "get_current_indent", Ignore, |e| {
        let col = first_nonblank_column(e);
        e.set_indent(col);
        Ok(())
    };
    "indent_line", Repeat, |e| do_indent(e, true);
    "exdent_line", Repeat, |e| do_indent(e, false);
    "in_increase_indent", Repeat, |e| {
        if !indent_selection(e, true)? {
            change_indent(e, true);
        }
        Ok(())
    };
    // New: insert-mode Shift+Tab in `default`.
    "exdent_line_in_place", Repeat, exdent_line_in_place;
    "in_decrease_indent", Repeat, |e| {
        if !indent_selection(e, false)? {
            change_indent(e, false);
        }
        Ok(())
    };
    "set_indent_at_current_column", Ignore, |e| {
        let col = column_of(e.text(), e.dot());
        e.set_indent(col);
        Ok(())
    };

    // Deleting words: the VT keyboard's PF3 and PF4 (WOOD/VT.BND).
    "delete_previous_word", Repeat, |e| {
        if e.delete_selection() {
            return Ok(());
        }
        let end = e.dot();
        previous_word(e)?;
        let start = e.dot();
        e.delete(start, end);
        Ok(())
    };
    "delete_next_word", Repeat, |e| {
        if e.delete_selection() {
            return Ok(());
        }
        let start = e.dot();
        next_word(e)?;
        let end = e.dot();
        e.set_dot(start);
        e.delete(start, end);
        Ok(())
    };

    // Keyboard macros (MACRO.RAT); `xm`, `x0`-`x9` and `xr1`-`xr9` are
    // udk_N and udk_replace_N bindings.
    "start_remembering", Ignore, Editor::start_remembering;
    "stop_remembering", Ignore, Editor::stop_remembering;
    "pr_read_from_user", Ignore, Editor::prompt_from_user;
    "write_macros", Ignore, macros::write_macros;
    "read_macros", Ignore, macros::read_macros;

    "checkpoint_modified_files", Argument, checkpoint::checkpoint_modified_files;

    // Language modes (MAPPINGS.RAT).
    "next_section", Repeat, mappings::next_section;
    "previous_section", Repeat, mappings::previous_section;
    "change_mappings", Ignore, mappings::change_mappings;

    // Shell commands (DCL.RAT).
    "execute_dcl_command", Ignore, shell::execute_dcl_command;
    "enter_dcl", Ignore, shell::enter_dcl;
    // New.
    "session_shell", Ignore, log_shell::session_shell;
    "toggle_session_shell", Ignore, log_shell::toggle_session_shell;

    // The calculator (CALC.BND).
    "enter_calc_mode", Ignore, calc::enter_calc_mode;
    "preview", Ignore, crate::preview::preview_command;
    "calc_exit", Ignore, calc::calc_exit;
    "calc_clear", Ignore, calc::calc_clear;
    "calc_digit", Ignore, calc::calc_digit;
    "calc_enter", Ignore, calc::calc_enter;
    "calc_chs", Ignore, calc::calc_chs;
    "calc_plus", Ignore, calc::calc_plus;
    "calc_minus", Ignore, calc::calc_minus;
    "calc_mult", Ignore, calc::calc_mult;
    "calc_divide", Ignore, calc::calc_divide;
    "calc_invert", Ignore, calc::calc_invert;
    "calc_store", Ignore, calc::calc_store;
    "calc_recall", Ignore, calc::calc_recall;
    "calc_switch", Ignore, calc::calc_switch;
    "calc_roll_down", Ignore, calc::calc_roll_down;

    // Windows and buffers (WINDOW.RAT, BUFFER.RAT, FILEIO.RAT).
    "split_window", Ignore, windows::split_window;
    "delete_window", Ignore, windows::delete_window;
    "delete_whole_window", Ignore, windows::delete_whole_window;
    "delete_other_panes", Ignore, crate::panes::delete_other_panes;
    "delete_other_windows", Ignore, windows::delete_other_windows;
    "next_window", Repeat, windows::next_window;
    "previous_window", Repeat, windows::previous_window;
    "enlarge_window", Repeat, windows::enlarge_window;
    "shrink_window", Repeat, windows::shrink_window;
    "fill_window", Ignore, windows::fill_window;
    "toggle_fill_window", Ignore, windows::toggle_fill_window;
    "equalize_windows", Ignore, windows::equalize_windows;
    // New: panes (panes.rs).
    "split_pane", Ignore, crate::panes::split_pane;
    "next_pane", Repeat, crate::panes::next_pane;
    "previous_pane", Repeat, crate::panes::previous_pane;
    "set_minimum_pushed_size_of_window", Ignore, windows::set_minimum_size_of_window;
    "enlarge_pane", Repeat, crate::panes::enlarge_pane;
    "shrink_pane", Repeat, crate::panes::shrink_pane;
    "fill_pane", Ignore, crate::panes::fill_pane;
    "equalize_panes", Ignore, crate::panes::equalize_panes;
    "set_minimum_pushed_size_of_pane", Ignore, crate::panes::set_minimum_size_of_pane;
    "visit_file", Ignore, windows::visit_file;
    "visit_file_beside", Ignore, windows::visit_file_beside;
    "change_file", Ignore, windows::change_file;
    "visit_buffer", Ignore, windows::visit_buffer;
    "visit_buffer_beside", Ignore, windows::visit_buffer_beside;
    "change_buffer", Ignore, windows::change_buffer;
    "list_buffers", Ignore, windows::list_buffers;
    // New (rows.rs): wrapping long lines in this buffer, and line numbers.
    "toggle_wrap", Ignore, |e| {
        // A preview is laid out to its pane's width already.
        if e.in_preview() {
            return Err(CommandError::msg("A preview is laid out to fit; it doesn't wrap."));
        }
        let b = e.buffer_id();
        let wrap = !e.buffers[b].wrap;
        e.buffers[b].wrap = wrap;
        e.set_message(if wrap { "Long lines wrap." } else { "Long lines don't wrap." });
        Ok(())
    };
    "toggle_line_numbers", Ignore, |e| {
        e.line_numbers = !e.line_numbers;
        e.set_message(if e.line_numbers { "Line numbers on." } else { "Line numbers off." });
        Ok(())
    };
    "help", Ignore, windows::help;
    "read_named_file", Ignore, files::read_named_file;
    "revert_buffer", Ignore, files::revert_buffer;
    "insert_named_file", Ignore, files::insert_named_file;
    "write_named_file", Ignore, files::write_named_file;

    // Pages (PAGE.RAT).
    "next_page", Repeat, pages::next_page;
    "previous_page", Repeat, pages::previous_page;
    "switch_to_page", Ignore, pages::switch_to_page;
    "display_window_status", Ignore, pages::display_window_status;

    // Prompt mode (PROMPT.BND).
    "pr_self_insert", Ignore, |e| match e.last_key().typed_char() {
        Some(c) => e.prompt_insert(c),
        None => Err(CommandError::bell()),
    };
    // New: a paste at a prompt.
    "pr_paste", Ignore, |e| {
        e.prompt_paste(&e.pasted())?;
        // What's selected, in a macro made with it selected.
        let p = e.prompt_mut()?;
        p.started_selected |= p.answer() == p.selected;
        Ok(())
    };
    "pr_paste_copied", Ignore, region::pr_paste_copied;
    "exit_prompt_mode", Ignore, |e| e.finish_prompt(true);
    "pr_abort", Ignore, |e| e.finish_prompt(false);
    // New (the user's, 2026-12-26): `^C`, as in the text, with something
    // selected in the answer; else it cancels, as in a shell.
    "pr_copy_or_abort", Ignore, |e| match e.prompt.as_ref().and_then(|p| p.selection()) {
        Some(_) => e.run_on_answer("copy"),
        None => e.finish_prompt(false),
    };
    "pr_kill_to_beginning_of_line", Ignore, |e| {
        e.prompt_mut()?.kill_to_beginning();
        Ok(())
    };
    "pr_delete_previous_character", Ignore, |e| {
        e.prompt_mut()?.delete_previous();
        Ok(())
    };
    // New: as in the text.
    "pr_delete_next_character", Ignore, |e| {
        e.prompt_mut()?.delete_next();
        Ok(())
    };
    "pr_delete_previous_word", Ignore, |e| {
        e.prompt_mut()?.delete_previous_word();
        Ok(())
    };
    "pr_delete_next_word", Ignore, |e| {
        e.prompt_mut()?.delete_next_word();
        Ok(())
    };
    "pr_previous_word", Ignore, |e| {
        e.prompt_mut()?.word_left();
        Ok(())
    };
    "pr_next_word", Ignore, |e| {
        e.prompt_mut()?.word_right();
        Ok(())
    };
    "pr_previous_line", Ignore, |e| e.prompt_recall(true);
    "pr_next_line", Ignore, |e| e.prompt_recall(false);
    "pr_previous_character", Ignore, |e| {
        e.prompt_mut()?.left();
        Ok(())
    };
    "pr_next_character", Ignore, |e| {
        e.prompt_mut()?.right();
        Ok(())
    };
    "pr_beginning_of_line", Ignore, |e| {
        e.prompt_mut()?.home();
        Ok(())
    };
    "pr_end_of_line", Ignore, |e| {
        e.prompt_mut()?.end();
        Ok(())
    };
    "pr_special_character", Ignore, Editor::prompt_quote;
    "pr_complete", Ignore, Editor::complete_prompt;
    "pr_undo", Ignore, Editor::prompt_undo;
    "pr_redo", Ignore, Editor::prompt_redo;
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

/// To the start of the next row: the next line, or in a buffer that wraps
/// the line's next row (rows.rs).
fn next_line(e: &mut Editor) {
    let p = e
        .next_row(e.view(e.current), e.dot())
        .unwrap_or(e.text().len());
    e.set_dot(p);
}

fn previous_line(e: &mut Editor) {
    let p = e.previous_row(e.view(e.current), e.dot()).unwrap_or(0);
    e.set_dot(p);
}

/// To the start of the cursor's row.
fn beginning_of_row(e: &mut Editor) {
    let p = e.row_at(e.view(e.current), e.dot()).start;
    e.set_dot(p);
}

fn beginning_of_line(e: &mut Editor) {
    let p = e.text().bol(e.dot());
    e.set_dot(p);
}

/// New: Home in many editors. The line's first character that isn't a
/// space or tab, or its start if already there.
fn beginning_of_text_or_line(e: &mut Editor) -> CommandResult {
    if let Some(start) = e.shell_line_start() {
        e.set_dot(start);
        return Ok(());
    }
    // In a line that wraps, from a row after its first: that row's start,
    // then on as below.
    let row = e.row_at(e.view(e.current), e.dot());
    if !row.first && e.dot() != row.start {
        e.set_dot(row.start);
        return Ok(());
    }
    let t = e.text();
    let (dot, bol, eol) = (e.dot(), t.bol(e.dot()), t.eol(e.dot()));
    let mut first = bol;
    while first < eol && matches!(t.char_at(first), Some(' ' | '\t')) {
        first += 1;
    }
    e.set_dot(if dot == first { bol } else { first });
    Ok(())
}

fn end_of_line(e: &mut Editor) {
    let p = e.text().eol(e.dot());
    e.set_dot(p);
}

fn is_bol(e: &Editor) -> bool {
    let d = e.dot();
    d == 0 || e.text().char_at(d - 1) == Some('\n')
}

/// Makes the row containing dot the top row of the window.
fn line_to_top_of_window(e: &mut Editor) {
    let p = e.row_at(e.view(e.current), e.dot()).start;
    e.set_top(p);
}

/// The next line's start, past the rows a wrapped line goes on over, as
/// in the original, which didn't wrap (the user's, 2026-12-27): so a macro
/// does the same wherever the cursor is in the line. The arrows go by rows.
fn scroll_next_line(e: &mut Editor) -> CommandResult {
    let t = e.text();
    let p = (t.eol(e.dot()) + 1).min(t.len());
    e.set_dot(p);
    e.scroll_to_dot(true);
    Ok(())
}

/// The next row's start, for the arrows.
fn scroll_next_row(e: &mut Editor) {
    next_line(e);
    e.scroll_to_dot(true);
}

/// The previous row's start, for the arrows.
fn scroll_previous_row(e: &mut Editor) {
    previous_line(e);
    e.scroll_to_dot(false);
}

/// The previous line's start, as `next_line`.
fn scroll_previous_line(e: &mut Editor) -> CommandResult {
    let t = e.text();
    let bol = t.bol(e.dot());
    let p = if bol == 0 { 0 } else { t.bol(bol - 1) };
    e.set_dot(p);
    e.scroll_to_dot(false);
    Ok(())
}

impl Editor {
    /// After the cursor moves a line down or up: if that took it out of the
    /// window, scrolls by a line to follow it.
    pub(crate) fn scroll_to_dot(&mut self, down: bool) {
        if !self.dot_is_visible() {
            if down {
                scroll_one_line_up(self);
            } else {
                scroll_one_line_down(self);
            }
        }
    }
}

/// Moves the text up one row in the window (the top row scrolls off).
pub(crate) fn scroll_one_line_up(e: &mut Editor) {
    let top = e.top();
    let p = e
        .next_row(e.view(e.current), top)
        .unwrap_or(e.row_at(e.view(e.current), top).start);
    e.set_top(p);
}

/// Moves the text down one row in the window.
pub(crate) fn scroll_one_line_down(e: &mut Editor) {
    let p = e.previous_row(e.view(e.current), e.top()).unwrap_or(0);
    e.set_top(p);
}

pub(crate) fn scroll_one_line_down_command(e: &mut Editor) -> CommandResult {
    scroll_one_line_down(e);
    if !e.dot_is_visible() {
        previous_line(e);
    }
    Ok(())
}

pub(crate) fn scroll_one_line_up_command(e: &mut Editor) -> CommandResult {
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
    beginning_of_row(e);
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
    beginning_of_row(e);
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

/// End: in a line that wraps, the end of the cursor's row first, on its
/// last character (its end is the next row's start, and would be shown
/// there), then the line's end.
fn end_of_line_command(e: &mut Editor) -> CommandResult {
    let dot = e.dot();
    let row = e.row_at(e.view(e.current), dot);
    if !row.last && dot + 1 < row.end {
        e.set_dot(row.end - 1);
    } else {
        end_of_line(e);
    }
    Ok(())
}

/// New: the line's end, past the rows it wraps onto, wherever the cursor
/// is in it, for a macro (`end_of_line`, End, stops at a row's end first).
fn end_of_whole_line(e: &mut Editor) -> CommandResult {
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
    if e.delete_selection() {
        return Ok(());
    }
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

/// Deletes the character before the cursor; without cross-lines, not a line
/// break (`KEY1.BND:455-459`, `INSERT.RAT:149-173`).
fn delete_previous_character(e: &mut Editor) -> CommandResult {
    if e.delete_selection() {
        return Ok(());
    }
    let dot = e.dot();
    if dot == 0 || (e.text().char_at(dot - 1) == Some('\n') && !e.cross_lines()) {
        return Ok(());
    }
    let p = e.text().prev_grapheme(dot);
    e.delete(p, dot);
    Ok(())
}

/// Rubout in control mode (`KEY1.BND:345-351`).
fn delete_and_enter_insert_mode(e: &mut Editor) -> CommandResult {
    delete_previous_character(e)?;
    enter_insert_mode(e)
}

fn enter_insert_mode(e: &mut Editor) -> CommandResult {
    e.set_mode(Mode::Insert);
    Ok(())
}

/// Esc: the next held-back part of a template, else control mode
/// (`INSERT.RAT:79-87`).
fn exit_insert_mode(e: &mut Editor) -> CommandResult {
    if e.has_held_parts() {
        e.next_part();
        Ok(())
    } else {
        e.forget_cancel();
        leave_mode(e, Mode::Insert)
    }
}

/// Leaves `mode`, if in it (the original's `q_bi_in_mode` checks), for
/// where its `exit=` says: control mode in the original.
fn leave_mode(e: &mut Editor, mode: Mode) -> CommandResult {
    e.exit_map(mode)
}

fn last_char(e: &Editor) -> Result<char, CommandError> {
    e.last_key().typed_char().ok_or_else(CommandError::bell)
}

/// The typed character, upper-cased in an upper-case buffer (`w^`).
pub(crate) fn typed(e: &Editor) -> Result<String, CommandError> {
    let c = last_char(e)?;
    Ok(if e.upper_case() {
        c.to_uppercase().collect()
    } else {
        c.to_string()
    })
}

fn self_insert(e: &mut Editor) -> CommandResult {
    let s = typed(e)?;
    e.go_to_shell_input();
    e.delete_selection();
    e.insert_text(&s);
    Ok(())
}

/// Deletes the spaces and tabs around the cursor (`INDENT.RAT:7-35`).
fn delete_white_space(e: &mut Editor) {
    let t = e.text();
    let blank = |p: usize| matches!(t.char_at(p), Some(' ' | '\t'));
    let mut end = e.dot();
    while blank(end) {
        end += 1;
    }
    let mut start = end;
    while start > 0 && blank(start - 1) {
        start -= 1;
    }
    e.set_dot(end);
    e.delete(start, end);
}

/// Deletes from the start of the line to the cursor, into `kill`
/// (`EDFUNC.RAT:337-344`).
fn kill_to_beginning_of_line(e: &mut Editor) -> CommandResult {
    let dot = e.dot();
    let bol = e.shell_line_start().unwrap_or(e.text().bol(dot));
    e.kill(bol, dot);
    Ok(())
}

/// New: `kill_to_beginning_of_line` without keeping what it deletes in
/// `kill`, for sets with nothing to put it back (`default`'s `^U`, the user's,
/// 2026-12-26).
fn delete_to_beginning_of_line(e: &mut Editor) -> CommandResult {
    let dot = e.dot();
    let bol = e.shell_line_start().unwrap_or(e.text().bol(dot));
    e.delete(bol, dot);
    Ok(())
}

/// New: `kill_to_end_of_line` without keeping what it deletes in `kill`
/// (`default`'s `^K`).
fn delete_to_end_of_line(e: &mut Editor) -> CommandResult {
    let dot = e.dot();
    if dot >= e.text().len() {
        return Err(CommandError::msg("You're at the end of the buffer."));
    }
    let end = e.text().eol(dot);
    e.delete(dot, end);
    Ok(())
}

/// New: Return, starting the new line under the one it leaves: with the
/// blanks that line starts with, up to the cursor. A line of only blanks is
/// left empty, so Return on an indented empty line leaves none behind.
fn newline_and_indent(e: &mut Editor) -> CommandResult {
    if e.shell_return() {
        return Ok(());
    }
    e.delete_selection();
    let dot = e.dot();
    // New: a step more after an opener (`%indent_after`), and between a
    // pair, the closer on a line of its own below.
    let (deeper, between) = crate::indent::after_opener(e, dot);
    let t = e.text();
    let blank = |p: usize| matches!(t.char_at(p), Some(' ' | '\t'));
    let (bol, eol) = (t.bol(dot), t.eol(dot));
    let end = (bol..eol).find(|&p| !blank(p)).unwrap_or(eol);
    let indent: String = (bol..end.min(dot)).filter_map(|p| t.char_at(p)).collect();
    if bol < eol && end == eol && dot == eol {
        e.delete(bol, eol);
    }
    if !deeper {
        e.insert_text(&format!("\n{indent}"));
        return Ok(());
    }
    let col = column_of(e.text(), bol + indent.chars().count());
    let inner = e.fill_to(0, col + e.indent_step());
    e.insert_text(&format!("\n{inner}"));
    if between {
        let here = e.dot();
        e.insert_text(&format!("\n{indent}"));
        e.set_dot(here);
    }
    Ok(())
}

/// Tab in insert mode: indents to the buffer's indent column, or inserts a
/// tab when already past it (`KEY1.BND:406-410`).
pub(crate) fn tab_to_indent(e: &mut Editor) -> CommandResult {
    if indent_selection(e, true)? {
        return Ok(());
    }
    let col = column_of(e.text(), e.dot());
    let indent = e.indent();
    let s = if col < indent {
        e.fill_to(col, indent)
    } else if e.language().tabs {
        "\t".into()
    } else {
        // Spaces to the next multiple of the step.
        let step = e.indent_step().max(1);
        " ".repeat(step - col % step)
    };
    e.insert_text(&s);
    Ok(())
}

/// Replaces the character under the cursor; a tab is replaced only by the
/// character that fills its last column, and line breaks never
/// (`KEY1.BND:428-438`).
/// Types `c` over the character at the cursor (a tab only when this is
/// its last column), or after it at the end of a line.
fn overstrike_text(e: &mut Editor, c: &str) {
    let dot = e.dot();
    let t = e.text();
    let replace = match t.char_at(dot) {
        None | Some('\n') => false,
        Some('\t') => column_of(t, dot) % 8 == 7,
        Some(_) => true,
    };
    if replace {
        let next = t.next_grapheme(dot);
        e.delete(dot, next);
    }
    e.insert_text(c);
}

/// Tab in overstrike mode: replaces the text up to the next tab stop with a
/// tab (`KEY1.BND:440-445`).
fn overstrike_tab(e: &mut Editor) -> CommandResult {
    let dot = e.dot();
    let t = e.text();
    let col = column_of(t, dot);
    let end = pos_at_column(t, dot, col + 8 - col % 8);
    e.delete(dot, end);
    e.insert_text("\t");
    Ok(())
}

/// `u` and `i`: move a line, keeping to the column the first of a run of
/// them started in (`EDFUNC.RAT:60-104`). New: with no line to move to, to
/// the end of the file going down, or its start going up, keeping the
/// column for coming back; already there, the column is forgotten, so the
/// next starts afresh (as VS Code; the original stayed at the column).
fn hug_move(e: &mut Editor, down: bool) -> CommandResult {
    if e.shell_recall(down) {
        return Ok(());
    }
    let b = e.buffer_id();
    let wrap = e.buffers[b].wrap;
    let dot = e.dot();
    let edge = if down {
        e.next_row(e.view(e.current), dot)
            .is_none()
            .then(|| e.text().len())
    } else {
        e.previous_row(e.view(e.current), dot)
            .is_none()
            .then_some(0)
    };
    if edge == Some(dot) {
        e.clear_hug();
        return Ok(());
    }
    // In a buffer that wraps, the column in the row. New: at a line's end,
    // its column too, so a run never goes further right than it began (as
    // VS Code); the original kept to line ends.
    let col = e.hug().unwrap_or_else(|| {
        if wrap {
            e.row_column(e.view(e.current), dot)
        } else {
            column_of(e.text(), dot)
        }
    });
    e.set_hug(col);
    if let Some(p) = edge {
        e.set_dot(p);
        return Ok(());
    }
    if down {
        scroll_next_row(e);
    } else {
        scroll_previous_row(e);
    }
    let p = if wrap {
        e.pos_in_row(e.view(e.current), e.dot(), col)
    } else {
        pos_at_column(e.text(), e.dot(), col)
    };
    e.set_dot(p);
    Ok(())
}

/// Moves past the next word: over anything that isn't a word (stopping at a
/// line end without cross-lines), then over the word (`WORD.RAT:7-17`).
fn next_word(e: &mut Editor) -> CommandResult {
    let t = e.text();
    let p = word::next(|i| t.char_at(i), e.dot(), e.cross_lines());
    e.set_dot(p);
    Ok(())
}

/// Moves to the start of the previous word (`WORD.RAT:19-32`).
fn previous_word(e: &mut Editor) -> CommandResult {
    let t = e.text();
    let p = word::previous(|i| t.char_at(i), e.dot(), e.cross_lines());
    e.set_dot(p);
    Ok(())
}

/// The start of the line's text, after its indentation (the original's
/// `mp_beginning_of_line` for plain text).
pub(crate) fn first_nonblank(e: &Editor) -> usize {
    let t = e.text();
    let mut p = t.bol(e.dot());
    while matches!(t.char_at(p), Some(' ' | '\t')) {
        p += 1;
    }
    p
}

fn first_nonblank_column(e: &Editor) -> usize {
    column_of(e.text(), first_nonblank(e))
}

/// Replaces the line's indentation with tabs and spaces to `col`, unless the
/// line is blank.
fn reindent(e: &mut Editor, col: usize) {
    let text_start = first_nonblank(e);
    let bol = e.text().bol(text_start);
    let blank = matches!(e.text().char_at(text_start), None | Some('\n'));
    e.set_dot(bol);
    e.delete(bol, text_start);
    if !blank {
        let s = e.fill_to(0, col);
        e.insert_text(&s);
    }
}

/// `^B` and `^V`: indent or exdent the line by the indent step, make that
/// the buffer's indent, and move to the next line (`INDENT.RAT` `do_indent`).
fn do_indent(e: &mut Editor, more: bool) -> CommandResult {
    if indent_selection(e, more)? {
        return Ok(());
    }
    let cur = first_nonblank_column(e);
    let step = e.indent_step();
    let col = if more {
        cur + step
    } else {
        cur.saturating_sub(step)
    };
    e.set_indent(col);
    reindent(e, col);
    next_line(e);
    Ok(())
}

/// New: with a selection, `^B`, `^V`, Shift+Tab and insert-mode Tab shift
/// every line it touches by the indent step instead (blank lines left
/// alone), keeping the selection, as one undo step. A selection ending at a
/// line's start doesn't take that line. Whether there was one.
pub(crate) fn indent_selection(e: &mut Editor, more: bool) -> Result<bool, CommandError> {
    let Some((start, end)) = e.selection(e.current).filter(|(a, b)| a < b) else {
        return Ok(false);
    };
    e.check_changeable()?;
    let starts = crate::lines::line_starts(e, start, end);
    let step = e.indent_step();
    let ends = e.selection_ends();
    e.seal_groups();
    // From the last line up, so the earlier lines' starts stay where they
    // are; the selection's ends follow the edits.
    for &bol in starts.iter().rev() {
        e.set_dot(bol);
        let cur = first_nonblank_column(e);
        let col = if more {
            cur + step
        } else {
            cur.saturating_sub(step)
        };
        reindent(e, col);
    }
    e.select_on_undo(ends);
    e.cursor_to_selection_head();
    e.select_on_redo();
    e.seal_groups();
    Ok(true)
}

/// `exdent_line_in_place`: the line's indentation back a step, as other
/// editors' Shift+Tab; the cursor stays with the text (or within what's
/// left of the indentation), and the line's new indentation is the
/// buffer's indent. With a selection, its lines.
fn exdent_line_in_place(e: &mut Editor) -> CommandResult {
    if indent_selection(e, false)? {
        return Ok(());
    }
    let dot = e.dot();
    let text_start = first_nonblank(e);
    let bol = e.text().bol(text_start);
    let col = first_nonblank_column(e).saturating_sub(e.indent_step());
    let indent = e.fill_to(0, col);
    let n = indent.chars().count();
    e.set_indent(col);
    e.set_dot(bol);
    e.delete(bol, text_start);
    e.insert_text(&indent);
    let dot = if dot >= text_start {
        bol + n + (dot - text_start)
    } else {
        bol + (dot - bol).min(n)
    };
    e.set_dot(dot);
    Ok(())
}

/// Insert-mode `^E` and `^W`, also in templates: change the buffer's indent
/// by the step and reindent this line to it (`INSERT.RAT`
/// `in_increase_indent`).
pub(crate) fn change_indent(e: &mut Editor, more: bool) {
    let step = e.indent_step();
    let indent = e.indent();
    let col = if more {
        indent + step
    } else {
        indent.saturating_sub(step)
    };
    e.set_indent(col);
    let text_start = first_nonblank(e);
    let bol = e.text().bol(text_start);
    e.set_dot(bol);
    e.delete(bol, text_start);
    // A blank line gets the indentation too, ready for typing.
    let s = e.fill_to(0, col);
    e.insert_text(&s);
    end_of_line(e);
}
