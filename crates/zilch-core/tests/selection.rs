//! Selection (new; the original had marks and `Save`).

mod harness;

use harness::{Harness, numbered_lines};
use zilch_core::Style;

fn with_default(text: &str) -> Harness {
    Harness::new(40, 10, text)
}

/// The highlighted text, its rows joined by `|`.
fn selected(h: &Harness) -> String {
    h.editor
        .render()
        .rows
        .iter()
        .map(|r| {
            r.spans
                .iter()
                .filter(|s| s.style == Style::Selected)
                .map(|s| s.text.as_str())
                .collect::<String>()
        })
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("|")
}

#[test]
fn shift_with_a_movement_selects() {
    let mut h = with_default("one two three\nfour\n");
    h.keys("<S-Right><S-Right><S-Right>");
    assert_eq!(selected(&h), "one");
    assert_eq!(h.cursor(), (3, 0));
    // Back over where it began: the other way.
    h.keys("<S-Left><S-Left><S-Left><S-Left>");
    assert_eq!(selected(&h), "");
    h.keys("<S-Down>");
    assert_eq!(selected(&h), "one two three");
    // Up and Down keep the column.
    h.keys("<Up><Right><Right><Right><Right><S-Down>");
    assert_eq!(selected(&h), "two three|four");
    // A repeat count extends it through every repeat.
    h.keys("<C-S-End>");
    assert_eq!(selected(&h), "two three|four");
    h.keys("<C-S-Home>");
    assert_eq!(selected(&h), "one ");
    h.keys("<C-Home><A-2><S-Right>");
    assert_eq!(selected(&h), "on");
}

/// Alt+Shift with H, E and M selects to where Alt with them goes: the
/// file's start and end, and the ends of the line (the user's,
/// 2026-12-29); in insert mode too.
#[test]
fn alt_shift_h_e_and_m_select() {
    let mut h = with_default("one two\nfour\n");
    h.keys("<Right><Right><Right><A-E>");
    assert_eq!(selected(&h), " two|four");
    h.keys("<A-H>");
    assert_eq!(selected(&h), "one");
    h.keys("<Esc><End><A-M>");
    assert_eq!(selected(&h), "one two");
    h.keys("<A-M>");
    assert_eq!(selected(&h), "");
    // In insert mode, and Alt alone only goes.
    h.keys("`<C-Home><A-E>");
    assert_eq!(selected(&h), "one two|four");
    h.keys("<A-h>");
    assert_eq!((selected(&h), h.cursor()), ("".into(), (0, 0)));
    // The Move menu's m, with Shift.
    h.keys("<Esc><End>emM");
    assert_eq!(selected(&h), "one two");
}

#[test]
fn moving_without_shift_ends_it_and_left_and_right_go_to_its_ends() {
    let mut h = with_default("one two three\nfour\n");
    h.keys("<Right><Right><Right><Right><S-Right><S-Right><S-Right>");
    assert_eq!(selected(&h), "two");
    h.keys("<Left>");
    assert_eq!((selected(&h).as_str(), h.cursor()), ("", (4, 0)));
    h.keys("<S-Right><S-Right><S-Right><Right>");
    assert_eq!((selected(&h).as_str(), h.cursor()), ("", (7, 0)));
    // Selected backwards, the same.
    h.keys("<S-Left><S-Left><S-Left><Right>");
    assert_eq!((selected(&h).as_str(), h.cursor()), ("", (7, 0)));
    h.keys("<S-Left><S-Left><S-Left><Down>");
    assert_eq!((selected(&h).as_str(), h.cursor()), ("", (4, 1)));
}

#[test]
fn scrolling_and_modes_keep_it_and_editing_ends_it() {
    let mut h = with_default(&numbered_lines(30));
    h.keys("<S-Down>");
    assert_eq!(selected(&h), "line 1");
    // Scrolling moves the cursor to stay in the window, but not the
    // selection, which extends from where it was.
    h.keys("<C-Down><C-Down><C-Down>");
    assert_eq!(selected(&h), "");
    h.keys("<C-Up><C-Up><C-Up>");
    assert_eq!(selected(&h), "line 1");
    h.keys("<S-Down>");
    assert_eq!(selected(&h), "line 1|line 2");
    // Insert mode keeps it (Esc in control mode ends it first); typing
    // replaces it.
    h.keys("`");
    assert_eq!(selected(&h), "line 1|line 2");
    h.keys("Z");
    assert_eq!(selected(&h), "");
    assert!(h.text().starts_with("Zline 3\n"));
}

#[test]
fn a_click_ends_it_and_each_window_has_its_own() {
    let mut h = with_default(&numbered_lines(30));
    h.keys("<S-Right><S-Right>");
    h.click(2, 0);
    assert_eq!(selected(&h), "");
    // Two windows on one buffer: rows 0-3 and 5-7. The lower one is
    // current; a click in the upper one leaves its selection.
    h.keys("<A-z>wh");
    h.keys("<S-Right><S-Right><S-Right>");
    assert_eq!(selected(&h), "lin");
    h.click(1, 0);
    assert_eq!(selected(&h), "lin");
    assert_eq!(h.cursor(), (0, 1));
}

#[test]
fn select_names_need_a_movement() {
    let mut h = Harness::new(40, 10, "");
    let source = "%mode control\n\n{{select_next_line a}} {{select_undo b}} {{select_ c}}\n";
    h.editor.load_markdown_bindings("mine", source);
    let warnings = h.editor.binding_warnings().join("\n");
    assert!(!warnings.contains("select_next_line"), "{warnings}");
    assert!(
        warnings.contains("unknown command: select_undo"),
        "{warnings}"
    );
    assert!(
        warnings.contains("unknown command: select_\n")
            || warnings.ends_with("unknown command: select_"),
        "{warnings}"
    );
}

/// Home goes to the line's text first, then its start; Ctrl
/// with Left, Right, Home and End move by words and to the file's ends.
#[test]
fn home_and_the_ctrl_keys() {
    let mut h = with_default("one\n    two three\nfour\n");
    h.keys("<Down><End><Home>");
    assert_eq!(h.cursor(), (4, 1));
    h.keys("<Home>");
    assert_eq!(h.cursor(), (0, 1));
    h.keys("<Home>");
    assert_eq!(h.cursor(), (4, 1));
    h.keys("<C-Right>");
    assert_eq!(h.cursor(), (7, 1));
    h.keys("<C-Left>");
    assert_eq!(h.cursor(), (4, 1));
    h.keys("<C-End>");
    assert_eq!(h.cursor(), (0, 3));
    h.keys("<C-Home>");
    assert_eq!(h.cursor(), (0, 0));
    // In insert mode too, and Shift+Home selects to the text.
    h.keys("<Esc><Down><End><S-Home>");
    assert_eq!(selected(&h), "two three");
}

/// `^H`, which many terminals send for Ctrl+Backspace, deletes the
/// previous word in control and insert modes and at prompts.
#[test]
fn control_h_deletes_a_word() {
    for before in ["", "<Esc>"] {
        let mut h = with_default("one two three\n");
        h.keys("<C-Right><C-Right>");
        h.keys(before);
        h.keys("^H");
        assert_eq!(h.text(), "one  three\n", "{before}");
        h.keys("<C-Delete>");
        assert_eq!(h.text(), "one \n", "{before}");
    }
    let mut h = with_default("one two\n");
    h.keys("^Gone two^H");
    let row = h.rows().last().cloned().unwrap_or_default();
    assert!(row.ends_with("one"), "{row}");
}

/// At prompts, Esc aborts and `^V` puts in what was copied, a copied line
/// without its line break.
#[test]
fn prompts_abort_with_esc_and_paste() {
    let mut h = with_default("2\none two\n");
    h.keys("^C^G^V");
    let row = h.rows().last().cloned().unwrap_or_default();
    assert!(row.ends_with("? 2"), "{row}");
    h.keys("^[");
    assert_eq!(h.message(), "Aborted.");
    h.keys("^G^V^M");
    assert_eq!(h.cursor(), (0, 1));
}

/// Esc aborts a prompt (the original typed it); `\` before it types one,
/// in the find box too.
#[test]
fn esc_aborts_a_search() {
    let mut h = Harness::new(40, 10, "one\ntwo\x1b\n");
    h.keys("^G1^[");
    assert_eq!(h.message(), "Aborted.");
    assert_eq!(selected(&h), "");
    // \ then Esc looks for an Esc.
    h.keys("^F\\\\^[<Esc>");
    assert_eq!(h.cursor().1, 1, "{}", h.message());
}

/// In `default`, dragging selects; the selection stays when the button is
/// let go, and Shift with a movement key extends it.
#[test]
fn dragging_selects() {
    use zilch_core::MouseKind::{Drag, Press, Release};
    let mut h = with_default("one two three\nfour five\n");
    h.mouse(Press, 0, 4);
    h.mouse(Drag, 0, 6);
    assert_eq!(selected(&h), "tw");
    h.mouse(Drag, 1, 2);
    h.mouse(Release, 1, 2);
    assert_eq!(selected(&h), "two three|fo");
    assert_eq!(h.message(), "");
    h.keys("<S-Right>");
    assert_eq!(selected(&h), "two three|fou");
    // Backwards, then a click ends it.
    h.mouse(Press, 1, 4);
    h.mouse(Drag, 0, 8);
    h.mouse(Release, 0, 8);
    assert_eq!(selected(&h), "three|four");
    h.click(1, 0);
    assert_eq!(selected(&h), "");
    // The wheel leaves it.
    h.mouse(Press, 0, 0);
    h.mouse(Drag, 0, 3);
    h.mouse(Release, 0, 3);
    h.mouse(zilch_core::MouseKind::ScrollDown, 0, 0);
    h.mouse(zilch_core::MouseKind::ScrollUp, 0, 0);
    assert_eq!(selected(&h), "one");
}

/// Shift+click extends the selection, or makes one from the cursor.
#[test]
fn shift_click_selects_to_the_pointer() {
    use zilch_core::{Button, Mods, Mouse, MouseKind};
    let mut h = with_default("one two three\nfour five\n");
    let shift_click = |h: &mut Harness, row, col| {
        for kind in [MouseKind::Press, MouseKind::Release] {
            h.mouse_event(Mouse {
                kind,
                button: Button::Left,
                mods: Mods(Mods::SHIFT),
                row,
                col,
            });
        }
    };
    h.keys("<Right><Right><Right><Right>");
    shift_click(&mut h, 0, 7);
    assert_eq!(selected(&h), "two");
    shift_click(&mut h, 1, 4);
    assert_eq!(selected(&h), "two three|four");
}

/// A double-click selects a word, a triple-click the line.
#[test]
fn double_and_triple_clicks_select_a_word_and_a_line() {
    let mut h = with_default("let foo_bar = 12;\nnext\n");
    h.click(0, 6);
    h.click(0, 6);
    // Words as moving by words sees them, `_` a letter.
    assert_eq!(selected(&h), "foo_bar");
    h.click(0, 6);
    assert_eq!(selected(&h), "let foo_bar = 12;");
    assert_eq!(h.cursor(), (0, 1), "the line break too");
    // Punctuation is a character; a run of spaces, the run.
    h.tick(1000);
    h.click(0, 16);
    h.click(0, 16);
    assert_eq!(selected(&h), ";");
    h.tick(2000);
    h.click(0, 14);
    h.click(0, 14);
    assert_eq!(selected(&h), "12");
    // Past the line's end, the word before it.
    h.tick(3000);
    h.click(1, 20);
    h.click(1, 20);
    assert_eq!(selected(&h), "next");
}

/// New: `_` is a letter in words (plan section 8), for moving by words too.
#[test]
fn an_identifier_is_one_word() {
    let mut h = Harness::new(40, 10, "foo_bar _x y\n");
    h.keys("<C-Right>");
    assert_eq!(h.cursor(), (7, 0));
    h.keys("<C-Right>");
    assert_eq!(h.cursor(), (10, 0));
    h.keys("<C-Left>");
    assert_eq!(h.cursor(), (8, 0));
}

/// `^C` and `^X` copy and cut the selection to `Save` and the system
/// clipboard; `^V` puts it in.
#[test]
fn copy_cut_and_paste_a_selection() {
    let mut h = with_default("one two three\n");
    h.keys("<S-Right><S-Right><S-Right>^C");
    assert_eq!(h.message(), "Copied 3 characters.");
    assert_eq!(h.clipboard.as_deref(), Some("one"));
    assert_eq!(selected(&h), "one", "copying keeps it");
    h.keys("<End>^V");
    assert_eq!(h.text(), "one two threeone\n");
    // Cut, in one undo step.
    h.keys("<Home><C-S-Right>^X");
    assert_eq!(h.text(), " two threeone\n");
    assert_eq!(h.clipboard.as_deref(), Some("one"));
    h.keys("^Z");
    assert_eq!(h.text(), "one two threeone\n");
}

/// With nothing selected, `^C` and `^X` take the line, and `^V` puts it in
/// above the cursor's line, the cursor staying where it was in its line.
#[test]
fn copy_and_cut_take_the_line_with_nothing_selected() {
    let mut h = with_default("one\ntwo\nthree\n");
    h.keys("^C");
    assert_eq!(h.message(), "Copied the line.");
    assert_eq!(h.clipboard.as_deref(), Some("one\n"));
    h.keys("<Down><Down><Right><Right>^V");
    assert_eq!(h.text(), "one\ntwo\none\nthree\n");
    assert_eq!(h.cursor(), (2, 3));
    h.keys("^X");
    assert_eq!(h.message(), "Cut the line.");
    assert_eq!(h.text(), "one\ntwo\none\n");
    // The last line, with no line break, goes in as a line all the same.
    let mut h = with_default("one\ntwo");
    h.keys("<Down>^C<Up>^V");
    assert_eq!(h.text(), "two\none\ntwo");
}

/// A count takes that many lines, as far as the file goes; a selection is
/// taken as it is.
#[test]
fn copy_and_cut_take_a_count_of_lines() {
    let mut h = with_default("one\ntwo\nthree\nfour\n");
    h.keys("<Down><Right><A-2>^X");
    assert_eq!(h.message(), "Cut 2 lines.");
    assert_eq!(h.text(), "one\nfour\n");
    assert_eq!(h.clipboard.as_deref(), Some("two\nthree\n"));
    h.keys("^V");
    assert_eq!(h.text(), "one\ntwo\nthree\nfour\n");
    h.keys("^Z^Z");
    assert_eq!(h.text(), "one\ntwo\nthree\nfour\n", "one undo step each");
    h.keys("<C-Home><A-3>^C");
    assert_eq!(h.message(), "Copied 3 lines.");
    assert_eq!(h.clipboard.as_deref(), Some("one\ntwo\nthree\n"));
    h.keys("<A-9>^C");
    assert_eq!(h.message(), "Copied 4 lines.");
    h.keys("<S-Right><A-2>^X");
    assert_eq!(h.message(), "Cut 1 character.");
    assert_eq!(h.text(), "ne\ntwo\nthree\nfour\n");
}

/// Lines cut one straight after another are collected; anything in between,
/// or cutting a selection, starts afresh.
#[test]
fn cuts_in_a_row_collect_the_lines() {
    let mut h = with_default("one\ntwo\nthree\nfour\nfive");
    h.keys("^X^X");
    assert_eq!(h.message(), "Cut 2 lines.");
    assert_eq!(h.clipboard.as_deref(), Some("one\ntwo\n"));
    // With a count too.
    h.keys("<A-2>^X");
    assert_eq!(h.message(), "Cut 4 lines.");
    assert_eq!(h.text(), "five");
    h.keys("^V");
    assert_eq!(h.text(), "one\ntwo\nthree\nfour\nfive");
    // Each cut is an undo step of its own.
    h.keys("^Z^Z");
    assert_eq!(h.text(), "three\nfour\nfive");
    h.keys("^X");
    assert_eq!(h.clipboard.as_deref(), Some("three\n"));
    // Moving in between.
    h.keys("<Right>^X");
    assert_eq!(h.message(), "Cut the line.");
    assert_eq!(h.clipboard.as_deref(), Some("four\n"));
    // Past the last line, what was cut is kept, and goes in as lines.
    h.keys("^X^X");
    assert_eq!(h.message(), "There's no line here to cut.");
    assert_eq!(h.text(), "");
    h.keys("^V");
    assert_eq!(h.text(), "four\nfive\n");
    // A selection isn't added, nor added to.
    h.keys("<C-Home>^X<S-Right>^X");
    assert_eq!(h.clipboard.as_deref(), Some("f"));
    h.keys("^X");
    assert_eq!(h.clipboard.as_deref(), Some("ive\n"));
}

#[test]
fn a_paste_takes_a_count() {
    let mut h = with_default("one\ntwo");
    h.keys("<Right>^C<A-3>^V");
    assert_eq!(h.text(), "one\none\none\none\ntwo");
    assert_eq!(h.cursor(), (1, 3));
    h.keys("^Z");
    assert_eq!(h.text(), "one\ntwo", "one undo step");
    h.keys("<C-Home><S-End>^C<C-End><A-2>^V");
    assert_eq!(h.text(), "one\ntwooneone");
    // A last line with no line break.
    let mut h = with_default("one");
    h.keys("^C<A-2>^V");
    assert_eq!(h.text(), "one\none\none");
    h.keys(&"<A-9>".repeat(12));
    h.keys("^V");
    assert_eq!(h.message(), "That's too much to paste.");
    assert_eq!(h.text(), "one\none\none");
}

/// `<FocusLost>` (bound to `clipboard_may_be_stale`): something newer may
/// be on the system clipboard, so `^V` says to use the terminal's paste,
/// until Zilch copies again.
#[test]
fn after_losing_focus_paste_says_to_use_the_terminals() {
    let mut h = with_default("one two\n");
    h.keys("<S-Right><S-Right><S-Right>^C");
    h.editor.handle_focus(true);
    h.editor.handle_focus(false);
    h.keys("<End>^V");
    assert!(
        h.message().contains("use the terminal's paste"),
        "{}",
        h.message()
    );
    assert_eq!(h.text(), "one two\n");
    // The selection survives losing focus.
    assert_eq!(selected(&h), "");
    h.keys("<S-Left>^C<End>^V");
    assert_eq!(h.text(), "one twoo\n");
    // Unbound, losing focus changes nothing: a file can choose.
    let mut h = with_default("one\n");
    h.editor.load_markdown_bindings("mine", "%mode control\n");
    h.editor.handle_focus(false);
    assert_eq!((h.message().as_str(), h.bells), ("", 0));
}

/// Where the front end can read the system clipboard, `^V` puts in what's
/// on it, copied in Zilch or elsewhere, losing focus or not, and at a
/// prompt too; Zilch's own copy of a line still goes above the line (the
/// user's, 2026-12-28).
#[test]
fn paste_reads_the_system_clipboard_where_it_can() {
    let mut h = with_default("one\ntwo\n");
    h.editor.set_clipboard_readable(true);
    h.keys("^C<Down>^V");
    assert_eq!(h.text(), "one\none\ntwo\n");
    // Over a selection, which waits for the clipboard: a line selected,
    // with its line break or without, is replaced.
    h.keys("<S-Down>^V");
    assert_eq!(h.text(), "one\none\none\n");
    h.keys("<Up><S-End>^V");
    assert_eq!(h.text(), "one\none\none\n");
    h.keys("^Z^Z");
    assert_eq!(h.text(), "one\none\ntwo\n");
    // Lines selected and copied, the same.
    h.keys("<C-Home><S-Down>^C<Down><S-End>^V");
    assert_eq!(h.text(), "one\none\none\n");
    h.keys("^Z");
    // Copied elsewhere: at the cursor, its line breaks Zilch's.
    h.clipboard = Some("x\r\ny".into());
    h.editor.handle_focus(false);
    h.keys("<C-End>^V");
    assert_eq!(
        (h.text(), h.message()),
        ("one\none\ntwo\nx\ny".into(), "".into())
    );
    // With a count, as one undo step.
    h.clipboard = Some("ab".into());
    h.keys("<A-3>^V");
    assert_eq!(h.text(), "one\none\ntwo\nx\nyababab");
    h.keys("^Z");
    assert_eq!(h.text(), "one\none\ntwo\nx\ny");
    // At a prompt.
    h.clipboard = Some("two".into());
    h.keys("<C-Home>^F^V");
    assert!(h.rows()[0].contains(" two "), "{}", h.screen());
    h.keys("<Enter><Esc>");
    assert_eq!(
        h.editor.cursor_position(),
        "one\none\ntwo".len(),
        "{}",
        h.screen()
    );
    // Unreadable, it's as before: after losing focus, the terminal's paste.
    h.clipboard = None;
    h.editor.handle_focus(false);
    h.keys("^V");
    assert!(
        h.message().contains("use the terminal's paste"),
        "{}",
        h.message()
    );
}

/// A selection is marks 1 and 2, so selecting between them gets it back
/// once it's ended.
#[test]
fn a_selection_sets_the_marks() {
    let mut h = Harness::new(40, 10, "one two three\n");
    h.keys("<Right><Right><Right><Right><S-Right><S-Right><S-Right>");
    assert_eq!(selected(&h), "two");
    // Left goes to its start, ending it; the marks stay.
    h.keys("<Left>");
    assert_eq!((selected(&h).as_str(), h.cursor()), ("", (4, 0)));
    h.keys("<A-z>bkm");
    assert_eq!(selected(&h), "two");
}

/// `^C` and `^X` copy and cut, and `^V` puts it in; with nothing selected
/// `^X` cuts the line.
#[test]
fn control_c_and_x_copy_and_cut() {
    let mut h = Harness::new(40, 10, "one two\n");
    h.keys("<S-Right><S-Right><S-Right>^C");
    assert_eq!(h.clipboard.as_deref(), Some("one"));
    h.keys("<End>^V");
    assert_eq!(h.text(), "one twoone\n");
    h.keys("^X");
    assert_eq!(h.message(), "Cut the line.");
    assert_eq!(h.text(), "");
}

/// Replace-on-type: typing, Return, a paste and `^V` replace a selection,
/// Backspace and Delete delete it; undo brings it back selected.
#[test]
fn typing_replaces_a_selection_and_undo_brings_it_back() {
    let mut h = with_default("one two three\n");
    h.keys("<Right><Right><Right><Right><S-C-Right>");
    assert_eq!(selected(&h), "two");
    h.keys("`XY");
    assert_eq!(h.text(), "one XY three\n");
    // One step: the typing and the selection it replaced.
    h.keys("^Z");
    assert_eq!(h.text(), "one two three\n");
    assert_eq!(selected(&h), "two");
    // Backspace deletes it, and undo selects it again, the cursor at its
    // head.
    h.keys("<S-Left><S-Left>");
    assert_eq!(selected(&h), "t");
    h.keys("<Backspace>");
    assert_eq!(h.text(), "one wo three\n");
    h.keys("^Z");
    assert_eq!((selected(&h).as_str(), h.cursor()), ("t", (5, 0)));
    // Delete.
    h.keys("<S-Right><S-Right><Delete>");
    assert_eq!(h.text(), "one  three\n");
    h.keys("^Z");
    assert_eq!(selected(&h), "two");
    // Return.
    h.keys("^M");
    assert_eq!(h.text(), "one \n three\n");
    h.keys("^Z");
    // A paste, in one undo step with the selection.
    h.paste("2");
    assert_eq!(h.text(), "one 2 three\n");
    h.keys("^Z");
    assert_eq!(selected(&h), "two");
    // ^V over a selection, even of a copied line.
    h.keys("^C<Home>^C");
    assert_eq!(h.message(), "Copied the line.");
    h.keys("<Right><Right><Right><Right><S-C-Right>^V");
    assert_eq!(h.text(), "one one two three\n three\n");
    // Redo leaves nothing selected.
    h.keys("^Z^Y");
    assert_eq!(selected(&h), "");
}

/// Backspace in control mode deletes it, then insert mode.
#[test]
fn backspace_in_control_mode_deletes_a_selection() {
    let mut h = Harness::new(40, 10, "one two three\n");
    h.keys("<Right><Right><Right><Right><S-C-Right><Backspace>");
    assert_eq!(h.text(), "one  three\n");
    h.keys("Z<Esc>");
    assert_eq!(h.text(), "one Z three\n");
}

/// A search selects the match (plan section 8), without moving the marks.
#[test]
fn a_search_selects_the_match() {
    let mut h = Harness::new(40, 10, "one two three two\n");
    h.keys("<A-z>bk1^Ftwo<Esc>");
    assert_eq!((selected(&h).as_str(), h.cursor()), ("two", (7, 0)));
    // The marks are where they were: mark 1, then the search, then mark 2
    // from the end of the match.
    h.keys("<A-z>bk2<A-z>bkm");
    assert_eq!(selected(&h), "one two");
    // Searching again moves the selection on.
    h.keys("<F3>");
    assert_eq!((selected(&h).as_str(), h.cursor()), ("two", (17, 0)));
    // Left goes to its start; Backspace deletes it.
    h.keys("<Left>");
    assert_eq!((selected(&h).as_str(), h.cursor()), ("", (14, 0)));
    h.keys("<C-Home><F3><Backspace>");
    assert_eq!(h.text(), "one  three two\n");
    // Not found: nothing selected.
    h.keys("<Esc>^Fxyz<Esc><F3>");
    assert_eq!(h.message(), "Can't find it!");
    assert_eq!(selected(&h), "");
}

/// Tab and Shift+Tab shift every line a selection touches, keeping it, as
/// one undo step; a line it ends at the start of isn't taken.
#[test]
fn tab_and_shift_tab_indent_the_selected_lines() {
    let mut h = with_default("a\n  b\n\nc\nd\n");
    h.keys("<Right><S-Down><S-Down><S-Down>");
    assert_eq!(selected(&h), "  b|c");
    h.keys("`^I");
    assert_eq!(h.text(), "  a\n    b\n\n  c\nd\n");
    assert_eq!(selected(&h), "    b|  c");
    h.keys("<BackTab>");
    assert_eq!(h.text(), "a\n  b\n\nc\nd\n");
    h.keys("^I");
    assert_eq!(h.text(), "  a\n    b\n\n  c\nd\n");
    h.keys("^Z");
    assert_eq!(h.text(), "a\n  b\n\nc\nd\n");
    assert_eq!(selected(&h), "  b|c", "undo selects it again");
    // Shift+Tab in control mode too.
    let mut c = with_default("  a\n    b\n");
    c.keys("<S-Down><S-Down><BackTab>");
    assert_eq!(c.text(), "a\n  b\n");
    assert_eq!(selected(&c), "a|  b");
    // Without a selection, Shift+Tab in insert mode takes the line back a
    // step, the cursor staying in the text.
    let mut g = with_default("      foo bar\n");
    g.keys("<Esc><End><Left><Left><BackTab>");
    assert_eq!((g.text(), g.cursor()), ("    foo bar\n".into(), (9, 0)));
    g.keys("<Home><BackTab><BackTab><BackTab>");
    assert_eq!((g.text(), g.cursor()), ("foo bar\n".into(), (0, 0)));
    // Ending at a line's start leaves that line alone.
    let mut h = with_default("a\nb\nc\n");
    h.keys("<S-Down><S-Down>`^I");
    assert_eq!(h.text(), "  a\n  b\nc\n");
    assert_eq!(selected(&h), "  a|  b");
}

/// Change case acts on the selection, a search's too, and keeps it.
#[test]
fn change_case_acts_on_the_selection_and_keeps_it() {
    let mut h = Harness::new(40, 10, "One Two three\n");
    h.keys("<A-z>b^");
    h.keys("^Ftwo<Esc><A-z>bk^");
    assert_eq!(h.text(), "One TWO three\n");
    assert_eq!(selected(&h), "TWO");
    h.keys("^C");
    assert_eq!(h.editor.buffer_text("Save").as_deref(), Some("TWO"));
    h.keys("^Z");
    assert_eq!(h.text(), "One Two three\n");
    assert_eq!(selected(&h), "Two", "undo selects it again");
}

#[test]
fn undoing_a_cut_or_delete_selects_the_text_again() {
    // A search selects "two" without setting the marks.
    for (keys, what) in [("^X", "cut"), ("<Backspace>", "Backspace")] {
        let mut h = Harness::new(40, 10, "one two three\nfour\n");
        h.keys("^Ftwo<Esc>");
        assert_eq!(selected(&h), "two", "{what}");
        h.keys(keys);
        assert_eq!(h.text(), "one  three\nfour\n", "{what}");
        assert_eq!(selected(&h), "", "{what}");
        h.keys("^Z");
        assert_eq!(h.text(), "one two three\nfour\n", "{what}");
        assert_eq!(selected(&h), "two", "{what}: undo selects it again");
    }
    // A whole-line cut, with nothing selected: undo puts the line back,
    // with nothing to select.
    let mut h = Harness::new(40, 10, "one two three\nfour\n");
    h.keys("<Down>^X");
    assert_eq!(h.text(), "one two three\n");
    h.keys("^Z");
    assert_eq!(h.text(), "one two three\nfour\n");
    assert_eq!(selected(&h), "");
}

#[test]
fn shift_up_and_down_at_the_first_and_last_line_select_to_the_file_s_ends() {
    let mut h = with_default("one two\nthree");
    h.keys("<Right><Right><Right><Right><S-Up>");
    assert_eq!(selected(&h), "one ");
    h.keys("<Right><S-Down><S-Down>");
    assert_eq!(selected(&h), "two|three");
}
