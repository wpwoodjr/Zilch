//! Milestone M2 behaviour. Each test names the original routine it
//! reproduces (on `window-last`), or says what is new.

mod harness;
use harness::Harness;

/// 10 rows: 8 text rows, a mode line, and the message line, with keys for
/// the commands `default` leaves without one ([`OG`]).
fn ten_rows(text: &str) -> Harness {
    let mut h = Harness::new(40, 10, text);
    with(&mut h, "");
    h
}

/// Keys for the original's commands these tests are about, which `default`
/// leaves without one: a screen at a time, and indenting.
const OG: &str = r"
%mode control insert

| | |
|---|---|
| {{next_screen <S-F6>}} | |

%mode control

| | |
|---|---|
| {{get_current_indent <S-F8>}} | |
| {{indent_line <S-F9>}} | |
| {{exdent_line <S-F10>}} | |

%mode insert

| | |
|---|---|
| {{tab_to_indent <S-F8>}} | |
| {{in_increase_indent <S-F9>}} | |
| {{in_decrease_indent <S-F10>}} | |
| {{set_indent_at_current_column <S-F11>}} | |
";

/// The cursor's line, from 1.
fn line(h: &Harness) -> usize {
    let at = h.editor.cursor_position();
    h.text().chars().take(at).filter(|&c| c == '\n').count() + 1
}

/// The set with [`OG`] and `more`: buffers go back to control mode.
fn with(h: &mut Harness, more: &str) {
    h.bind_markdown(&format!("{OG}\n{more}"));
}

// ---- Marks and regions -----------------------------------------------------

/// The marks are set from the Buffer menu (`bk1`, `bk2`), and `bkm`
/// selects between them, for the everyday keys to act on.
#[test]
fn marks_can_be_set_in_either_order() {
    let mut h = ten_rows("hello world\n");
    h.keys("<C-Right>bk2<C-Home>bk1bkm^C");
    assert_eq!(h.editor.buffer_text("Save").as_deref(), Some("hello"));
}

#[test]
fn region_commands_need_both_marks() {
    let mut h = ten_rows("abc\n");
    h.keys("bk1bkm");
    assert_eq!(h.message(), "Both marks must be set!");
    assert_eq!(h.bells, 1);
}

#[test]
fn marks_move_with_edits() {
    let mut h = ten_rows("abc def\n");
    h.keys("<C-Right>bk1<C-Right>bk2<C-Home>`XY<Esc>bkm^C");
    assert_eq!(h.editor.buffer_text("Save").as_deref(), Some(" def"));
}

#[test]
fn saved_location() {
    // MARK.RAT save_location, goto_save_location,
    // exchange_dot_and_save_location.
    let text: String = (1..=40).map(|i| format!("line {i}\n")).collect();
    let mut h = ten_rows(&text);
    h.keys("xjxjxj<Right><Right><A-=>");
    assert_eq!(h.message(), "Current location saved.");
    h.keys("<S-F6><S-F6><S-F6><A-^>");
    assert_eq!(h.cursor(), (2, 3));
    assert_eq!(h.rows()[0], "line 1");
    h.keys("<S-F6><S-F6><A-*>");
    assert_eq!(h.cursor(), (2, 3));
    h.keys("<A-*>");
    assert_eq!(h.rows()[0], "line 11");
}

#[test]
fn case_commands() {
    // MARK.RAT case_change; BUFFER.RAT bu_switch_case.
    let mut h = ten_rows("Hello WORLD\n");
    h.keys(r"bk1<End>bk2bk\^");
    assert_eq!(h.text(), "hello world\n");
    h.keys(r"b\^");
    assert_eq!(h.message(), "Buffer is now in upper case mode.");
    h.keys(r"bk\^");
    assert_eq!(h.text(), "HELLO WORLD\n");
    // The marks still bound the region.
    h.keys("bkm^C");
    assert_eq!(h.editor.buffer_text("Save").as_deref(), Some("HELLO WORLD"));
    // Typing is upper case too.
    h.keys("<C-Home>`ab<Esc>");
    assert_eq!(h.text(), "ABHELLO WORLD\n");
    h.keys(r"b\^");
    assert_eq!(h.message(), "Buffer is now in lower/upper case mode.");
}

#[test]
fn control_p_writes_the_region_to_a_file() {
    // MARK.RAT write_text.
    let mut h = ten_rows("one two\n");
    h.keys("bk1<C-Right>bk2bkwout.txt^M");
    assert_eq!(h.files["out.txt"], b"one");
    assert_eq!(h.message(), "Wrote out.txt");
}

/// New: a prompt has the keys the text has for moving and deleting by
/// words, and Delete.
#[test]
fn prompts_move_and_delete_by_words() {
    let mut h = ten_rows("text\n");
    let mut answer = |keys: &str, shown: &str| {
        h.keys("^Gone two.txt three");
        h.keys(keys);
        // `|` is where the cursor is.
        h.keys("\\|");
        let row = h.rows().last().cloned().unwrap_or_default();
        assert!(row.ends_with(shown), "{keys}: {row}");
        h.keys("<Esc>");
    };
    answer("<C-Left>", "one two.txt |three");
    answer("<C-Left><C-Left>", "one two.|txt three");
    answer("<Home><C-Right>", "one| two.txt three");
    answer("<A-Backspace>", "one two.txt |");
    answer("<C-Backspace><C-Backspace>", "one two.|");
    answer("<Home><C-Delete>", "| two.txt three");
    answer("<Home><A-Delete>", "| two.txt three");
    answer("<Home><Delete><Delete>", "|e two.txt three");
    // At the ends there's nothing to delete.
    answer("<Delete><C-Delete><C-Right>", "one two.txt three|");
    answer("<Home><A-Backspace><C-Left>", "|one two.txt three");
}

/// New: deleting by words without function keys, in every editing mode.
#[test]
fn words_are_deleted_with_backspace_and_delete() {
    for before in ["", "`"] {
        let mut h = ten_rows("one two three\n");
        h.keys("<C-Right><C-Right>");
        h.keys(before);
        h.keys("<A-Backspace>");
        assert_eq!(h.text(), "one  three\n", "{before}");
        h.keys("<A-Delete>");
        assert_eq!(h.text(), "one \n", "{before}");
        h.keys("<C-Backspace>");
        assert_eq!(h.text(), "\n", "{before}");
    }
}

/// New: Shift+Return and Shift+Backspace are bound beside the plain keys
/// where those edit text, control mode's Return too, which starts a line
/// in `default`; elsewhere, and with Ctrl, they're keys of their own.
#[test]
fn shift_with_return_and_backspace_is_bound_where_they_edit() {
    let mut h = ten_rows("");
    h.keys("`ab<S-Backspace><S-Enter>c<S-Esc>");
    assert_eq!(h.message(), "Shift+Esc isn't bound to anything.");
    assert_eq!(h.text(), "a\nc");
    h.keys("<Esc><S-Enter>");
    assert_eq!(h.text(), "a\nc\n");
    h.keys("<Esc><C-Home>^G2<S-Enter>");
    assert_eq!(h.cursor(), (0, 1));
    h.keys("`<C-Enter>");
    assert_eq!(h.message(), "Ctrl+Enter isn't bound to anything.");
    h.keys("<C-;>");
    assert_eq!(h.text(), "a\nc\n");
}

// ---- Searching -------------------------------------------------------------

#[test]
fn f3_searches_again() {
    // WOOD/VT.BND PF1 and PF2 searched backward and forward again; `default`'s
    // F3 searches again the way the last search went, after the find box.
    let mut h = ten_rows("ab ab ab ab\n");
    h.keys("^Fab<Esc><F3>");
    assert_eq!(h.cursor(), (5, 0));
    // In insert mode too, which it stays in.
    h.keys("`<F3>");
    assert_eq!(h.cursor(), (8, 0));
    assert!(h.rows()[8].starts_with("<I> test.txt"), "{}", h.rows()[8]);
    h.keys("<Esc><Esc>^R^M<Esc><F3>");
    assert_eq!(h.cursor(), (2, 0));
    assert!(h.rows()[8].starts_with("<C> test.txt"));
}

/// A copied line goes without its line break into what to search for, as
/// at other questions, which leave them all out.
#[test]
fn a_copied_line_goes_in_without_its_break() {
    let bottom = |h: &Harness| h.rows().last().unwrap().clone();
    let mut h = ten_rows("one\ntwo\none\n");
    // In the find box, at the top of the window.
    let top = |h: &Harness| h.screen().lines().next().unwrap_or("").to_string();
    h.keys("^C^F^V");
    assert!(top(&h).starts_with(" one "), "{}", top(&h));
    // Esc leaves the match selected, so from the top.
    h.keys("<Esc><C-Home><S-Down><S-Right>^C^F<Backspace>^V");
    assert!(top(&h).contains("ine>t "), "{}", top(&h));
    h.keys("<Esc><C-A-b>m");
    h.paste("x\ny");
    assert!(bottom(&h).ends_with(" xy"), "{}", bottom(&h));
}

/// All the runs of a macro with a count are one undo step.
#[test]
fn a_macro_with_a_count_undoes_in_one_step() {
    let start = "a a\n".repeat(150);
    let mut h = ten_rows(&start);
    h.keys("x[`b<Esc>xjx]");
    h.keys("100<F4>");
    let changed = format!("{}{}", "ba a\n".repeat(101), "a a\n".repeat(49));
    assert_eq!(h.text(), changed);
    h.keys("^Z");
    assert_eq!(h.text(), format!("ba a\n{}", "a a\n".repeat(149)));
    h.keys("^Y");
    assert_eq!(h.text(), changed);
}

// ---- Indentation -----------------------------------------------------------

#[test]
fn control_b_and_control_v_indent_lines() {
    // INDENT.RAT do_indent: by 2 columns, tabs where they fit, then the next
    // line.
    let mut h = ten_rows("a\n  b\n\nc\n");
    h.keys("<S-F9><S-F9>");
    assert_eq!(h.text(), "  a\n    b\n\nc\n");
    assert_eq!(h.cursor(), (0, 2));
    h.keys("<C-Home>4<S-F9>");
    assert_eq!(h.text(), "    a\n      b\n\n  c\n");
    h.keys("<C-Home><S-F9><S-F9><S-F9>");
    assert_eq!(h.text(), "      a\n\tb\n\n  c\n");
    h.keys("<C-Home><S-F10>");
    assert_eq!(h.text(), "    a\n\tb\n\n  c\n");
}

#[test]
fn tab_in_control_mode_sets_the_indent_for_insert_mode_tab() {
    // KEY1.BND get_current_indent, tab_to_indent.
    let mut h = ten_rows("\t  x\ny\n");
    h.keys("<S-F8>xj`<S-F8>");
    assert_eq!(h.text(), "\t  x\n\t  y\n");
    // Past the indent, it's a tab.
    h.keys("<S-F8>");
    assert_eq!(h.text(), "\t  x\n\t  \ty\n");
}

#[test]
fn insert_mode_indent_keys() {
    // INSERT.RAT in_increase_indent, in_decrease_indent;
    // KEY1.BND set_indent_at_current_column.
    let mut h = ten_rows("x\n");
    h.keys("`<S-F9>");
    assert_eq!(h.text(), "  x\n");
    assert_eq!(h.cursor(), (3, 0));
    h.keys("<S-F9><S-F9><S-F9>");
    assert_eq!(h.text(), "\tx\n");
    h.keys("<S-F10>");
    assert_eq!(h.text(), "      x\n");
    h.keys("<Enter>");
    assert_eq!(h.text(), "      x\n      \n");
    h.keys("ab<S-F11><Enter><S-F8>c");
    assert_eq!(h.text(), "      x\n      ab\n      \tc\n");
}

// ---- Deleting words --------------------------------------------------------

#[test]
fn ctrl_delete_and_backspace_delete_words() {
    // WOOD/VT.BND PF3, PF4, which in control mode also entered insert mode;
    // `default`'s Ctrl+Delete and Ctrl+Backspace leave the mode as it is.
    let mut h = ten_rows("one two three\n");
    h.keys("<C-Right><C-Delete>");
    assert_eq!(h.text(), "one three\n");
    assert!(h.rows()[8].starts_with("<C> test.txt"), "{}", h.rows()[8]);
    h.keys("<C-Backspace>");
    assert_eq!(h.text(), " three\n");
}

// ---- Keyboard macros -------------------------------------------------------

#[test]
fn keyboard_macro_records_and_replays() {
    // MACRO.RAT ma_begin, ma_end, ma_invoke.
    let mut h = ten_rows("a\nb\nc\nd\n");
    h.keys("x[");
    assert_eq!(h.message(), "Remembering...");
    h.keys("`-<Esc>xjx]");
    assert_eq!(h.message(), "Keyboard macro defined.");
    h.keys("<F4>2<F4>");
    assert_eq!(h.text(), "-a\n-b\n-c\n-d\n");
}

#[test]
fn keyboard_macros_can_be_renamed() {
    let mut h = ten_rows("abcdef\n");
    h.keys("x[<Right>x]xr3x[<Right><Right>x]");
    h.keys("x3");
    assert_eq!(h.cursor(), (4, 0));
    h.keys("<F4>");
    assert_eq!(h.cursor(), (6, 0));
}

#[test]
fn control_bracket_ends_a_macro_in_insert_mode() {
    let mut h = ten_rows("\n");
    h.keys("x[`ab<C-A-x>]<Esc><F4>");
    assert_eq!(h.text(), "abab\n");
}

#[test]
fn calling_macro_0_while_defining_it() {
    let mut h = ten_rows("x\n");
    h.keys("x[<F4>");
    assert_eq!(
        h.message(),
        "You can't call a keyboard macro while defining it!"
    );
}

#[test]
fn control_at_lets_the_user_answer_a_prompt_in_a_macro() {
    // WOOD/NEW.DOC Feb 27, 1987: Return ends the user's part; the macro's
    // own Return ends the prompt. `default` has `\@` for the original's `^@`.
    // New: remembering it, the user types a sample, which the question goes
    // on with but the macro leaves out.
    let mut h = ten_rows(&harness::numbered_lines(20));
    h.keys(r"x[^G\\@3^M");
    assert_eq!(h.rows().last().unwrap(), "Line number? 3");
    h.keys("^M");
    assert_eq!(line(&h), 3);
    h.keys("x]");
    assert_eq!(h.message(), "Keyboard macro defined.");
    h.keys("<C-Home>");
    h.keys("<F4>5^M");
    assert_eq!(line(&h), 5);
    h.keys("<F4>12^M");
    assert_eq!(line(&h), 12);
}

#[test]
fn control_at_is_remembered_as_it_is_written() {
    let written = r"
%mode control

| | |
|---|---|
| {{macro <S-F12> = ^G1\\@0<Enter>}} | Go to a line. |
";
    for (remember, play) in [("", "<S-F12>"), (r"x[^G1\\@2^M0^Mx]", "<F4>")] {
        let mut h = ten_rows(&harness::numbered_lines(200));
        with(&mut h, written);
        if remember.is_empty() {
            h.keys(play);
        } else {
            // The sample, 2, is the question's as it's remembered: 120.
            h.keys(remember);
            assert_eq!(line(&h), 120, "{remember}");
            h.keys("<C-Home>");
            h.keys(play);
        }
        assert!(h.rows().last().is_some_and(|r| r.ends_with(" 1")), "{play}");
        h.keys("5^M");
        assert_eq!(line(&h), 150, "{remember}");
        assert!(!h.exited);
    }
}

#[test]
fn an_error_stops_a_macro() {
    let mut h = ten_rows("a x\nb\n");
    // Right ends the selected match, so "!" goes in after it.
    h.keys("^Fx<Esc><C-Home>x[<F3><Right>`!<Esc>x]<C-Home>99<F4>");
    // The first run adds a second "!"; the second can't find an "x" after
    // the cursor, which stops the other 97, and says so.
    assert_eq!(h.text(), "a x!!\nb\n");
    assert_eq!(h.message(), "The macro stopped: Can't find it!");
}

/// New: why it stopped, in a readonly file.
#[test]
fn a_macro_says_it_stopped() {
    let mut h = ten_rows("one\ntwo\nthree\n");
    h.keys("<Esc><C-A-x>[y<Down><C-A-x>]");
    assert_eq!(h.text(), "yone\ntwo\nthree\n");
    h.keys("<C-A-b>r<F4>");
    assert!(
        h.message().starts_with("The macro stopped: ") && h.message().contains("readonly"),
        "{}",
        h.message()
    );
    assert_eq!(h.cursor().1, 1, "the Down after it isn't run");
}

// ---- Long repeats and the interrupt key ------------------------------------

#[test]
fn long_repeats_run_in_slices_and_control_c_interrupts() {
    let text: String = (1..=10_000).map(|i| format!("line {i}\n")).collect();
    let mut h = ten_rows(&text);
    h.keys("5000xj");
    assert!(h.slices > 0);
    assert_eq!(h.editor.cursor_position(), text.find("line 5001").unwrap());
    h.keys("<C-Home>");
    h.key_now("9000xj");
    assert!(h.editor.is_busy());
    h.key_now("^C");
    assert!(!h.editor.is_busy());
    assert_eq!(h.message(), "Interrupted.");
    assert!(h.editor.cursor_position() < text.find("line 9001").unwrap());
}

/// New: the interrupt key is the file's, in `%mode running`, whose keys act
/// at once while something runs; other keys wait their turn.
#[test]
fn the_interrupt_key_is_bound_in_the_running_map() {
    let text: String = (1..=10_000).map(|i| format!("line {i}\n")).collect();
    let mut h = ten_rows(&text);
    let mine = harness::SET.replace("{{interrupt ^C}}", "{{interrupt ^G}}");
    h.editor.load_markdown_bindings("mine", &mine);
    assert!(h.editor.binding_warnings().is_empty());
    h.key_now("9000xj");
    h.key_now("^C");
    assert!(h.editor.is_busy(), "^C waits its turn");
    h.key_now("^G");
    assert!(!h.editor.is_busy());
    assert_eq!(h.message(), "Interrupted.");
    // Map 10, which `mode_10` can't switch to.
    let mine = mine.replace("{{redraw ^L}}", "{{redraw ^L}} {{mode_10 <F9>}}");
    h.editor.load_markdown_bindings("mine", &mine);
    assert!(h.editor.binding_warnings().is_empty());
    h.keys("<F9>");
    assert_eq!(h.message(), "Can't switch to mode 10.");
}

// ---- Checkpoints -----------------------------------------------------------

#[test]
fn checkpoint_after_the_interval_at_a_pause() {
    let mut h = ten_rows("abc\n");
    h.tick(1_000);
    h.keys("`x<Esc>");
    assert_eq!(h.editor.next_wakeup(), Some(31_000));
    h.tick(30_000);
    assert!(h.checkpoints.is_empty());
    // Typing just before it's due delays it until a pause.
    h.tick(30_900);
    h.keys("`y<Esc>");
    h.tick(31_000);
    assert!(h.checkpoints.is_empty());
    h.tick(31_900);
    assert_eq!(h.checkpoints["test.txt"], b"xyabc\n");
    assert_eq!(h.editor.next_wakeup(), None);
    // Saving deletes it.
    h.keys("^S");
    assert!(h.checkpoints.is_empty());
}

#[test]
fn checkpoint_now_and_interval() {
    // KEY1.BND checkpoint_modified_files: now, or with a count, sets the
    // interval.
    let mut h = ten_rows("abc\n");
    h.keys("`x<Esc><A-!>");
    assert_eq!(h.message(), "Checkpointed 1 file.");
    assert_eq!(h.checkpoints["test.txt"], b"xabc\n");
    h.keys("`z<Esc>1<A-!>");
    assert_eq!(h.message(), "Checkpointed 1 file.");
    assert_eq!(h.checkpoints["test.txt"], b"xzabc\n");
    h.keys("5<A-!>");
    assert_eq!(
        h.message(),
        "A checkpoint will be written 5 seconds after a change."
    );
    h.tick(100_000);
    h.keys("`y<Esc>");
    assert_eq!(h.editor.next_wakeup(), Some(105_000));
}

#[test]
fn undoing_to_the_saved_text_deletes_the_checkpoint() {
    let mut h = ten_rows("abc\n");
    h.keys("`x<Esc><A-!>^Z");
    assert!(h.checkpoints.is_empty());
}

#[test]
fn exiting_without_saving_deletes_the_checkpoint() {
    let mut h = ten_rows("abc\n");
    h.keys("`x<Esc><A-!>^Qn^M");
    assert!(h.exited);
    assert!(h.checkpoints.is_empty());
}

#[test]
fn recover_from_a_checkpoint() {
    let mut h = Harness::empty(40, 10);
    h.files.insert("f.txt".into(), b"old\n".to_vec());
    h.checkpoints.insert("f.txt".into(), b"newer\n".to_vec());
    h.editor.recover_files(&["f.txt".into()]);
    h.service();
    assert_eq!(h.text(), "newer\n");
    assert_eq!(h.message(), "Recovered f.txt from its checkpoint.");
    assert!(h.rows()[8].starts_with("<C> f.txt *"));
    h.keys("^S");
    assert_eq!(h.files["f.txt"], b"newer\n");
    assert!(h.checkpoints.is_empty());
}

#[test]
fn recover_without_a_checkpoint_reads_the_file() {
    let mut h = Harness::empty(40, 10);
    h.files.insert("f.txt".into(), b"old\n".to_vec());
    h.editor.recover_files(&["f.txt".into()]);
    h.service();
    assert_eq!(h.text(), "old\n");
}

/// Windows scroll to their cursors when a macro ends or waits for the user,
/// not wherever it pauses (after a slice, or for a file). As the original,
/// which didn't update the screen while input waited (`UPDATE.RAT:120`).
#[test]
fn windows_stay_put_until_a_macro_ends() {
    let text: String = (1..=10_000).map(|i| format!("line {i}\n")).collect();
    let with_macro = |keys: &str| {
        let mut h = ten_rows(&text);
        let row = format!("| {{{{macro <S-F12> = {keys}}}}} | Test. |");
        with(
            &mut h,
            &format!("%mode control\n\n| | |\n|---|---|\n{row}\n"),
        );
        // The window's bottom row, some way down the file, is marked.
        h.keys("20xj`x<Esc>");
        assert!(h.rows()[7].contains("xline 21"), "{}", h.screen());
        h
    };
    let shows = |h: &Harness, line: &str| h.rows().iter().any(|r| r == line);
    // Going to a line, which leaves scrolling to the end of the event: far
    // down the file, a pause there, and back.
    for pause in ["", "2500<Left>2500<Right>", "^S"] {
        let mut h = with_macro(&format!("^G9999^M{pause}^G21^M"));
        let before = h.rows()[..8].to_vec();
        h.keys("<S-F12>");
        assert_eq!(h.message(), "", "both went to their line");
        let written = h.files["test.txt"].windows(5).any(|w| w == b"xline");
        assert_eq!(written, pause == "^S");
        let after = h.rows()[..8].to_vec();
        assert_eq!(after, before, "{pause}");
        assert_eq!(h.slices > 0, pause.starts_with('2'));
    }
    // Waiting for an answer, it shows where the cursor is.
    let mut h = with_macro(r"<C-End>^G\\@");
    h.keys("<S-F12>");
    assert!(shows(&h, "line 10000"), "{}", h.screen());
    // And when it's stopped.
    let mut h = with_macro("<C-End>9000<Left>");
    h.key_now("<S-F12>");
    assert!(h.editor.is_busy());
    h.key_now("^C");
    assert_eq!(h.message(), "Interrupted.");
    assert!(!shows(&h, "xline 21"), "{}", h.screen());
    assert!(h.cursor().1 > 0);
}

/// Nor between keys typed ahead: typed before the screen is drawn, they
/// leave the window where it was, if its cursor ends up in view there. A
/// file opened on the way is still read before the next key.
#[test]
fn windows_stay_put_between_keys_typed_ahead() {
    let text: String = (1..=200).map(|i| format!("line {i}\n")).collect();
    let start = || {
        let mut h = ten_rows(&text);
        h.keys("20xj`x<Esc>");
        assert!(h.rows()[7].contains("xline 21"), "{}", h.screen());
        h
    };
    let keys = "^G150^M^G21^M";
    let mut h = start();
    let before = h.rows()[..8].to_vec();
    h.keys_ahead(keys);
    assert_eq!(h.rows()[..8], before);
    // Typed slowly, the window went to line 150 and came back.
    let mut slow = start();
    slow.keys(keys);
    assert_ne!(slow.rows()[..8], before);
    assert_eq!(slow.editor.cursor_position(), h.editor.cursor_position());
    // It does scroll once the keys stop, if it must.
    h.keys_ahead("^G150^M");
    assert!(h.rows().iter().any(|r| r == "line 150"), "{}", h.screen());

    h.files.insert("b.txt".into(), b"one\ntwo\n".to_vec());
    h.keys_ahead("^Ob.txt^Mxj`x<Esc>");
    assert_eq!(h.text(), "one\nxtwo\n");
}

/// Commands that make undo steps of their own, as moving a line or pasting
/// does, are in a macro's step too, with a count as well.
#[test]
fn a_macro_that_moves_lines_undoes_in_one_step() {
    let mut h = ten_rows("a\nb\nc\nd\n");
    h.keys("xjxjx[`X<Esc><A-Up>x]");
    assert_eq!(h.text(), "a\nXc\nb\nd\n");
    h.keys("xjxj<F4>");
    assert_eq!(h.text(), "a\nXc\nXd\nb\n");
    h.keys("^Z");
    assert_eq!(h.text(), "a\nXc\nb\nd\n");
    h.keys("^Y");
    assert_eq!(h.text(), "a\nXc\nXd\nb\n");
    // A count, typed or in the macro: the line goes up twice.
    let mut h = ten_rows("a\nb\nc\nd\n");
    h.keys("xjxjxj2<A-Up>");
    assert_eq!(h.text(), "a\nd\nb\nc\n");
    h.keys("^Z");
    assert_eq!(h.text(), "a\nb\nc\nd\n");
    let mut h = ten_rows("a\nb\nc\nd\n");
    h.keys("xjxjxjx[`Y<Esc>2<A-Up>x]");
    assert_eq!(h.text(), "a\nYd\nb\nc\n");
    h.keys("xjxj<F4>");
    assert_eq!(h.text(), "a\nYc\nYd\nb\n");
    h.keys("^Z");
    assert_eq!(h.text(), "a\nYd\nb\nc\n");
}
