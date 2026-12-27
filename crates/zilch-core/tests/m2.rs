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
/// leaves without one: the marks' Save, cutting and putting back, the kill
/// buffer, search and query replace (with the original's keys while it
/// asks), and indenting.
const OG: &str = r"
%mode control insert

| | |
|---|---|
| {{search_forward <F5>}} | |
| {{search_reverse <S-F5>}} | |
| {{query_replace_string <F6>}} | |
| {{next_screen <S-F6>}} | |
| {{save_text <F7>}} | |
| {{extract_text <F8>}} | |
| {{delete_text <F9>}} | |

%mode control

| | |
|---|---|
| {{add_text_after_cursor <F10>}} | |
| {{kill_through_end_of_line <F11>}} | |
| {{add_kill_after_cursor <F12>}} | |
| {{get_current_indent <S-F8>}} | |
| {{indent_line <S-F9>}} | |
| {{exdent_line <S-F10>}} | |

%mode insert

| | |
|---|---|
| {{newline <S-F7>}} | |
| {{add_text_before_cursor <F10>}} | |
| {{add_kill_before_cursor <F12>}} | |
| {{tab_to_indent <S-F8>}} | |
| {{in_increase_indent <S-F9>}} | |
| {{in_decrease_indent <S-F10>}} | |
| {{set_indent_at_current_column <S-F11>}} | |

%mode prompt

| | |
|---|---|
| {{pr_add_text_before_cursor <F10>}} | |

%mode change

| | |
|---|---|
| {{sr_replace <Space> <S-Space> y}} | |
| {{sr_no_replace n}} | |
| {{sr_replace_all !}} | |
| {{sr_replace_and_stop .}} | |
| {{sr_return_here =}} | |
| {{sr_undo ^Z}} | |
| {{sr_redo ^Y <C-S-z>}} | |
| {{sr_scroll_one_line_down ^K <C-Up>}} | |
| {{sr_scroll_one_line_up ^J <C-Down>}} | |
";

/// The set with [`OG`] and `more`: buffers go back to control mode.
fn with(h: &mut Harness, more: &str) {
    h.bind_markdown(&format!("{OG}\n{more}"));
}

// ---- Marks, regions, kill and Save -----------------------------------------

#[test]
fn s_copies_the_region_to_save_and_the_clipboard() {
    // MARK.RAT save_text; the clipboard is new.
    let mut h = ten_rows("hello world\n");
    h.keys("bm1<C-Right>bm2<F7>");
    assert_eq!(h.message(), "Saved 5 characters.");
    assert_eq!(h.editor.buffer_text("Save").as_deref(), Some("hello"));
    assert_eq!(h.clipboard.as_deref(), Some("hello"));
    assert_eq!(h.text(), "hello world\n");
}

#[test]
fn marks_can_be_set_in_either_order() {
    let mut h = ten_rows("hello world\n");
    h.keys("<C-Right>bm2<C-Home>bm1<F7>");
    assert_eq!(h.message(), "Saved 5 characters.");
    assert_eq!(h.editor.buffer_text("Save").as_deref(), Some("hello"));
}

#[test]
fn region_commands_need_both_marks() {
    let mut h = ten_rows("abc\n");
    h.keys("bm1<F7>");
    assert_eq!(h.message(), "Both marks must be set!");
    assert_eq!(h.bells, 1);
}

#[test]
fn extracting_cuts_and_adding_puts_it_back() {
    // MARK.RAT extract_text, add_text_after_cursor.
    let mut h = ten_rows("one two three\n");
    h.keys("<C-Right>bm1<C-Right>bm2<F8>");
    assert_eq!(h.text(), "one three\n");
    assert_eq!(h.message(), "Extracted 4 characters.");
    assert_eq!(h.clipboard.as_deref(), Some(" two"));
    // The marks are cleared.
    h.keys("<F7>");
    assert_eq!(h.message(), "Both marks must be set!");
    // add_text_after_cursor puts it after the cursor, with the marks
    // around it.
    h.keys("<End><F10>");
    assert_eq!(h.text(), "one three two\n");
    assert_eq!(h.cursor(), (9, 0));
    h.keys("<F9>");
    assert_eq!(h.text(), "one three\n");
    assert_eq!(h.message(), "Deleted 4 characters.");
}

#[test]
fn insert_mode_control_a_inserts_before_the_cursor() {
    let mut h = ten_rows("ab\n");
    h.keys("bm1<Right>bm2<F7>`<F10><F10><Esc>");
    assert_eq!(h.text(), "aaab\n");
    assert_eq!(h.cursor(), (3, 0));
}

#[test]
fn control_u_kills_through_the_end_of_the_line() {
    // EDFUNC.RAT kill_through_end_of_line, yank_kill.
    let mut h = ten_rows("one\ntwo\nthree\n");
    h.keys("<F11>");
    assert_eq!(h.text(), "two\nthree\n");
    assert_eq!(h.editor.buffer_text("kill").as_deref(), Some("one\n"));
    // Each kill replaces kill.
    h.keys("2<F11>");
    assert_eq!(h.text(), "");
    assert_eq!(h.editor.buffer_text("kill").as_deref(), Some("three\n"));
    h.keys("<F11>");
    assert_eq!(h.message(), "You're at the end of the buffer.");
    // It's put back after the cursor in control mode...
    h.keys("<F12>");
    assert_eq!(h.text(), "three\n");
    assert_eq!(h.cursor(), (0, 0));
    // ...and before it in insert mode.
    h.keys("`<F12><Esc>");
    assert_eq!(h.text(), "three\nthree\n");
    assert_eq!(h.cursor(), (0, 1));
}

#[test]
fn control_r_with_nothing_killed() {
    let mut h = ten_rows("x\n");
    h.keys("<F12>");
    assert_eq!(h.message(), "Non-existent buffer: \"kill\"");
}

#[test]
fn marks_move_with_edits() {
    let mut h = ten_rows("abc def\n");
    h.keys("<C-Right>bm1<C-Right>bm2<C-Home>`XY<Esc><F7>");
    assert_eq!(h.editor.buffer_text("Save").as_deref(), Some(" def"));
}

#[test]
fn saved_location() {
    // MARK.RAT save_location, goto_save_location,
    // exchange_dot_and_save_location.
    let text: String = (1..=40).map(|i| format!("line {i}\n")).collect();
    let mut h = ten_rows(&text);
    h.keys("mjmjmj<Right><Right><A-=>");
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
    // The original's overstrike mode, which `default` hasn't.
    with(
        &mut h,
        r"
%define 2 overstrike write indicator=O insert=nosplit exit=control cursor=default
%mode control

| | |
|---|---|
| {{enter_overstrike_mode <S-F12>}} | |

%mode overstrike

| | |
|---|---|
| {{overstrike \40-~}} | |
| {{exit_overstrike_mode <Esc>}} | |
",
    );
    h.keys(r"bm1<End>bm2bm\^");
    assert_eq!(h.text(), "hello world\n");
    h.keys(r"b\^");
    assert_eq!(h.message(), "Buffer is now in upper case mode.");
    h.keys(r"bm\^");
    assert_eq!(h.text(), "HELLO WORLD\n");
    // The marks still bound the region.
    h.keys("<F7>");
    assert_eq!(h.message(), "Saved 11 characters.");
    // Typing is upper case too.
    h.keys("<C-Home>`ab<Esc><S-F12>cd");
    assert_eq!(h.text(), "ABCDLLO WORLD\n");
    h.keys(r"<Esc>b\^");
    assert_eq!(h.message(), "Buffer is now in lower/upper case mode.");
}

#[test]
fn control_p_writes_the_region_to_a_file() {
    // MARK.RAT write_text.
    let mut h = ten_rows("one two\n");
    h.keys("bm1<C-Right>bm2bmwout.txt^M");
    assert_eq!(h.files["out.txt"], b"one");
    assert_eq!(h.message(), "Wrote out.txt");
}

#[test]
fn prompt_control_a_inserts_save() {
    // PROMPT.BND pr_add_text_before_cursor.
    let mut h = ten_rows("out.txt\n");
    h.keys("bm1<End>bm2<F7>bmw<F10>^M");
    assert_eq!(h.files["out.txt"], b"out.txt");
}

/// New: a prompt has the keys the text has for moving and deleting by
/// words, and Delete.
#[test]
fn prompts_move_and_delete_by_words() {
    let mut h = ten_rows("text\n");
    let mut answer = |keys: &str, shown: &str| {
        h.keys("<F5>one two.txt three");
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
    h.keys("<Esc><C-Home><F5>A<S-Enter>");
    assert_eq!(h.cursor(), (1, 0));
    h.keys("`<C-Enter>");
    assert_eq!(h.message(), "Ctrl+Enter isn't bound to anything.");
    h.keys("<C-;>");
    assert_eq!(h.text(), "a\nc\n");
}

#[test]
fn undo_restores_a_cut() {
    let mut h = ten_rows("one two\n");
    h.keys("fm1<C-Right>fm2<F8>^Z");
    assert_eq!(h.text(), "one two\n");
}

// ---- Search and query replace ----------------------------------------------

#[test]
fn search_forward_and_back() {
    // SEARCH.RAT: case-insensitive; the cursor ends after the match.
    let mut h = ten_rows("one Two two\nthree TWO\n");
    h.keys("<F5>two^M");
    assert_eq!(h.cursor(), (7, 0));
    h.keys("<F5>^M");
    assert_eq!(h.cursor(), (11, 0));
    h.keys("<F5>^M");
    assert_eq!(h.cursor(), (9, 1));
    h.keys("<F5>^M");
    assert_eq!(h.message(), "Can't find it!");
    assert_eq!(h.bells, 1);
    // Back: each search finds the one before.
    h.keys("<S-F5>^M");
    assert_eq!(h.cursor(), (11, 0));
    h.keys("<S-F5>^M<S-F5>^M");
    assert_eq!(h.cursor(), (7, 0));
    h.keys("<S-F5>^M");
    assert_eq!(h.message(), "Can't find it!");
}

#[test]
fn search_with_a_count_and_no_previous_string() {
    let mut h = ten_rows("a x a x a x\n");
    h.keys("<F5>^M");
    assert_eq!(h.message(), "No previous search string!");
    h.keys("3<F5>x^M");
    assert_eq!(h.cursor(), (11, 0));
}

#[test]
fn search_is_case_insensitive_for_unicode() {
    let mut h = ten_rows("x \u{c9}T\u{c9}\n");
    h.keys("<F5>\u{e9}t\u{e9}^M");
    assert_eq!(h.cursor(), (5, 0));
}

#[test]
fn f3_searches_again() {
    // WOOD/VT.BND PF1 and PF2 searched backward and forward again; `default`'s
    // F3 searches again the way the last search went.
    let mut h = ten_rows("ab ab ab ab\n");
    h.keys("<F5>ab^M<F3>");
    assert_eq!(h.cursor(), (5, 0));
    // In insert mode too, which it stays in.
    h.keys("`<F3>");
    assert_eq!(h.cursor(), (8, 0));
    assert!(h.rows()[8].starts_with("<I> test.txt"), "{}", h.rows()[8]);
    h.keys("<Esc><Esc><S-F5>^M<F3>");
    assert_eq!(h.cursor(), (2, 0));
    assert!(h.rows()[8].starts_with("<C> test.txt"));
}

/// New: a search or query replace starts with the text selected, itself
/// selected: typing replaces it, deleting deletes it, and any other key
/// leaves it to be edited.
#[test]
fn searches_start_with_the_text_selected() {
    let selected = |h: &Harness| -> String {
        let frame = h.editor.render();
        let row = frame.rows.last().unwrap();
        let spans = row.spans.iter();
        let on = spans.filter(|s| s.style == zilch_core::Style::Selected);
        on.map(|s| &*s.text).collect()
    };
    let bottom = |h: &Harness| h.rows().last().unwrap().clone();
    // `default`'s own is the find box (find.rs).
    {
        let (find, back, replace) = ("<F5>", "<S-F5>", "<F6>");
        let mut h = ten_rows("cat dog cat Cat ox\ncat\n");
        let word = "<S-Right><S-Right><S-Right>";
        h.keys(&format!("{word}{find}"));
        assert_eq!(bottom(&h), "Search for: cat");
        assert_eq!(selected(&h), "cat");
        h.keys("^M");
        assert_eq!(h.cursor(), (11, 0));
        // The match is selected, so Return finds the next.
        h.keys(&format!("{find}^M"));
        assert_eq!(h.cursor(), (15, 0));
        // That isn't another answer to recall.
        h.keys(&format!("{find}<Up>"));
        assert_eq!(bottom(&h), "Search for: cat");
        // Nor are other questions' answers in the list, such as the file.
        h.keys("<Up>");
        assert_eq!(bottom(&h), "Search for:");
        h.keys("<Esc>");
        h.keys(back);
        assert_eq!(bottom(&h), "Reverse search for: Cat");
        h.keys("^M");
        assert_eq!(h.cursor(), (11, 0));
        // Typing replaces it, in one step, and only once.
        h.keys(&format!("{find}ox"));
        assert_eq!(bottom(&h), "Search for: ox");
        assert_eq!(selected(&h), "");
        h.keys("^Z");
        assert_eq!(bottom(&h), "Search for: cat");
        h.keys("<Backspace>");
        assert_eq!(bottom(&h), "Search for: ca");
        // Aborting leaves the text's selection.
        h.keys(&format!("<Esc>{find}<Backspace>"));
        assert_eq!(bottom(&h), "Search for:");
        // Left goes to the start of what's selected, as in the text.
        h.keys(&format!("<Esc>{find}<Left>r<End>s"));
        assert_eq!(bottom(&h), "Search for: rcats");
        h.keys(&format!("<Esc>{find}"));
        h.paste("dog");
        assert_eq!(bottom(&h), "Search for: dog");
        h.keys("<Esc>");
        // Selected backwards, it's the next that's found, not itself.
        h.keys(&format!("<Left><S-Left><S-Right>{find}ox^M"));
        assert_eq!(h.cursor(), (18, 0));
        h.keys(&format!(
            "<C-Home><Right><Right><Right><S-Left><S-Left>{find}^M"
        ));
        assert_eq!(h.cursor(), (11, 0));
        // Query replace begins with the one selected.
        h.keys(&format!("<C-Home>{word}{replace}"));
        assert_eq!(bottom(&h), "Old string? cat");
        h.keys("^Memu^M");
        assert_eq!(h.cursor(), (3, 0));
        h.keys("y!");
        assert_eq!(h.text(), "emu dog emu Emu ox\nemu\n");
        assert_eq!(h.cursor(), (3, 0));
        // Esc stops it.
        h.keys(&format!("<C-Home>{replace}emu^Mcat^My<Esc>"));
        assert_eq!(h.message(), "Replaced 1 occurrence.");
        assert_eq!(h.text(), "cat dog emu Emu ox\nemu\n");
    }
}

/// New: what to search for, and replace it with, can be of several lines:
/// pasted, or with `\n`; each break shows as `<newline>`. (A selection of
/// several lines is where to look instead, edit.rs.)
#[test]
fn searches_of_several_lines() {
    let bottom = |h: &Harness| h.rows().last().unwrap().clone();
    let mut h = ten_rows("one\ntwo\none\ntwo\none\n");
    h.keys(r"<F5>one\\ntwo<Left><Left><Left>");
    assert_eq!(bottom(&h), "Search for: one<newline>two");
    assert_eq!(h.cursor(), (24, 9));
    h.keys("<Left>");
    assert_eq!(h.cursor(), (15, 9));
    h.keys("^M");
    assert_eq!(h.cursor(), (3, 1));
    h.keys("<C-Home><F6>");
    h.paste("e\ntwo\n");
    assert_eq!(bottom(&h), "Old string? e<newline>two<newline>");
    h.keys(r"^M-\\n^M!");
    assert_eq!(h.text(), "on-\non-\none\n");
    // One selected in a macro being made.
    let mut h = ten_rows("a\nb\na\nb\na\nb\n");
    h.keys("<S-Right>m[<F5>^Mm]");
    assert_eq!(h.cursor(), (1, 2));
    h.keys("<F4>");
    assert_eq!(h.cursor(), (1, 4));
    // A copied line goes without its line break, as at other questions,
    // which leave them all out.
    let mut h = ten_rows("one\ntwo\none\n");
    // In the find box, at the top of the window.
    let top = |h: &Harness| h.screen().lines().next().unwrap_or("").to_string();
    h.keys("^C^F^V");
    assert!(top(&h).starts_with(" one "), "{}", top(&h));
    // Esc leaves the match selected, so from the top.
    h.keys("<Esc><C-Home><S-Down><S-Right>^C^F<Backspace>^V");
    assert!(top(&h).contains("ine>t "), "{}", top(&h));
    h.keys("<Esc><C-A-b>l");
    h.paste("x\ny");
    assert!(bottom(&h).ends_with(" xy"), "{}", bottom(&h));
}

/// A macro gives its own answer, whatever's selected when it runs; one made
/// with the text selected has that.
#[test]
fn macros_keep_the_text_selected() {
    let mut h = ten_rows("cat dog cat dog cat\n");
    h.keys("<S-Right><S-Right><S-Right>m[<F6>emu^Mox^M!m]");
    assert_eq!(h.text(), "cat dog cat dog cat\n");
    let mut h = ten_rows("cat dog cat dog cat\n");
    h.keys("<S-Right><S-Right><S-Right>m[<F5>^Mm]");
    assert_eq!(h.cursor(), (11, 0));
    // `dog` is selected now.
    h.keys("<Right><S-Right><S-Right><S-Right><F4>");
    assert_eq!(h.cursor(), (19, 0));
    // Replaced by what's typed, it's not in the macro.
    h.keys("<Home>m[<F5>dog^Mm]<Home><S-Right><F4>");
    assert_eq!(h.cursor(), (7, 0));
    // Searching again searches for the same thing.
    h.keys("<S-Right><F3>");
    assert_eq!(h.cursor(), (15, 0));
}

#[test]
fn query_replace() {
    // CHANGE.BND query_replace_string: space or y replaces, n skips, keeping
    // the case of the first letters; the cursor returns to where it began.
    let mut h = ten_rows("cat Cat CAT cat cat\n");
    h.keys("<F6>cat^Mdog^M");
    assert!(h.message().starts_with("' 'change"));
    assert_eq!(h.cursor(), (3, 0));
    h.keys(" yn.");
    assert_eq!(h.text(), "dog Dog CAT dog cat\n");
    assert_eq!(h.message(), "Replaced 3 occurrences.");
    assert_eq!(h.cursor(), (0, 0));
    assert!(h.rows()[8].starts_with("<C> test.txt"));
}

/// New: the match it's asking about is selected, as a search's is, without
/// moving the marks; nothing is at the end.
#[test]
fn query_replace_selects_each_match() {
    let selected = |h: &Harness| -> Vec<(usize, String)> {
        let frame = h.editor.render();
        let rows = frame.rows.iter().enumerate();
        let on = |(i, row): (usize, &zilch_core::Row)| {
            let spans = row.spans.iter();
            let on = spans.filter(|s| s.style == zilch_core::Style::Selected);
            let text: String = on.map(|s| &*s.text).collect();
            (!text.is_empty()).then_some((i, text))
        };
        rows.filter_map(on).collect()
    };
    // New's find box: tests/find.rs.
    {
        let mut h = ten_rows("a cat\nCat\nno cat\n");
        let keys = "<F6>";
        h.keys(&format!("{keys}cat^Mdogs^M"));
        assert_eq!(selected(&h), [(0, "cat".to_string())]);
        h.keys("y");
        assert_eq!(selected(&h), [(1, "Cat".to_string())]);
        h.keys("=n");
        assert_eq!(selected(&h), [(2, "cat".to_string())]);
        // Undone, it's the one asked about again.
        h.keys("^Z");
        assert_eq!(selected(&h), [(0, "cat".to_string())]);
        h.keys("^Y");
        assert_eq!(selected(&h), [(1, "Cat".to_string())]);
        h.keys("<Esc>");
        assert_eq!(selected(&h), []);
        assert_eq!(h.text(), "a dogs\nCat\nno cat\n");
        h.keys(&format!("{keys}cat^Mox^M!"));
        assert_eq!(selected(&h), []);
    }
}

/// New: undoing a replacement after the query replace selects what came
/// back, and redoing it what replaced that, the marks staying.
#[test]
fn undoing_a_replacement_selects_it() {
    let selected = |h: &Harness| -> String {
        let frame = h.editor.render();
        let spans = frame.rows.iter().flat_map(|r| &r.spans);
        let on = spans.filter(|s| s.style == zilch_core::Style::Selected);
        on.map(|s| &*s.text).collect()
    };
    let mut h = ten_rows("a cat\nb Cat\nc cat\nd cat\n");
    h.keys("bm1<F6>cat^Mox^Mynyq");
    assert_eq!(h.text(), "a ox\nb Cat\nc ox\nd cat\n");
    assert_eq!(h.cursor(), (0, 0));
    h.keys("^Z");
    assert_eq!((selected(&h).as_str(), h.cursor()), ("cat", (5, 2)));
    h.keys("^Z");
    assert_eq!((selected(&h).as_str(), h.cursor()), ("cat", (5, 0)));
    assert_eq!(h.message(), "");
    h.keys("^Y^Y");
    assert_eq!((selected(&h).as_str(), h.cursor()), ("ox", (4, 2)));
    // Mark 1 is still at the start, so the region is from there.
    h.keys("<Right>bm2<F7><F5><F10>");
    assert!(
        h.rows()
            .last()
            .unwrap()
            .ends_with(": a ox<newline>b Cat<newline>c ox"),
        "{}",
        h.screen()
    );
    h.keys("<Esc>^Z^Z");
    // All of them: the first, and how many.
    h.keys("<C-Home><F6>cat^Mox^M!");
    assert_eq!(h.text(), "a ox\nb Ox\nc ox\nd ox\n");
    h.keys("^Z");
    assert_eq!((selected(&h).as_str(), h.cursor()), ("cat", (5, 0)));
    assert_eq!(h.message(), "4 replacements undone; this is the first.");
    h.keys("^Y");
    assert_eq!((selected(&h).as_str(), h.cursor()), ("ox", (4, 0)));
    assert_eq!(h.message(), "4 replacements redone; this is the first.");
    // With a count, and with nothing in its place.
    h.keys("^Z<C-Home>3<F6>cat^M^M");
    assert_eq!(h.text(), "a \nb \nc \nd cat\n");
    h.keys("^Z");
    assert_eq!((selected(&h).as_str(), h.cursor()), ("cat", (5, 0)));
    h.keys("^Y");
    assert_eq!((selected(&h).as_str(), h.cursor()), ("", (2, 0)));
    // In a macro, the step is the macro's.
    let mut h = ten_rows("a cat\nb cat\n");
    h.keys("m[`x<Esc><F6>cat^Mox^M.m]^Z");
    assert_eq!(h.text(), "xa cat\nb cat\n");
    let mut h = ten_rows("a cat\nb cat\nc cat\n");
    h.keys("m[`x<Esc><F6>cat^Mox^M.mjm]^Z^Z");
    h.keys("<F4>");
    assert_eq!(h.text().matches("ox").count(), 1);
    h.keys("^Z");
    assert_eq!(
        (h.text().matches("ox").count(), selected(&h).as_str()),
        (0, "")
    );
}

#[test]
fn query_replace_all_and_case() {
    let mut h = ten_rows("cat Cat CAT\n");
    h.keys("<F6>cat^Mdog^M!");
    assert_eq!(h.text(), "dog Dog DOG\n");
    assert_eq!(h.message(), "Replaced 3 occurrences.");
}

#[test]
fn query_replace_with_a_count_asks_nothing() {
    let mut h = ten_rows("a a a a\n");
    h.keys("2<F6>a^Mb^M");
    assert_eq!(h.text(), "b b a a\n");
    assert_eq!(h.message(), "Replaced 2 occurrences.");
}

#[test]
fn query_replace_other_keys_stop_and_equals_returns_here() {
    let mut h = ten_rows("x a\ny a\nz a\n");
    h.keys("<F6>a^Mb^Mn=q");
    assert_eq!(h.message(), "No replacements done.");
    assert_eq!(h.cursor(), (3, 1));
    assert_eq!(h.bells, 0);
}

#[test]
fn query_replace_is_one_undo_step() {
    let mut h = ten_rows("a a a\n");
    h.keys("<F6>a^Mbb^M!^Z");
    assert_eq!(h.text(), "a a a\n");
}

/// `=` comes back to after the match, though it's replaced then, by one at a
/// time or by all; the original kept the character's number, which is the
/// same place when the texts are as long as each other.
#[test]
fn query_replace_returns_to_after_the_new_text() {
    for (new, rest, text, column) in [
        ("_", "y", "x_y_z w\n", 4),
        ("_", "!", "x_y_z_w\n", 4),
        ("--", "!", "x--y--z--w\n", 6),
        ("", ".", "xyz w\n", 2),
        ("_", "q", "x_y z w\n", 4),
    ] {
        let mut h = ten_rows("x y z w\n");
        let more = if rest == "y" { "q" } else { "" };
        h.keys(&format!("<F6><Space>^M{new}^My={rest}{more}"));
        assert_eq!(h.text(), text);
        assert_eq!(h.cursor(), (column, 0), "{new:?} {rest}");
    }
}

/// New: each replacement the user agrees to is an undo step, so a mistake can
/// be undone alone; undoing goes to it.
#[test]
fn query_replace_one_at_a_time_undoes_one_at_a_time() {
    let mut h = ten_rows("a b a b\na\n");
    h.keys("<Right><F6>a^Mxx^M y.");
    assert_eq!(h.text(), "a b xx b\nxx\n");
    h.keys("^Z");
    assert_eq!(h.text(), "a b xx b\na\n");
    assert_eq!(h.cursor(), (1, 1));
    h.keys("^Z");
    assert_eq!(h.text(), "a b a b\na\n");
    assert_eq!(h.cursor(), (5, 0));
    h.keys("^Y^Y");
    assert_eq!(h.text(), "a b xx b\nxx\n");
}

/// New: `^Z` undoes the last one without leaving the replace, and asks about
/// it again; `^Y` replaces it again.
#[test]
fn query_replace_undoes_and_goes_on() {
    // New's find box has no y/n: tests/find.rs.
    {
        let mut h = ten_rows("a b a b a b a\n");
        h.keys("<F6>a^Mxyz^M^Z");
        assert!(h.message().starts_with("Nothing to undo. ' 'change"));
        assert!(h.message().len() < 80);
        // The message says when there's something to undo or redo.
        assert!(!h.message().contains("undo "), "{}", h.message());
        h.keys("yny");
        assert!(h.message().ends_with(" '^Z'undo 'Esc'stop"));
        h.keys("^Z");
        assert!(h.message().ends_with(" '^Z'undo '^Y'redo 'Esc'stop"));
        assert!(h.message().len() <= 80);
        assert_eq!(h.text(), "xyz b a b a b a\n");
        assert_eq!(h.cursor(), (11, 0));
        assert!(h.message().starts_with("' 'change"), "{}", h.message());
        h.keys("^Z");
        assert_eq!(h.text(), "a b a b a b a\n");
        assert_eq!(h.cursor(), (1, 0));
        // Both again, the cursor on the next; nothing more to do again.
        h.keys("^Y<C-S-z>^Y");
        assert_eq!(h.text(), "xyz b a b xyz b a\n");
        assert!(h.message().starts_with("Nothing to redo. ' 'change"));
        assert_eq!(h.cursor(), (17, 0));
        // Undone and left; what's undone isn't counted.
        h.keys("^Zny");
        assert_eq!(h.text(), "xyz b a b a b xyz\n");
        assert_eq!(h.message(), "Replaced 2 occurrences.");
        // Over now: the same key undoes as always.
        h.keys("^Z^Z");
        assert_eq!(h.text(), "a b a b a b a\n");
    }
}

/// `=` keeps its place when the match it was typed at is replaced, undone
/// and replaced again, or when those before it are undone.
#[test]
fn query_replace_undo_keeps_where_to_return() {
    for (keys, text, column) in [
        ("y=y^Znq", "x--y z w\n", 5),
        ("y=y^Zyq", "x--y--z w\n", 6),
        ("y=y^Z^Yq", "x--y--z w\n", 6),
        ("=y^Znq", "x y z w\n", 2),
        ("yy=^Z^Zq", "x y z w\n", 6),
    ] {
        let mut h = ten_rows("x y z w\n");
        h.keys(&format!("<F6><Space>^M--^M{keys}"));
        assert_eq!(h.text(), text, "{keys}");
        assert_eq!(h.cursor(), (column, 0), "{keys}");
    }
}

/// A macro's replacements are one undo step, so there's no undoing only the
/// last of them.
#[test]
fn query_replace_does_not_undo_a_whole_macro() {
    let mut h = ten_rows("a a a a\na a a a\n");
    h.keys("m[<F6>a^Mb^Myy^Zqmjm]");
    assert_eq!(h.text(), "b a a a\na a a a\n");
    h.keys("<F4>");
    assert_eq!(h.text(), "b a a a\nb b a a\n");
    // Like any error it stopped the macro, so the replace is still going.
    assert!(
        h.message()
            .starts_with("The macro stopped: Nothing to undo. ' 'change")
    );
    h.keys("q^Z");
    assert_eq!(h.text(), "b a a a\na a a a\n");
}

/// In a macro they're all part of the macro's step.
#[test]
fn query_replace_in_a_macro_is_in_its_step() {
    let mut h = ten_rows("a a a\na a a\n");
    h.keys("m[<F6>a^Mb^M  qmjm]");
    assert_eq!(h.text(), "b b a\na a a\n");
    h.keys("<F4>");
    assert_eq!(h.text(), "b b a\nb b a\n");
    h.keys("^Z");
    assert_eq!(h.text(), "b b a\na a a\n");
}

/// So are all the runs of a macro with a count.
#[test]
fn a_macro_with_a_count_undoes_in_one_step() {
    let start = "a a\n".repeat(150);
    let mut h = ten_rows(&start);
    h.keys("m[<F6>a^Mb^M qmjm]");
    h.keys("100<F4>");
    let changed = format!("{}{}", "b a\n".repeat(101), "a a\n".repeat(49));
    assert_eq!(h.text(), changed);
    h.keys("^Z");
    assert_eq!(h.text(), format!("b a\n{}", "a a\n".repeat(149)));
    h.keys("^Y");
    assert_eq!(h.text(), changed);
}

/// Those changed one at a time are steps of their own, and the rest at once
/// is one; what was skipped is left, and the cursor keeps its place.
#[test]
fn query_replace_some_then_the_rest() {
    let mut h = ten_rows("cat Cat\ncat CAT cat\nend cat\n");
    h.keys("<F6>cat^Mhorse^M n!");
    let changed = "horse Cat\nhorse HORSE horse\nend horse\n";
    assert_eq!(h.text(), changed);
    assert_eq!(h.message(), "Replaced 5 occurrences.");
    assert_eq!(h.cursor(), (0, 0));
    h.keys("^Z");
    assert_eq!(h.text(), "horse Cat\ncat CAT cat\nend cat\n");
    h.keys("^Y");
    assert_eq!(h.text(), changed);
    h.keys("^Z^Z");
    assert_eq!(h.text(), "cat Cat\ncat CAT cat\nend cat\n");
    // From the middle, nothing before the cursor changes.
    h.keys("<C-Home>mj<F6>cat^Mx^M!");
    assert_eq!(h.text(), "cat Cat\nx X x\nend x\n");
    assert_eq!(h.cursor(), (0, 1));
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
    h.keys("<S-F8>mj`<S-F8>");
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
    h.keys("<S-F7><S-F8>");
    assert_eq!(h.text(), "      x\n      \n");
    h.keys("ab<S-F11><S-F7><S-F8>c");
    assert_eq!(h.text(), "      x\n      ab\n\tc\n");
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
    h.keys("m[");
    assert_eq!(h.message(), "Remembering...");
    h.keys("`-<Esc>mjm]");
    assert_eq!(h.message(), "Keyboard macro defined.");
    h.keys("<F4>2<F4>");
    assert_eq!(h.text(), "-a\n-b\n-c\n-d\n");
}

#[test]
fn keyboard_macros_can_be_renamed() {
    let mut h = ten_rows("abcdef\n");
    h.keys("m[<Right>m]mr3m[<Right><Right>m]");
    h.keys("m3");
    assert_eq!(h.cursor(), (4, 0));
    h.keys("<F4>");
    assert_eq!(h.cursor(), (6, 0));
}

#[test]
fn control_bracket_ends_a_macro_in_insert_mode() {
    let mut h = ten_rows("\n");
    h.keys("m[`ab<C-A-z>m]<Esc><F4>");
    assert_eq!(h.text(), "abab\n");
}

#[test]
fn calling_macro_0_while_defining_it() {
    let mut h = ten_rows("x\n");
    h.keys("m[<F4>");
    assert_eq!(
        h.message(),
        "You can't call a keyboard macro while defining it!"
    );
}

#[test]
fn control_at_lets_the_user_answer_a_prompt_in_a_macro() {
    // WOOD/NEW.DOC Feb 27, 1987: Return ends the user's part; the macro's
    // own Return ends the prompt. `default` has `\@` for the original's `^@`.
    // New: remembering it, the user types a sample, which the search goes
    // on with but the macro leaves out.
    let mut h = ten_rows("aa bb aa bb\n");
    h.keys(r"<F5>b^M<C-Home>m[<F5>\\@aa^M");
    assert_eq!(h.rows().last().unwrap(), "Search for: aa");
    h.keys("^M");
    assert_eq!(h.cursor(), (2, 0));
    h.keys("m]");
    assert_eq!(h.message(), "Keyboard macro defined.");
    h.keys("<C-Home>");
    h.keys("<F4>bb^M");
    assert_eq!(h.cursor(), (5, 0));
    h.keys("<F4>aa^M");
    assert_eq!(h.cursor(), (8, 0));
}

/// A macro remembered with `\@` is the one written by hand: what's typed
/// after it is the macro's, put after the user's part of the answer.
#[test]
fn control_at_is_remembered_as_it_is_written() {
    let written = r"
%mode control

| | |
|---|---|
| {{macro <S-F12> = <C-Home><F5>x\\@abc<Enter>}} | Find. |
";
    for (remember, play) in [("", "<S-F12>"), (r"m[<C-Home><F5>x\\@foo^Mabc^Mm]", "<F4>")] {
        let mut h = ten_rows("xabc foo fooabc xfooabc\n");
        with(&mut h, written);
        if remember.is_empty() {
            h.keys(play);
        } else {
            // The sample, foo, is the search's as it's remembered.
            h.keys(remember);
            assert_eq!(h.cursor(), (23, 0), "{remember}");
            h.keys("<C-Home>");
            h.keys(play);
        }
        assert!(h.rows().last().is_some_and(|r| r.ends_with(" x")), "{play}");
        h.keys("foo^M");
        assert_eq!(h.cursor(), (23, 0), "{remember}");
        assert!(!h.exited);
    }
}

#[test]
fn an_error_stops_a_macro() {
    let mut h = ten_rows("a x\nb\n");
    // Right ends the selected match, so "!" goes in after it.
    h.keys("m[<F5>x^M<Right>`!<Esc>m]<C-Home>99<F4>");
    // The first run adds a second "!"; the second can't find an "x" after
    // the cursor, which stops the other 97, and says so.
    assert_eq!(h.text(), "a x!!\nb\n");
    assert_eq!(h.message(), "The macro stopped: Can't find it!");
}

/// New: why it stopped, in a readonly file.
#[test]
fn a_macro_says_it_stopped() {
    let mut h = ten_rows("one\ntwo\nthree\n");
    h.keys("<Esc><C-A-z>m[y<Down><C-A-z>m]");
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
    h.keys("5000mj");
    assert!(h.slices > 0);
    assert_eq!(h.editor.cursor_position(), text.find("line 5001").unwrap());
    h.keys("<C-Home>");
    h.key_now("9000mj");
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
    h.key_now("9000mj");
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
        h.keys("20mj`x<Esc>");
        assert!(h.rows()[7].contains("xline 21"), "{}", h.screen());
        h
    };
    let shows = |h: &Harness, line: &str| h.rows().iter().any(|r| r == line);
    // Searching, which leaves scrolling to the end of the event: far down
    // the file, a pause there, and back.
    for pause in ["", "2500<Left>2500<Right>", "^S"] {
        let mut h = with_macro(&format!("<F5>9999^M{pause}<S-F5>xline^M"));
        let before = h.rows()[..8].to_vec();
        h.keys("<S-F12>");
        assert_eq!(h.message(), "", "both searches found something");
        let written = h.files["test.txt"].windows(5).any(|w| w == b"xline");
        assert_eq!(written, pause == "^S");
        let after = h.rows()[..8].to_vec();
        assert_eq!(after, before, "{pause}");
        assert_eq!(h.slices > 0, pause.starts_with('2'));
    }
    // Waiting for an answer, it shows where the cursor is.
    let mut h = with_macro(r"<C-End><F5>\\@");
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
        h.keys("20mj`x<Esc>");
        assert!(h.rows()[7].contains("xline 21"), "{}", h.screen());
        h
    };
    let keys = "<F5>150^M<S-F5>xline^M";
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
    h.keys_ahead("<F5>150^M");
    assert!(h.rows().iter().any(|r| r == "line 150"), "{}", h.screen());

    h.files.insert("b.txt".into(), b"one\ntwo\n".to_vec());
    h.keys_ahead("^Ob.txt^Mmj`x<Esc>");
    assert_eq!(h.text(), "one\nxtwo\n");
}

/// Commands that make undo steps of their own, as moving a line or pasting
/// does, are in a macro's step too, with a count as well.
#[test]
fn a_macro_that_moves_lines_undoes_in_one_step() {
    let mut h = ten_rows("a\nb\nc\nd\n");
    h.keys("mjmjm[`X<Esc><A-Up>m]");
    assert_eq!(h.text(), "a\nXc\nb\nd\n");
    h.keys("mjmj<F4>");
    assert_eq!(h.text(), "a\nXc\nXd\nb\n");
    h.keys("^Z");
    assert_eq!(h.text(), "a\nXc\nb\nd\n");
    h.keys("^Y");
    assert_eq!(h.text(), "a\nXc\nXd\nb\n");
    // A count, typed or in the macro: the line goes up twice.
    let mut h = ten_rows("a\nb\nc\nd\n");
    h.keys("mjmjmj2<A-Up>");
    assert_eq!(h.text(), "a\nd\nb\nc\n");
    h.keys("^Z");
    assert_eq!(h.text(), "a\nb\nc\nd\n");
    let mut h = ten_rows("a\nb\nc\nd\n");
    h.keys("mjmjmjm[`Y<Esc>2<A-Up>m]");
    assert_eq!(h.text(), "a\nYd\nb\nc\n");
    h.keys("mjmj<F4>");
    assert_eq!(h.text(), "a\nYc\nYd\nb\n");
    h.keys("^Z");
    assert_eq!(h.text(), "a\nYd\nb\nc\n");
}
