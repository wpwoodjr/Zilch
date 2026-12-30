//! Milestone M0 behaviour: viewing, scrolling, saving and exiting.
//! Each test names the original routine it reproduces (on `window-last`).

mod harness;
use harness::{Harness, numbered_lines, without_buttons};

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
    // The encoding only if it isn't plain UTF-8.
    assert_eq!(without_buttons(&rows[8]), "<C> test.txt");
    assert_eq!(rows.len(), 10);
    assert_eq!(h.cursor(), (0, 0));
}

#[test]
fn next_line_scrolls_one_line_at_the_bottom() {
    // EDFUNC.RAT scroll_next_line: move down; if off screen, scroll one line.
    let mut h = ten_rows(&numbered_lines(20));
    h.keys("xjxjxjxjxjxjxj");
    assert_eq!(h.cursor(), (0, 7));
    assert_eq!(h.rows()[0], "line 1");
    h.keys("xj");
    assert_eq!(h.rows()[0], "line 2");
    assert_eq!(h.cursor(), (0, 7));
    h.keys("xk");
    assert_eq!(h.cursor(), (0, 6));
}

#[test]
fn repeat_count_repeats_the_command() {
    let mut h = ten_rows(&numbered_lines(20));
    h.keys("3xj");
    assert_eq!(h.cursor(), (0, 3));
    h.keys("12xj");
    assert_eq!(h.rows()[7], "line 16");
}

#[test]
fn next_screen_first_brings_the_cursor_line_to_the_top() {
    // EDFUNC.RAT next_screen.
    let mut h = ten_rows(&numbered_lines(40));
    h.bind(&["next_screen <F5>", "previous_screen <F6>"]);
    h.keys("xjxj");
    h.keys("<F5>");
    assert_eq!(h.rows()[0], "line 3");
    assert_eq!(h.cursor(), (0, 0));
    h.keys("<F5>");
    assert_eq!(h.rows()[0], "line 10");
    h.keys("<F6>");
    assert_eq!(h.rows()[0], "line 3");
}

#[test]
fn half_screens() {
    // EDFUNC.RAT next_half_screen / previous_half_screen: (height+1)/2 lines.
    let mut h = ten_rows(&numbered_lines(40));
    h.bind(&["next_half_screen <F5>", "previous_half_screen <F6>"]);
    h.keys("<F5>");
    assert_eq!(h.cursor(), (0, 4));
    h.keys("<F5>");
    assert_eq!(h.rows()[0], "line 5");
    assert_eq!(h.cursor(), (0, 4));
    // Back four lines: the cursor reaches the top row without scrolling.
    h.keys("<F6>");
    assert_eq!(h.rows()[0], "line 5");
    assert_eq!(h.cursor(), (0, 0));
}

#[test]
fn beginning_and_last_lines_of_file() {
    // EDFUNC.RAT beginning_of_file, goto_last_lines_of_file.
    let mut h = ten_rows(&numbered_lines(40));
    h.bind(&["goto_last_lines_of_file <F5>"]);
    h.keys("<F5>");
    assert_eq!(h.rows()[0], "line 33");
    assert_eq!(h.rows()[7], "line 40");
    assert_eq!(h.cursor(), (0, 0));
    h.keys("<C-Home>");
    assert_eq!(h.rows()[0], "line 1");
}

#[test]
fn scroll_one_line_keeps_the_cursor_on_screen() {
    // KEY1.BND scroll_one_line_up (^J) / scroll_one_line_down (^K).
    let mut h = ten_rows(&numbered_lines(40));
    h.keys("<C-Down>");
    assert_eq!(h.rows()[0], "line 2");
    assert_eq!(h.cursor(), (0, 0));
    h.keys("<C-Up><C-Up>");
    assert_eq!(h.rows()[0], "line 1");
}

#[test]
fn ends_of_line_toggles() {
    let mut h = ten_rows("hello world\n");
    h.bind(&["ends_of_line <F5>"]);
    h.keys("<F5>");
    assert_eq!(h.cursor(), (11, 0));
    h.keys("<F5>");
    assert_eq!(h.cursor(), (0, 0));
}

#[test]
fn character_movement_steps_over_whole_graphemes() {
    let mut h = ten_rows("e\u{301}x\n");
    h.keys("<Right>");
    assert_eq!(h.editor.cursor_position(), 2);
    h.keys("<Left>");
    assert_eq!(h.editor.cursor_position(), 0);
}

#[test]
fn long_lines_are_truncated_with_a_dollar() {
    // SCREEN.RAT sc_fill_window: `$` in the last column, in a buffer whose
    // lines don't wrap (text wraps to start with: toggle_wrap turns it
    // off).
    let mut h = Harness::new(10, 5, "0123456789abcdefghij\nshort\n");
    h.bind(&["ends_of_line <F5>"]);
    h.keys("bw");
    assert_eq!(h.message(), "Long lines don't wrap.");
    assert_eq!(h.rows()[0], "012345678$");
    // New: the cursor's line slides half a row at a time to keep the
    // cursor in view, with `$` at the left for what's hidden.
    h.keys("8<Right>");
    assert_eq!((h.rows()[0].as_str(), h.cursor()), ("012345678$", (8, 0)));
    h.keys("<Right>");
    assert_eq!((h.rows()[0].as_str(), h.cursor()), ("$56789abc$", (5, 0)));
    h.keys("<F5><F5>");
    assert_eq!((h.rows()[0].as_str(), h.cursor()), ("$defghij", (8, 0)));
    // Only the cursor's line slides.
    h.keys("xj");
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
    h.keys("5Y");
    assert_eq!(h.bells, 1);
    h.keys("xj");
    assert_eq!(h.cursor(), (0, 1));
}

#[test]
fn moving_far_recentres_the_window() {
    // SCREEN.RAT sc_fill_window: cursor line placed (height-1)/2 rows down.
    let mut h = ten_rows(&numbered_lines(100));
    // Lines 1-9 are 7 characters each, so character 70 is on line 10, just
    // below the window.
    h.keys("70<Right>");
    assert_eq!(h.rows()[0], "line 7");
    assert_eq!(h.cursor(), (7, 3));
    // Character 370 is on line 48.
    h.keys("300<Right>");
    assert_eq!(h.rows()[3], "line 48");
    assert_eq!(h.cursor().1, 3);
}

#[test]
fn write_round_trips_crlf_and_8_bit_files() {
    let original = b"caf\xe9\r\nna\xefve\r\n".to_vec();
    let mut h = Harness::with_bytes(60, 10, &original);
    assert!(without_buttons(&h.rows()[8]).ends_with("Windows-1252 CRLF"));
    h.files.clear();
    h.keys("^S");
    assert_eq!(h.files["test.txt"], original);
    assert_eq!(h.message(), "Wrote test.txt");
}

#[test]
fn paste_inserts_text_and_marks_the_buffer_modified() {
    let mut h = ten_rows("world\n");
    h.keys("`");
    h.paste("hello\r\n");
    h.keys("<Esc>");
    assert_eq!(h.text(), "hello\nworld\n");
    assert!(h.rows()[8].starts_with("<C> test.txt *"));
    h.keys("^S");
    assert_eq!(h.files["test.txt"], b"hello\nworld\n");
    assert_eq!(without_buttons(&h.rows()[8]), "<C> test.txt");
}

#[test]
fn new_file() {
    let mut h = Harness::empty(40, 10);
    h.open("new.txt");
    assert_eq!(h.message(), "New file: new.txt");
    h.keys("`");
    h.paste("x");
    h.keys("<Esc>^S");
    assert_eq!(h.files["new.txt"], b"x");
}

#[test]
fn an_unreadable_file_is_never_overwritten() {
    let mut h = Harness::empty(40, 10);
    h.unreadable.push("secret.txt".into());
    h.open("secret.txt");
    assert!(h.message().starts_with("Can't read secret.txt"));
    h.keys("^S");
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
    h.keys("xjxjxj");
    assert_eq!(h.cursor(), (0, 0));
    h.answer();
    assert_eq!(h.cursor(), (0, 3));
}

#[test]
fn exit() {
    let mut h = ten_rows("x\n");
    h.keys("^Q");
    assert!(h.exited);
}

#[test]
fn redraw() {
    let mut h = ten_rows("x\n");
    h.keys("^L");
    assert_eq!(h.redraws, 1);
}

/// `default` with more at the end, as a copy of it with changes would be.
fn new_and(extra: &str) -> String {
    let new = zilch_core::md_bindings::built_in("default").expect("default");
    format!("{new}\n{extra}")
}

#[test]
fn a_copy_of_new_can_add_keys() {
    let mut h = ten_rows(&numbered_lines(20));
    let source = new_and("%mode control\n| {{macro <F5> = <Down><Down>}} | Down two lines. |\n");
    h.editor.load_markdown_bindings("mine.md", &source);
    assert!(
        h.editor.binding_warnings().is_empty(),
        "{:?}",
        h.editor.binding_warnings()
    );
    h.keys("<Down><F5>");
    assert_eq!(h.cursor(), (0, 3));
}

/// A keypad map of one's own, as in the original's `WOOD/EDT.BND`:
/// `mode_N` switches to it, and `mode_0` back to control mode.
#[test]
fn mode_n_switches_key_maps_and_mode_0_is_control() {
    let mut h = ten_rows(&numbered_lines(20));
    let source = new_and(
        "%mode control\n{{mode_7 <F5>}} {{mode_1 <F7>}} {{mode_3 <F8>}}\n\
         %mode 7\n{{next_line z}} {{mode_0 <F5>}}\n",
    );
    h.editor.load_markdown_bindings("edt.md", &source);
    assert!(
        h.editor.binding_warnings().is_empty(),
        "{:?}",
        h.editor.binding_warnings()
    );
    h.keys("<F5>");
    assert_eq!(h.message(), "Mode 7");
    h.keys("zz");
    assert_eq!(h.cursor(), (0, 2));
    // Control's keys aren't in map 7.
    h.keys("<Down>");
    assert_eq!((h.cursor(), h.bells), ((0, 2), 1));
    h.keys("<F5>");
    assert_eq!(h.message(), "Mode 0");
    h.keys("xj");
    assert_eq!(h.cursor(), (0, 3));
    // Map 1 is insert mode.
    h.keys("<F7>ab");
    assert!(h.text().contains("abline 4"), "{}", h.text());
    h.keys("<Esc>");
    // Prompts are entered only by the commands that ask.
    h.keys("<F8>");
    assert_eq!(h.message(), "Can't switch to mode 3.");
}

/// The example in bindings/README.md, added to `default`, loads cleanly and
/// does what it says.
#[test]
fn the_bindings_readmes_example_works() {
    // As checked out on Windows, with CRLF line ends.
    let readme = include_str!("../../../bindings/README.md").replace("\r\n", "\n");
    let example = readme
        .split("```markdown\n")
        .nth(1)
        .and_then(|rest| rest.split("```").next())
        .expect("an example");
    let mut h = ten_rows(&numbered_lines(40));
    h.editor
        .load_markdown_bindings("mine.md", &new_and(example));
    assert!(
        h.editor.binding_warnings().is_empty(),
        "{:?}",
        h.editor.binding_warnings()
    );
    // E goes to the very end; e is as it was, the Editing menu (whose
    // Move menu's t goes to the top).
    h.keys("E`X<Esc>");
    assert!(h.text().ends_with("X"), "{}", h.text());
    h.keys("emt");
    assert_eq!(h.cursor(), (0, 0));
    assert!(h.rows()[0].starts_with("line 1"), "{:?}", h.rows());
    // F5 to key map 7 and back.
    // Right is next_word there (Zilch's stops at the end of a word).
    h.keys("<C-Home><F5><Down><Right>");
    assert_eq!(h.cursor(), (4, 1));
    h.keys("j");
    assert_eq!(h.bells, 1);
    h.keys("<F5>xj");
    assert_eq!(h.cursor(), (0, 2));
    // Help shows the new section.
    let help = h.editor.help_markdown();
    assert!(
        help.contains("| `F5` | Key map 7, for the arrow keys. |"),
        "{help}"
    );
}

#[test]
fn arrow_keys_move_like_h_l_i_u() {
    // WOOD/VT.BND: Left and Right are h and l. Up and Down were k and j,
    // to the start of the line; now they keep the column, like i and u
    // (plan section 8).
    let mut h = ten_rows(&numbered_lines(20));
    h.keys("<Down><Down><Right><Right><Right>");
    assert_eq!(h.cursor(), (3, 2));
    h.keys("<Left><Up>");
    assert_eq!(h.cursor(), (2, 1));
    // previous_line still goes to the start of the previous line.
    h.keys("xk");
    assert_eq!(h.cursor(), (0, 0));
    // In insert mode too.
    let text = numbered_lines(20);
    h.keys("xj`<Right><Right><Down>");
    assert_eq!(h.editor.cursor_position(), text.find("line 3").unwrap() + 2);
    h.keys("<Esc>");
}

#[test]
fn up_and_down_at_the_first_and_last_line_go_to_its_start_or_end() {
    // New (plan section 8), as VS Code: with no line to go to, to the
    // file's start or end, keeping the column for coming back; already
    // there, the column is forgotten.
    let mut h = ten_rows("alpha\nbravo charlie\ndelta");
    h.keys("xj<Right><Right><Right><Up>");
    assert_eq!(h.cursor(), (3, 0));
    h.keys("<Up>");
    assert_eq!(h.cursor(), (0, 0));
    h.keys("<Down>");
    assert_eq!(h.cursor(), (3, 1), "the column kept");
    h.keys("<Up><Up><Up><Down>");
    assert_eq!(h.cursor(), (0, 1), "the column forgotten");
    h.keys("<Right><Right><Right><Right><Down>");
    assert_eq!(h.cursor(), (4, 2));
    h.keys("<Down>");
    assert_eq!(h.cursor(), (5, 2));
    h.keys("<Up>");
    assert_eq!(h.cursor(), (4, 1), "the column kept");
    // Forgotten at the end of the file: the next starts from its column,
    // never going further right, even on a longer line (the original kept
    // to line ends).
    h.keys("<Down><Down><Down><Up>");
    assert_eq!(h.cursor(), (5, 1));
    // Up again (the original's i was the same command).
    h.keys("<Up>");
    assert_eq!(h.cursor(), (5, 0));
    h.keys("<Up>");
    assert_eq!(h.cursor(), (0, 0));
}

#[test]
fn home_and_end() {
    let mut h = ten_rows("hello world\n");
    h.keys("<Right><Right><Right><End>");
    assert_eq!(h.cursor(), (11, 0));
    h.keys("<End>");
    assert_eq!(h.cursor(), (11, 0));
    h.keys("<Home>");
    assert_eq!(h.cursor(), (0, 0));
}

/// Page Down and Page Up are the original's n and y (the user's,
/// 2026-12-30; they went to the window's top first, WOOD/VT.BND's WTN and
/// WTY): the first Page Down brings the cursor's line to the top, and
/// Page Up keeps the cursor's row on the screen; both keep its column.
#[test]
fn page_down_and_up_are_n_and_y() {
    let mut h = ten_rows(&numbered_lines(40));
    h.keys("xjxj<PageDown>");
    assert_eq!(h.rows()[0], "line 3");
    assert_eq!(h.cursor(), (0, 0));
    h.keys("<PageDown>");
    assert_eq!(h.rows()[0], "line 10");
    // Its row on the screen, and its column (the user's, 2026-12-30).
    h.keys("<Down><Right><PageUp>");
    assert_eq!(h.rows()[0], "line 3");
    assert_eq!(h.cursor(), (1, 1));
    // The first brings line 4 up, the second goes a screen on.
    h.keys("2<PageDown>");
    assert_eq!(h.rows()[0], "line 11");
    assert_eq!(h.bells, 0);
}

/// A run of Page Down and Page Up keeps to the column it started in, past
/// shorter lines, as Up and Down do, and Up and Down after them too.
#[test]
fn page_keys_keep_the_column() {
    let text: String = (1..=40)
        .map(|i| {
            if i == 9 {
                "x\n".to_string()
            } else {
                format!("line {i:02}\n")
            }
        })
        .collect();
    let mut h = ten_rows(&text);
    h.keys("<End><Left><PageDown>");
    assert_eq!(h.rows()[0], "line 08");
    assert_eq!(h.cursor(), (6, 0));
    // The short line 9, at its end.
    h.keys("<Down>");
    assert_eq!(h.cursor(), (1, 1));
    // Its line to the top, then a screen on, at the column again.
    h.keys("<PageDown>");
    assert_eq!((h.rows()[0].as_str(), h.cursor()), ("x", (1, 0)));
    h.keys("<PageDown>");
    assert_eq!((h.rows()[0].as_str(), h.cursor()), ("line 16", (6, 0)));
    h.keys("<PageUp>");
    assert_eq!((h.rows()[0].as_str(), h.cursor()), ("x", (1, 0)));
    h.keys("<Down>");
    assert_eq!(h.cursor(), (6, 1));
}

/// With Shift, Page Down goes down a screen at once, wherever the cursor
/// is, as bringing its line up would select nothing (the user's bug,
/// 2026-12-30: it selected only from the window's top).
#[test]
fn shift_page_down_selects_from_anywhere() {
    let mut h = ten_rows(&numbered_lines(40));
    h.keys("<Down><Down><S-PageDown>^C");
    let copied = h.clipboard.clone().unwrap_or_default();
    assert!(copied.starts_with("line 3\n"), "{copied:?}");
    assert!(copied.lines().count() > 3, "{copied:?}");
}

#[test]
fn beginning_of_window() {
    let mut h = ten_rows(&numbered_lines(40));
    h.keys("xjxjmjmj<Right>wt");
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

/// New: `<Resize>` comes after the windows are fitted to the new size;
/// `default` leaves it unbound, so a resize says nothing.
#[test]
fn a_resize_is_an_event() {
    let mut h = ten_rows("x\n");
    h.editor.handle_resize(40, 12);
    assert_eq!((h.message().as_str(), h.bells), ("", 0));
    h.bind(&["display_window_status <Resize>"]);
    h.editor.handle_resize(40, 14);
    assert!(h.message().contains("Line: 1/2"), "{}", h.message());
}

/// New: an unbound key says so, as well as ringing the bell, which many
/// terminals don't sound.
#[test]
fn an_unbound_key_says_so() {
    let mut h = ten_rows("x\n");
    h.keys("<F12>");
    assert_eq!(
        (h.message().as_str(), h.bells),
        ("F12 isn't bound to anything.", 1)
    );
    h.keys("<A-z>ez");
    assert_eq!(h.message(), "Alt+Z e z isn't bound to anything.");
    h.keys("`^N");
    assert_eq!(h.message(), "^N isn't bound to anything.");
    h.keys("<Esc>");
    // At a prompt the message line is the question: only the bell.
    h.keys("^Gab<F5>");
    assert_eq!(h.bells, 4);
    let bottom = h.rows().last().cloned().unwrap_or_default();
    assert!(bottom.trim_end().ends_with("ab"), "{bottom}");
    assert!(!bottom.contains("isn't bound"), "{bottom}");
}

/// New: a paste is the `<Paste>` key, so the bindings decide what it does.
/// `default` inserts it in insert and control modes and into the answer at a
/// prompt, and in readonly mode says how to leave it.
#[test]
fn a_paste_does_what_its_mode_binds() {
    let mut h = ten_rows("abcdef\nxyz\n");
    h.keys("br");
    h.paste("12");
    assert_eq!((h.text().as_str(), h.bells), ("abcdef\nxyz\n", 1));
    assert_eq!(
        h.message(),
        "test.txt is in readonly mode; Alt+Z b r leaves it."
    );
    // Control mode: put in, not run as commands, as one undo step.
    h.keys("br");
    h.paste("wd\nq");
    assert_eq!(h.text(), "wd\nqabcdef\nxyz\n");
    h.keys("^Z");
    assert_eq!(h.text(), "abcdef\nxyz\n");
    // Insert mode: one undo step.
    h.keys("`q");
    h.paste("12\n3");
    h.keys("<Esc>");
    assert_eq!(h.text(), "q12\n3abcdef\nxyz\n");
    h.keys("^Z");
    assert_eq!(h.text(), "qabcdef\nxyz\n");
    // At a prompt: without its line breaks, but for what to search for, in
    // the find box.
    h.keys("^F");
    h.paste("f\nx");
    let top = h.screen().lines().next().unwrap_or("").to_string();
    assert!(
        top.contains("f<newline>x") && top.contains("1 of 1"),
        "{top}"
    );
    h.keys("<Esc>wb");
    h.paste("x\nyz");
    assert!(h.rows().last().unwrap().ends_with(": xyz"));
    h.keys("<Esc>");
}
