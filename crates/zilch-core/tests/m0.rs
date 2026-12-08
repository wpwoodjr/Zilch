//! Milestone M0 behaviour: viewing, scrolling, saving and exiting.
//! Each test names the original routine it reproduces (on `window-last`).

mod harness;
use harness::{Harness, numbered_lines};

/// 10 rows: 8 text rows, a mode line, and the message line.
fn ten_rows(text: &str) -> Harness {
    Harness::new(40, 10, text)
}

#[test]
fn shows_the_file_with_a_mode_line() {
    let h = ten_rows("first\nsecond\n");
    let rows = h.rows();
    assert_eq!(rows[0], "first");
    assert_eq!(rows[1], "second");
    assert_eq!(rows[8], "test.txt                          UTF-8");
    assert_eq!(rows.len(), 10);
    assert_eq!(h.cursor(), (0, 0));
}

#[test]
fn next_line_scrolls_one_line_at_the_bottom() {
    // EDFUNC.RAT scroll_next_line: move down; if off screen, scroll one line.
    let mut h = ten_rows(&numbered_lines(20));
    h.keys("jjjjjjj");
    assert_eq!(h.cursor(), (0, 7));
    assert_eq!(h.rows()[0], "line 1");
    h.keys("j");
    assert_eq!(h.rows()[0], "line 2");
    assert_eq!(h.cursor(), (0, 7));
    h.keys("k");
    assert_eq!(h.cursor(), (0, 6));
}

#[test]
fn repeat_count_repeats_the_command() {
    let mut h = ten_rows(&numbered_lines(20));
    h.keys("3j");
    assert_eq!(h.cursor(), (0, 3));
    h.keys("12j");
    assert_eq!(h.rows()[7], "line 16");
}

#[test]
fn next_screen_first_brings_the_cursor_line_to_the_top() {
    // EDFUNC.RAT next_screen.
    let mut h = ten_rows(&numbered_lines(40));
    h.keys("jj");
    h.keys("n");
    assert_eq!(h.rows()[0], "line 3");
    assert_eq!(h.cursor(), (0, 0));
    h.keys("n");
    assert_eq!(h.rows()[0], "line 10");
    h.keys("y");
    assert_eq!(h.rows()[0], "line 3");
}

#[test]
fn half_screens() {
    // EDFUNC.RAT next_half_screen / previous_half_screen: (height+1)/2 lines.
    let mut h = ten_rows(&numbered_lines(40));
    h.keys("b");
    assert_eq!(h.cursor(), (0, 4));
    h.keys("b");
    assert_eq!(h.rows()[0], "line 5");
    assert_eq!(h.cursor(), (0, 4));
    // Back four lines: the cursor reaches the top row without scrolling.
    h.keys("g");
    assert_eq!(h.rows()[0], "line 5");
    assert_eq!(h.cursor(), (0, 0));
}

#[test]
fn beginning_and_last_lines_of_file() {
    // EDFUNC.RAT beginning_of_file, goto_last_lines_of_file.
    let mut h = ten_rows(&numbered_lines(40));
    h.keys("e");
    assert_eq!(h.rows()[0], "line 33");
    assert_eq!(h.rows()[7], "line 40");
    assert_eq!(h.cursor(), (0, 0));
    h.keys("t");
    assert_eq!(h.rows()[0], "line 1");
}

#[test]
fn scroll_one_line_keeps_the_cursor_on_screen() {
    // KEY1.BND scroll_one_line_up (^J) / scroll_one_line_down (^K).
    let mut h = ten_rows(&numbered_lines(40));
    h.keys("^J");
    assert_eq!(h.rows()[0], "line 2");
    assert_eq!(h.cursor(), (0, 0));
    h.keys("^K^K");
    assert_eq!(h.rows()[0], "line 1");
}

#[test]
fn ends_of_line_toggles() {
    let mut h = ten_rows("hello world\n");
    h.keys("m");
    assert_eq!(h.cursor(), (11, 0));
    h.keys("m");
    assert_eq!(h.cursor(), (0, 0));
}

#[test]
fn character_movement_steps_over_whole_graphemes() {
    let mut h = ten_rows("e\u{301}x\n");
    h.keys("l");
    assert_eq!(h.editor.cursor_position(), 2);
    h.keys("h");
    assert_eq!(h.editor.cursor_position(), 0);
}

#[test]
fn long_lines_are_truncated_with_a_dollar() {
    // SCREEN.RAT sc_fill_window: `$` in the last column, in a buffer whose
    // lines don't wrap (text wraps to start with: `wu` turns it off).
    let mut h = Harness::new(10, 5, "0123456789abcdefghij\nshort\n");
    h.keys("wu");
    assert_eq!(h.message(), "Long lines don't wrap.");
    assert_eq!(h.rows()[0], "012345678$");
    // New: the cursor's line slides half a row at a time to keep the
    // cursor in view, with `$` at the left for what's hidden.
    h.keys("8l");
    assert_eq!((h.rows()[0].as_str(), h.cursor()), ("012345678$", (8, 0)));
    h.keys("l");
    assert_eq!((h.rows()[0].as_str(), h.cursor()), ("$56789abc$", (5, 0)));
    h.keys("mm");
    assert_eq!((h.rows()[0].as_str(), h.cursor()), ("$defghij", (8, 0)));
    // Only the cursor's line slides.
    h.keys("j");
    assert_eq!(h.rows()[0], "012345678$");
}

#[test]
fn control_characters_and_tabs() {
    let h = ten_rows("a\tb\x01\x7f\n");
    assert_eq!(h.rows()[0], "a       b^A\\177");
}

#[test]
fn unbound_key_rings_the_bell_and_cancels_the_count() {
    let mut h = ten_rows(&numbered_lines(20));
    h.keys("5Q");
    assert_eq!(h.bells, 1);
    h.keys("j");
    assert_eq!(h.cursor(), (0, 1));
}

#[test]
fn moving_far_recentres_the_window() {
    // SCREEN.RAT sc_fill_window: cursor line placed (height-1)/2 rows down.
    let mut h = ten_rows(&numbered_lines(100));
    // Lines 1-9 are 7 characters each, so character 70 is on line 10, just
    // below the window.
    h.keys("70l");
    assert_eq!(h.rows()[0], "line 7");
    assert_eq!(h.cursor(), (7, 3));
    // Character 370 is on line 48.
    h.keys("300l");
    assert_eq!(h.rows()[3], "line 48");
    assert_eq!(h.cursor().1, 3);
}

#[test]
fn write_round_trips_crlf_and_8_bit_files() {
    let original = b"caf\xe9\r\nna\xefve\r\n".to_vec();
    let mut h = Harness::with_bytes(40, 10, &original);
    assert!(h.rows()[8].ends_with("Windows-1252 CRLF"));
    h.files.clear();
    h.keys("^T");
    assert_eq!(h.files["test.txt"], original);
    assert_eq!(h.message(), "Wrote test.txt");
}

#[test]
fn paste_inserts_text_and_marks_the_buffer_modified() {
    let mut h = ten_rows("world\n");
    h.paste("hello\r\n");
    assert_eq!(h.text(), "hello\nworld\n");
    assert!(h.rows()[8].starts_with("test.txt *"));
    h.keys("^T");
    assert_eq!(h.files["test.txt"], b"hello\nworld\n");
    assert!(h.rows()[8].starts_with("test.txt "));
    assert!(!h.rows()[8].starts_with("test.txt *"));
}

#[test]
fn new_file() {
    let mut h = Harness::empty(40, 10);
    h.open("new.txt");
    assert_eq!(h.message(), "New file: new.txt");
    h.paste("x");
    h.keys("^T");
    assert_eq!(h.files["new.txt"], b"x");
}

#[test]
fn an_unreadable_file_is_never_overwritten() {
    let mut h = Harness::empty(40, 10);
    h.unreadable.push("secret.txt".into());
    h.open("secret.txt");
    assert!(h.message().starts_with("Can't read secret.txt"));
    h.keys("^T");
    assert!(!h.files.contains_key("secret.txt"));
    assert!(h.message().starts_with("Can't write secret.txt"));
}

#[test]
fn keys_wait_while_a_file_is_being_read() {
    let mut h = Harness::empty(40, 10);
    h.files
        .insert("slow.txt".into(), numbered_lines(20).into_bytes());
    h.answer_immediately = false;
    h.open("slow.txt");
    h.keys("jjj");
    assert_eq!(h.cursor(), (0, 0));
    h.answer();
    assert_eq!(h.cursor(), (0, 3));
}

#[test]
fn exit() {
    let mut h = ten_rows("x\n");
    h.keys("^M");
    assert!(h.exited);
}

#[test]
fn redraw() {
    let mut h = ten_rows("x\n");
    h.keys("r");
    assert_eq!(h.redraws, 1);
}

#[test]
fn bindings_files_load_on_top_of_the_defaults() {
    let mut h = ten_rows(&numbered_lines(20));
    h.editor
        .load_bindings("user.bnd", "next_line <Down>\nmacro_1 z\n\tjj\n", &|_| None);
    assert!(h.editor.binding_warnings().is_empty());
    h.keys("<Down>z");
    assert_eq!(h.cursor(), (0, 3));
}

#[test]
fn arrow_keys_move_like_h_j_k_l() {
    // WOOD/VT.BND: arrows bound to the same commands as h j k l.
    let mut h = ten_rows(&numbered_lines(20));
    h.keys("<Down><Down><Right><Right><Right>");
    assert_eq!(h.cursor(), (3, 2));
    h.keys("<Left><Up>");
    // k goes to the start of the previous line.
    assert_eq!(h.cursor(), (0, 1));
}

#[test]
fn home_and_end() {
    let mut h = ten_rows("hello world\n");
    h.keys("lll<End>");
    assert_eq!(h.cursor(), (11, 0));
    h.keys("<End>");
    assert_eq!(h.cursor(), (11, 0));
    h.keys("<Home>");
    assert_eq!(h.cursor(), (0, 0));
}

#[test]
fn page_down_and_up_always_move_a_whole_screen() {
    // WOOD/VT.BND: Next Screen is WTN, Prev Screen is WTY.
    let mut h = ten_rows(&numbered_lines(40));
    h.keys("jj<PageDown>");
    // Unlike n, which would first bring line 3 to the top.
    assert_eq!(h.rows()[0], "line 8");
    assert_eq!(h.cursor(), (0, 0));
    h.keys("<PageDown>");
    assert_eq!(h.rows()[0], "line 15");
    h.keys("<PageUp>");
    assert_eq!(h.rows()[0], "line 8");
    assert_eq!(h.cursor(), (0, 0));
    h.keys("2<PageDown>");
    assert_eq!(h.rows()[0], "line 22");
    assert_eq!(h.bells, 0);
}

#[test]
fn beginning_of_window() {
    let mut h = ten_rows(&numbered_lines(40));
    h.keys("jjjjlwt");
    assert_eq!(h.cursor(), (0, 0));
}

#[test]
fn default_bindings_load_cleanly() {
    let h = ten_rows("");
    assert!(
        h.editor.binding_warnings().is_empty(),
        "{:?}",
        h.editor.binding_warnings()
    );
}

#[test]
fn delete_key_deletes_the_next_character() {
    // KEY1.BND delete_next_character, bound to the VT Remove key.
    let mut h = ten_rows("ab\ncd\n");
    h.keys("<Delete>");
    assert_eq!(h.text(), "b\ncd\n");
    // With cross-lines (the default) it joins lines at a line end.
    h.keys("<End><Delete>");
    assert_eq!(h.text(), "bcd\n");
    h.keys("<Delete><Delete><Delete>");
    assert_eq!(h.text(), "b");
}

#[test]
fn without_cross_lines_delete_stops_at_the_line_end() {
    let mut h = ten_rows("ab\ncd\n");
    h.editor.set_cross_lines(false);
    h.keys("<End><Delete>");
    assert_eq!(h.text(), "ab\ncd\n");
}
