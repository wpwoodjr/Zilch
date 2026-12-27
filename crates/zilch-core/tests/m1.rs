//! Milestone M1 behaviour: insert and overstrike modes, more movement, undo,
//! prompts and exiting. Each test names the original routine it reproduces
//! (on `window-last`), or says what is new.

mod harness;
use harness::{Harness, numbered_lines, without_buttons};

/// 10 rows: 8 text rows, a mode line, and the message line.
fn ten_rows(text: &str) -> Harness {
    Harness::new(40, 10, text)
}

fn mode_line(h: &Harness) -> String {
    h.rows()[8].clone()
}

fn bottom(h: &Harness) -> String {
    h.rows()[9].clone()
}

/// The original's insert mode, where the rest of the line moves to the next
/// row while inserting (`insert=split`); `default`'s doesn't.
const SPLIT_INSERT: &str =
    "%define 1 insert write indicator=I insert=split exit=control cursor=blinking-bar menu\n";

/// An overstrike mode, which `default` lacks, as the original had it: F9 from
/// control mode, and Insert from insert mode, switch to it; Insert switches
/// back to insert mode, and Esc to control mode.
const OVERSTRIKE: &str = r"%define 2 overstrike write indicator=O insert=nosplit exit=control
%mode control
{{enter_overstrike_mode <F9>}}
%mode insert
{{macro <Insert> = <Esc><F9>}}
%mode overstrike
{{overstrike \40-~ <NonASCII> <S-Space> \\\0-\177 \\<NonASCII>}}
{{paste_over <Paste>}}
{{exit_overstrike_mode <Esc>}}
{{macro <Insert> = <Esc><Esc>}}
{{overstrike_tab <Tab>}}
";

// ---- Insert mode -----------------------------------------------------------

#[test]
fn esc_enters_and_leaves_insert_mode() {
    // KEY1.BND enter_insert_mode, exit_insert_mode; INSERT.RAT in_enter.
    let mut h = ten_rows("world\n");
    h.keys("<Esc>");
    assert!(mode_line(&h).starts_with("<I> test.txt"));
    h.keys("hello <Esc>");
    assert_eq!(h.text(), "hello world\n");
    assert!(mode_line(&h).starts_with("<C> test.txt *"));
    assert_eq!(h.cursor(), (6, 0));
}

#[test]
fn backtick_enters_insert_mode() {
    // ZILCH.DOC 2.1; WOOD/NEW.DOC item 19.7; WOOD/VT.BND. In `default` a
    // backtick in insert mode types itself: Esc leaves.
    let mut h = ten_rows("\n");
    h.keys("`ab<Esc>");
    assert_eq!(h.text(), "ab\n");
    assert!(mode_line(&h).starts_with("<C> test.txt"));
}

#[test]
fn backslash_types_the_next_character_as_it_is() {
    // MAPPINGS.RAT mp_get_mapping with no template for the character.
    // the original's \ in insert mode; `default`'s types itself. In test notation
    // `\\` is the backslash key.
    let mut h = ten_rows("\n");
    h.bind(&["get_mapping <F5>"]);
    h.keys("`<F5>`<F5>\\\\x<F5>^Gy<F5>\\177z<Esc>");
    assert_eq!(h.text(), "`\\x\x07yz\n");
}

#[test]
fn the_rest_of_the_line_moves_to_the_next_row_while_inserting() {
    // INSERT.RAT in_reenter: on a terminal that can insert lines, the rest
    // of the line goes to a new line at the cursor's column. Only the screen
    // changes; the text doesn't.
    let mut h = ten_rows("hello world\nnext\n");
    h.bind_markdown(SPLIT_INSERT);
    h.keys("<C-Right><Right><Esc>");
    assert_eq!(h.rows()[0], "hello");
    assert_eq!(h.rows()[1], "      world");
    assert_eq!(h.rows()[2], "next");
    assert_eq!(h.cursor(), (6, 0));
    h.keys("big ");
    assert_eq!(h.rows()[0], "hello big");
    assert_eq!(h.rows()[1], "          world");
    assert_eq!(h.text(), "hello big world\nnext\n");
    h.keys("<Esc>");
    assert_eq!(h.rows()[0], "hello big world");
    assert_eq!(h.rows()[1], "next");
}

#[test]
fn inserting_at_the_end_of_a_line_opens_a_blank_row() {
    let mut h = ten_rows("one\ntwo\n");
    h.bind_markdown(SPLIT_INSERT);
    h.keys("<End><Esc>");
    assert_eq!(h.rows()[0], "one");
    assert_eq!(h.rows()[1], "");
    assert_eq!(h.rows()[2], "two");
}

#[test]
fn return_and_rubout_in_insert_mode() {
    // INSERT.RAT in_carriage_return, in_delete_previous_character.
    let mut h = ten_rows("ab\n");
    h.keys("<Right><Esc>^Mx\\177\\177\\177");
    assert_eq!(h.text(), "b\n");
    assert_eq!(h.cursor(), (0, 0));
}

#[test]
fn rubout_without_cross_lines_stops_at_the_line_start() {
    let mut h = ten_rows("ab\ncd\n");
    h.editor.set_cross_lines(false);
    h.keys("mj<Esc>\\177");
    assert_eq!(h.text(), "ab\ncd\n");
    h.keys("<Esc><Backspace>");
    assert_eq!(h.text(), "ab\ncd\n");
}

#[test]
fn rubout_in_control_mode_deletes_and_enters_insert_mode() {
    // KEY1.BND delete_and_enter_insert_mode.
    let mut h = ten_rows("abc\n");
    h.keys("<Right><Right><Backspace>x");
    assert_eq!(h.text(), "axc\n");
    assert!(mode_line(&h).starts_with("<I>"));
}

#[test]
fn space_enters_insert_mode_and_types_a_space() {
    // KEY1.BND macro_x \40: ^[\40.
    let mut h = ten_rows("ab\n");
    h.keys("<Right> x");
    assert_eq!(h.text(), "a xb\n");
}

#[test]
fn delete_key_in_control_mode_enters_insert_mode() {
    // WOOD/VT.BND Remove (macro_7): delete next character, enter insert.
    let mut h = ten_rows("abc\n");
    h.keys("<Delete>x");
    assert_eq!(h.text(), "xbc\n");
    // In insert mode it only deletes.
    h.keys("<Delete><Delete>");
    assert_eq!(h.text(), "x\n");
    assert!(mode_line(&h).starts_with("<I>"));
}

#[test]
fn kill_to_the_start_of_the_line() {
    // EDFUNC.RAT kill_to_beginning_of_line, the original's ^U in insert mode
    // (`default`'s ^U doesn't keep what it deletes).
    let mut h = ten_rows("hello world\n");
    h.bind(&["kill_to_beginning_of_line <F5>"]);
    h.keys("<C-Right><Esc><F5>");
    assert_eq!(h.text(), " world\n");
    assert_eq!(h.editor.buffer_text("kill").as_deref(), Some("hello"));
}

#[test]
fn deleting_white_space() {
    // INDENT.RAT delete_white_space; KEY1.BND delete_white_space (^F, in
    // control mode and insert mode's in_delete_white_space).
    let mut h = ten_rows("a  \t b\n");
    h.bind_markdown(
        "%mode control\n{{delete_white_space <F5>}}\n\
         %mode insert\n{{in_delete_white_space <F5>}}\n",
    );
    h.keys("<Right><Right><F5>");
    assert_eq!(h.text(), "ab\n");
    assert!(mode_line(&h).starts_with("<I>"));
    h.keys("   <F5>");
    assert_eq!(h.text(), "ab\n");
}

#[test]
fn tab_inserts_a_tab() {
    // KEY1.BND tab_to_indent, with the default indent.
    let mut h = ten_rows("x\n");
    h.keys("<Esc>^I");
    assert_eq!(h.text(), "\tx\n");
}

#[test]
fn movement_in_insert_mode_stays_in_insert_mode() {
    // KEY1.BND in_previous_character etc.; WOOD/VT.BND arrows.
    let mut h = ten_rows("one two\nthree\n");
    h.keys("<Esc><C-Right><C-Right>x<C-Left><C-Left>y<C-A-z>mj<Right>z<Right><Down><Up><Left>");
    assert_eq!(h.text(), "yone twox\ntzhree\n");
    assert!(mode_line(&h).starts_with("<I>"));
    h.keys("<End>!<PageDown>");
    assert!(mode_line(&h).starts_with("<I>"));
}

#[test]
fn typing_unicode() {
    let mut h = ten_rows("\n");
    h.keys("`caf\u{e9} \u{4E2D}\u{6587}<Esc>");
    assert_eq!(h.text(), "caf\u{e9} \u{4E2D}\u{6587}\n");
    assert_eq!(h.rows()[0], "caf\u{e9} \u{4E2D}\u{6587}");
}

/// New: a click on the mode's letter in insert mode makes the file
/// readonly, and another goes back to insert mode (the user's, 2026-12-27;
/// it went to control mode, as the original's ^Q in insert mode did).
#[test]
fn the_mode_letter_in_insert_mode_toggles_readonly() {
    let mut h = ten_rows("\n");
    h.keys("`ab");
    h.click(8, 1);
    assert!(mode_line(&h).starts_with("<R> test.txt"), "{}", h.screen());
    h.click(8, 1);
    assert!(mode_line(&h).starts_with("<I> test.txt"), "{}", h.screen());
    h.keys("c");
    assert_eq!(h.text(), "abc\n");
    assert!(!h.exited);
}

// ---- Overstrike mode -------------------------------------------------------

#[test]
fn overstrike_replaces_characters_but_not_line_ends() {
    // KEY1.BND overstrike.
    let mut h = ten_rows("abc\ndef\n");
    h.bind_markdown(OVERSTRIKE);
    h.keys("<F9>");
    assert!(mode_line(&h).starts_with("<O> test.txt"));
    h.keys("XYZW<Esc>");
    assert_eq!(h.text(), "XYZW\ndef\n");
    assert!(mode_line(&h).starts_with("<C> test.txt"));
}

#[test]
fn overstrike_replaces_a_tab_only_at_its_last_column() {
    let mut h = ten_rows("a\tb\n");
    h.bind_markdown(OVERSTRIKE);
    h.keys("<F9>123456");
    assert_eq!(h.text(), "123456\tb\n");
    h.keys("7");
    assert_eq!(h.text(), "1234567\tb\n");
    h.keys("8");
    assert_eq!(h.text(), "12345678b\n");
}

#[test]
fn overstrike_tab_and_backslash() {
    // KEY1.BND overstrike_tab; overstrike \\\0-\177.
    let mut h = ten_rows("abcdefghij\n");
    // In test notation `\\` is the backslash key: \\ types a backslash,
    // and \ Esc an Esc character rather than leaving overstrike mode.
    h.bind_markdown(OVERSTRIKE);
    h.keys("<Right><F9>^I\\\\\\\\\\\\^[");
    assert_eq!(h.text(), "a\t\\\u{1b}\n");
    assert!(mode_line(&h).starts_with("<O>"));
}

#[test]
fn insert_key_switches_between_insert_and_overstrike() {
    // WOOD/VT.BND Insert Here.
    let mut h = ten_rows("abc\n");
    h.bind_markdown(OVERSTRIKE);
    h.keys("<Insert>");
    assert!(mode_line(&h).starts_with("<I>"));
    h.keys("<Insert>");
    assert!(mode_line(&h).starts_with("<O>"));
    h.keys("X<Insert>");
    assert!(mode_line(&h).starts_with("<I>"));
    h.keys("Y");
    assert_eq!(h.text(), "XYbc\n");
}

// ---- Movement --------------------------------------------------------------

#[test]
fn up_and_down_keep_the_column() {
    // EDFUNC.RAT scroll_next_line_col: the column is kept while Up and Down
    // (the original's i and u) are repeated, even across short lines.
    let mut h = ten_rows("abcdef\nab\nabcdef\n");
    h.keys("<Right><Right><Right><Right><Down>");
    assert_eq!(h.cursor(), (2, 1));
    h.keys("<Down>");
    assert_eq!(h.cursor(), (4, 2));
    h.keys("<Up><Up>");
    assert_eq!(h.cursor(), (4, 0));
    // Another command forgets the column.
    h.keys("<Down><Left><Down><Up>");
    assert_eq!(h.cursor(), (1, 1));
}

#[test]
fn down_from_the_end_of_a_line_keeps_its_column() {
    // New (plan section 8), as VS Code: the original kept to line ends,
    // reaching (3, 2).
    let mut h = ten_rows("ab\nabcdef\nabc\n");
    h.keys("<End><Down>");
    assert_eq!(h.cursor(), (2, 1), "not further right on a longer line");
    h.keys("<Down>");
    assert_eq!(h.cursor(), (2, 2));
}

#[test]
fn words() {
    // WORD.RAT with the default word classes A-Za-z~0-9,0-9~.A-Za-z,)
    let mut h = ten_rows("foo bar12 3.5x (a) caf\u{e9}\n");
    let mut stops = Vec::new();
    for _ in 0..6 {
        h.keys("<C-Right>");
        stops.push(h.cursor().0);
    }
    assert_eq!(stops, [3, 9, 14, 17, 18, 23]);
    let mut back = Vec::new();
    for _ in 0..6 {
        h.keys("<C-Left>");
        back.push(h.cursor().0);
    }
    // Backwards, "3.5x" splits at the "." as in the original: the scan
    // starts at the letter "x", in the word class.
    assert_eq!(back, [19, 17, 16, 12, 10, 4]);
}

#[test]
fn words_stop_at_line_ends_without_cross_lines() {
    let mut h = ten_rows("ab  \n  cd\n");
    h.editor.set_cross_lines(false);
    h.keys("<C-Right><C-Right>");
    assert_eq!(h.cursor(), (4, 0));
    h.keys("mj<C-Left>");
    assert_eq!(h.cursor(), (0, 1));
    h.editor.set_cross_lines(true);
    h.keys("<C-Right>");
    assert_eq!(h.cursor(), (4, 1));
}

// ---- Undo and redo (new) ---------------------------------------------------

#[test]
fn undo_and_redo_a_command() {
    let mut h = ten_rows("abc\n");
    h.keys("<Right><Backspace><Esc>");
    assert_eq!(h.text(), "bc\n");
    h.keys("<Right>^Z");
    assert_eq!(h.text(), "abc\n");
    assert_eq!(h.cursor(), (1, 0));
    assert_eq!(without_buttons(&mode_line(&h)), "<C> test.txt");
    h.keys("^Y");
    assert_eq!(h.text(), "bc\n");
    assert_eq!(h.cursor(), (0, 0));
    h.keys("^Y");
    assert_eq!(h.message(), "Nothing to redo.");
    assert_eq!(h.bells, 1);
}

#[test]
fn undo_takes_back_typing_through_the_last_return() {
    // As in every map: each command is a step, a run of typing is one, a
    // word at a time, back through the Return that began it, and a run of
    // Backspace is one.
    let mut h = ten_rows("\n");
    h.keys("`one^Mtwo^Mthr");
    h.keys("^Z");
    assert_eq!(h.text(), "one\ntwo\n");
    h.keys("^Z");
    assert_eq!(h.text(), "one\n");
    assert!(mode_line(&h).starts_with("<I>"));
    h.keys("^Y^Y");
    assert_eq!(h.text(), "one\ntwo\nthr\n");
    h.keys("\\177\\177");
    assert_eq!(h.text(), "one\ntwo\nt\n");
    h.keys("^Z");
    assert_eq!(h.text(), "one\ntwo\nthr\n");
    h.keys("<Esc>^Z^Z^Z");
    assert_eq!(h.text(), "\n");
    assert_eq!(h.cursor(), (0, 0));
}

/// New (the user's, 2026-12-26): typing is undone a word at a time, as in
/// VS Code but with Zilch's words: a character that doesn't go on with the
/// word just typed begins the next step; a run of Delete is one, as
/// Backspace's is.
#[test]
fn undo_takes_back_typing_a_word_at_a_time() {
    let mut h = ten_rows("\n");
    h.keys("`foo.bar(x2) = y_1");
    let mut seen = vec![];
    while !h.text().is_empty() && h.text() != "\n" {
        h.keys("^Z");
        seen.push(h.text().trim_end().to_string());
    }
    assert_eq!(seen, ["foo.bar(x2)", "foo.bar(x2", "foo.bar", "foo", ""]);
    h.keys("<Esc>");
    // From control mode too, where the first enters insert mode.
    for keys in ["`<Delete><Delete><Delete>^Z", "<Delete><Delete><Delete>^Z"] {
        let mut h = ten_rows("abcdef\n");
        h.keys(keys);
        assert_eq!(h.text(), "abcdef\n", "{keys}");
    }
}

#[test]
fn redo_puts_the_cursor_where_the_editing_ended() {
    // Moving after typing, still in insert mode, doesn't change where a
    // redo puts the cursor: after what it put back.
    let mut h = ten_rows("a\nb\nc\nd\n");
    h.keys("mjmjmj`X^MYZ<Up><Up><Up><Esc>");
    assert_eq!(h.text(), "a\nb\nc\nX\nYZd\n");
    assert_eq!(h.cursor(), (1, 1));
    h.keys("^Z^Z");
    assert_eq!(h.text(), "a\nb\nc\nd\n");
    h.keys("^Y");
    assert_eq!(h.cursor(), (1, 3));
    h.keys("^Y");
    assert_eq!(h.text(), "a\nb\nc\nX\nYZd\n");
    assert_eq!(h.cursor(), (2, 4));
}

#[test]
fn undoing_back_to_the_saved_text_clears_modified() {
    let mut h = ten_rows("abc\n");
    h.keys("`x<Esc>^S");
    assert_eq!(h.files["test.txt"], b"xabc\n");
    assert!(!mode_line(&h).contains('*'));
    h.keys("`y<Esc>");
    assert!(mode_line(&h).contains('*'));
    h.keys("^Z");
    assert!(!mode_line(&h).contains('*'));
    h.keys("^Z");
    assert!(mode_line(&h).contains('*'));
}

#[test]
fn a_macro_undoes_in_one_step() {
    // Space is a macro: ^[ then a space. Typing after it in insert mode
    // joins the same line's group.
    let mut h = ten_rows("ab\n");
    h.keys("<Right> xy<Esc>^Z");
    assert_eq!(h.text(), "ab\n");
}

#[test]
fn a_repeat_count_undoes_in_one_step() {
    let mut h = ten_rows("abcdef\n");
    h.keys("<End>3<Backspace><Esc>^Z");
    assert_eq!(h.text(), "abcdef\n");
}

#[test]
fn ctrl_shift_z_redoes() {
    let mut h = ten_rows("ab\n");
    h.keys("<Delete><Esc>^Z<C-S-z>");
    assert_eq!(h.text(), "b\n");
}

// ---- Prompts and exit ------------------------------------------------------

#[test]
fn exit_asks_to_save_the_current_file() {
    // EDIT.RAT q_ed_finish: "Save file [y]?"; anything but n saves.
    let mut h = ten_rows("abc\n");
    h.keys("`x<Esc>^Q");
    assert!(!h.exited);
    assert_eq!(bottom(&h), "Save file [Y/n]?");
    assert_eq!(h.cursor(), (17, 9));
    h.keys("^M");
    assert_eq!(h.files["test.txt"], b"xabc\n");
    assert!(h.exited);
}

#[test]
fn answering_no_exits_without_saving() {
    let mut h = ten_rows("abc\n");
    h.keys("`x<Esc>^Qno^M");
    assert_eq!(h.files["test.txt"], b"abc\n");
    assert!(h.exited);
}

#[test]
fn esc_aborts_the_prompt() {
    // PROMPT.BND pr_abort (the original's ^G).
    let mut h = ten_rows("abc\n");
    h.keys("`x<Esc>^Qn<Esc>");
    assert!(!h.exited);
    assert_eq!(h.message(), "Aborted.");
    assert_eq!(h.bells, 1);
    assert!(mode_line(&h).starts_with("<C> test.txt"));
    h.keys("<Right>");
    assert_eq!(h.cursor(), (2, 0));
}

#[test]
fn unmodified_exits_at_once() {
    let mut h = ten_rows("abc\n");
    h.keys("^Q");
    assert!(h.exited);
}

#[test]
fn prompt_line_editing() {
    // PROMPT.BND: ^D ^F back and forward, ^H start, ^E end, Rubout, ^U;
    // in `default` Left, Right, Home, End, Backspace and ^U.
    let mut h = ten_rows("abc\n");
    h.keys("`x<Esc>^Qabc<Left><Backspace>");
    assert_eq!(bottom(&h), "Save file [Y/n]? ac");
    assert_eq!(h.cursor(), (18, 9));
    h.keys("<Home>n<End>z<Left><Left><Right>^U");
    assert_eq!(bottom(&h), "Save file [Y/n]? z");
    h.keys("<Home>n<End>q<Home>");
    assert_eq!(bottom(&h), "Save file [Y/n]? nzq");
    assert_eq!(h.cursor(), (17, 9));
    h.keys("^M");
    assert!(h.exited);
    assert_eq!(h.files["test.txt"], b"abc\n");
}

#[test]
fn prompt_quoting() {
    // PROMPT.BND pr_special_character: \c literally, \@ for NUL, \ooo octal.
    let mut h = ten_rows("abc\n");
    h.keys("`x<Esc>^Q\\\\101\\\\^Gb");
    assert_eq!(bottom(&h), "Save file [Y/n]? A^Gb");
}

#[test]
fn prompt_recall() {
    // PROMPT.BND pr_previous_line (^B, `default`'s Up); recall starts with the
    // file names.
    let mut h = ten_rows("abc\n");
    h.keys("`x<Esc>^Q<Up>");
    assert_eq!(bottom(&h), "Save file [Y/n]? test.txt");
    h.keys("<Up>");
    assert_eq!(bottom(&h), "Save file [Y/n]?");
    h.keys("<Down>^Unope<Esc>");
    h.keys("^Q<Up>");
    // An aborted answer isn't remembered.
    assert_eq!(bottom(&h), "Save file [Y/n]? test.txt");
}

#[test]
fn alt_q_writes_everything_and_exits() {
    // KEY1.BND write_all_modified_files_and_exit (the original's ^Z,
    // the original's ^Q).
    let mut h = ten_rows("abc\n");
    h.keys("`x<Esc><A-q>");
    assert_eq!(h.files["test.txt"], b"xabc\n");
    assert!(h.exited);
    // Text with no file, here, is asked about (EDIT.RAT:192).
    let mut h = ten_rows("abc\n");
    h.keys("wbnotes^M`x<Esc><A-q>");
    assert_eq!(bottom(&h), "Save file [Y/n]?");
    assert!(!h.exited);
}

#[test]
fn write_all_modified_files() {
    let mut h = ten_rows("abc\n");
    h.keys("`x<Esc>be");
    assert_eq!(h.files["test.txt"], b"xabc\n");
    assert!(!h.exited);
    // FILEIO.RAT:152-174.
    assert_eq!(h.message(), "Wrote 1 file.");
}

#[test]
fn a_scratch_buffer_is_offered_for_saving_when_current() {
    // WOOD/NEW.DOC 29-Oct-1986: only the current buffer is asked about when
    // it has no file name; saving it asks for one (EDIT.RAT:187-205).
    let mut h = Harness::empty(40, 10);
    h.keys("`x<Esc>^Q^M");
    assert!(!h.exited);
    assert_eq!(h.rows()[9], "Write buffer main to file: ./");
    h.keys("new.txt^M");
    assert!(h.exited);
    assert_eq!(h.files["new.txt"], b"x");
}

#[test]
fn repeat_count_is_shown() {
    // KEY2.BND ky_repeat_count: "Repeat count: ".
    let mut h = ten_rows(&numbered_lines(20));
    h.keys("12");
    assert_eq!(h.message(), "Repeat count: 12");
    h.keys("mj");
    assert_eq!(h.message(), "");
    assert_eq!(h.rows()[7], "line 13");
}

#[test]
fn mode_line_with_wide_characters_in_the_name() {
    let mut h = Harness::empty(60, 10);
    h.files.insert(
        "t\u{eb}st-\u{6587}\u{5b57}-\u{1F642}.txt".into(),
        b"x\xe9\n".to_vec(),
    );
    h.open("t\u{eb}st-\u{6587}\u{5b57}-\u{1F642}.txt");
    let line = mode_line(&h);
    let line = without_buttons(&line);
    assert!(line.starts_with("<C> t\u{eb}st-\u{6587}\u{5b57}-\u{1F642}.txt"));
    assert!(line.ends_with("Windows-1252"), "{line:?}");
}
