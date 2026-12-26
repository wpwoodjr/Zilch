//! Milestone M2 behaviour. Each test names the original routine it
//! reproduces (on `window-last`), or says what is new.

mod harness;
use harness::Harness;

/// 10 rows: 8 text rows, a mode line, and the message line.
fn ten_rows(text: &str) -> Harness {
    Harness::new(40, 10, text)
}

// ---- Marks, regions, kill and Save -----------------------------------------

#[test]
fn s_copies_the_region_to_save_and_the_clipboard() {
    // MARK.RAT save_text; the clipboard is new.
    let mut h = ten_rows("hello world\n");
    h.keys(",p>s");
    assert_eq!(h.message(), "Saved 5 characters.");
    assert_eq!(h.editor.buffer_text("Save").as_deref(), Some("hello"));
    assert_eq!(h.clipboard.as_deref(), Some("hello"));
    assert_eq!(h.text(), "hello world\n");
}

#[test]
fn marks_can_be_set_in_either_order() {
    let mut h = ten_rows("hello world\n");
    h.keys("p.t,s");
    assert_eq!(h.message(), "Saved 5 characters.");
    assert_eq!(h.editor.buffer_text("Save").as_deref(), Some("hello"));
}

#[test]
fn region_commands_need_both_marks() {
    let mut h = ten_rows("abc\n");
    h.keys(",s");
    assert_eq!(h.message(), "Both marks must be set!");
    assert_eq!(h.bells, 1);
}

#[test]
fn control_e_cuts_and_control_a_puts_it_back() {
    // MARK.RAT extract_text, add_text_after_cursor.
    let mut h = ten_rows("one two three\n");
    h.keys("p<p>^E");
    assert_eq!(h.text(), "one three\n");
    assert_eq!(h.message(), "Extracted 4 characters.");
    assert_eq!(h.clipboard.as_deref(), Some(" two"));
    // The marks are cleared.
    h.keys("s");
    assert_eq!(h.message(), "Both marks must be set!");
    // ^A inserts after the cursor, with the marks around it.
    h.keys("<End>^A");
    assert_eq!(h.text(), "one three two\n");
    assert_eq!(h.cursor(), (9, 0));
    h.keys("^D");
    assert_eq!(h.text(), "one three\n");
    assert_eq!(h.message(), "Deleted 4 characters.");
}

#[test]
fn insert_mode_control_a_inserts_before_the_cursor() {
    let mut h = ten_rows("ab\n");
    h.keys(",l.s`^A^A`");
    assert_eq!(h.text(), "aaab\n");
    assert_eq!(h.cursor(), (3, 0));
}

#[test]
fn control_u_kills_through_the_end_of_the_line() {
    // EDFUNC.RAT kill_through_end_of_line, yank_kill.
    let mut h = ten_rows("one\ntwo\nthree\n");
    h.keys("^U");
    assert_eq!(h.text(), "two\nthree\n");
    assert_eq!(h.editor.buffer_text("kill").as_deref(), Some("one\n"));
    // Each kill replaces kill.
    h.keys("2^U");
    assert_eq!(h.text(), "");
    assert_eq!(h.editor.buffer_text("kill").as_deref(), Some("three\n"));
    h.keys("^U");
    assert_eq!(h.message(), "You're at the end of the buffer.");
    // ^R inserts kill after the cursor in control mode...
    h.keys("^R");
    assert_eq!(h.text(), "three\n");
    assert_eq!(h.cursor(), (0, 0));
    // ...and before it in insert mode.
    h.keys("`^R`");
    assert_eq!(h.text(), "three\nthree\n");
    assert_eq!(h.cursor(), (0, 1));
}

#[test]
fn control_r_with_nothing_killed() {
    let mut h = ten_rows("x\n");
    h.keys("^R");
    assert_eq!(h.message(), "Non-existent buffer: \"kill\"");
}

#[test]
fn marks_move_with_edits() {
    let mut h = ten_rows("abc def\n");
    h.keys("p<p>t`XY`s");
    assert_eq!(h.editor.buffer_text("Save").as_deref(), Some(" def"));
}

#[test]
fn saved_location() {
    // MARK.RAT save_location, goto_save_location,
    // exchange_dot_and_save_location.
    let text: String = (1..=40).map(|i| format!("line {i}\n")).collect();
    let mut h = ten_rows(&text);
    h.keys("jjjll=");
    assert_eq!(h.message(), "Current location saved.");
    h.keys("nnn^");
    assert_eq!(h.cursor(), (2, 3));
    assert_eq!(h.rows()[0], "line 1");
    h.keys("nn*");
    assert_eq!(h.cursor(), (2, 3));
    h.keys("*");
    assert_eq!(h.rows()[0], "line 11");
}

#[test]
fn case_commands() {
    // MARK.RAT case_change; BUFFER.RAT bu_switch_case.
    let mut h = ten_rows("Hello WORLD\n");
    h.keys(",m.x^");
    assert_eq!(h.text(), "hello world\n");
    h.keys("w^");
    assert_eq!(h.message(), "Buffer is now in upper case mode.");
    h.keys("x^");
    assert_eq!(h.text(), "HELLO WORLD\n");
    // The marks still bound the region.
    h.keys("s");
    assert_eq!(h.message(), "Saved 11 characters.");
    // Typing is upper case too.
    h.keys("t`ab`~cd");
    assert_eq!(h.text(), "ABCDLLO WORLD\n");
    h.keys("^[w^");
    assert_eq!(h.message(), "Buffer is now in lower/upper case mode.");
}

#[test]
fn control_p_writes_the_region_to_a_file() {
    // MARK.RAT write_text.
    let mut h = ten_rows("one two\n");
    h.keys(",p.^Pout.txt^M");
    assert_eq!(h.files["out.txt"], b"one");
    assert_eq!(h.message(), "Wrote out.txt");
}

#[test]
fn prompt_control_a_inserts_save() {
    // PROMPT.BND pr_add_text_before_cursor.
    let mut h = ten_rows("out.txt\n");
    h.keys(",m.s^P^A^M");
    assert_eq!(h.files["out.txt"], b"out.txt");
}

/// New: a prompt has the keys the text has for moving and deleting by
/// words, and Delete.
#[test]
fn prompts_move_and_delete_by_words() {
    let mut h = ten_rows("text\n");
    let mut answer = |keys: &str, shown: &str| {
        h.keys("/one two.txt three");
        h.keys(keys);
        // `|` is where the cursor is.
        h.keys("\\|");
        let row = h.rows().last().cloned().unwrap_or_default();
        assert!(row.ends_with(shown), "{keys}: {row}");
        h.keys("^G");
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
    for before in ["", "`", "~"] {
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
/// where those edit text; elsewhere, and with Ctrl, they're keys of their own.
#[test]
fn shift_with_return_and_backspace_is_bound_where_they_edit() {
    let mut h = ten_rows("");
    h.keys("`ab<S-Backspace><S-Return>c<S-Esc>");
    assert_eq!(h.message(), "Shift+Esc isn't bound to anything.");
    h.keys("^[<S-Return>");
    assert_eq!(h.message(), "Shift+Return isn't bound to anything.");
    assert_eq!(h.text(), "a\nc");
    h.keys("t/A<S-Return>");
    assert_eq!(h.cursor(), (1, 0));
    h.keys("`<C-Return>");
    assert_eq!(h.message(), "Ctrl+Return isn't bound to anything.");
    h.keys("<C-;>");
    assert_eq!(h.text(), "a\nc");
}

#[test]
fn undo_restores_a_cut() {
    let mut h = ten_rows("one two\n");
    h.keys(",p.^E^Z");
    assert_eq!(h.text(), "one two\n");
}

// ---- Search and query replace ----------------------------------------------

#[test]
fn search_forward_and_back() {
    // SEARCH.RAT: case-insensitive; the cursor ends after the match.
    let mut h = ten_rows("one Two two\nthree TWO\n");
    h.keys("/two^M");
    assert_eq!(h.cursor(), (7, 0));
    h.keys("/^M");
    assert_eq!(h.cursor(), (11, 0));
    h.keys("/^M");
    assert_eq!(h.cursor(), (9, 1));
    h.keys("/^M");
    assert_eq!(h.message(), "Can't find it!");
    assert_eq!(h.bells, 1);
    // Back: each search finds the one before.
    h.keys("\\\\^M");
    assert_eq!(h.cursor(), (11, 0));
    h.keys("\\\\^M\\\\^M");
    assert_eq!(h.cursor(), (7, 0));
    h.keys("\\\\^M");
    assert_eq!(h.message(), "Can't find it!");
}

#[test]
fn search_with_a_count_and_no_previous_string() {
    let mut h = ten_rows("a x a x a x\n");
    h.keys("/^M");
    assert_eq!(h.message(), "No previous search string!");
    h.keys("3/x^M");
    assert_eq!(h.cursor(), (11, 0));
}

#[test]
fn search_is_case_insensitive_for_unicode() {
    let mut h = ten_rows("x \u{c9}T\u{c9}\n");
    h.keys("/\u{e9}t\u{e9}^M");
    assert_eq!(h.cursor(), (5, 0));
}

#[test]
fn f1_and_f2_search_again() {
    // WOOD/VT.BND PF1 and PF2.
    let mut h = ten_rows("ab ab ab\n");
    h.keys("/ab^M<F2>");
    assert_eq!(h.cursor(), (5, 0));
    h.keys("<F1>");
    assert_eq!(h.cursor(), (2, 0));
    // From insert mode they leave insert mode first.
    h.keys("`<F2>");
    assert_eq!(h.cursor(), (5, 0));
    assert!(h.rows()[8].starts_with("test.txt"));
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
    // `new` has the find box instead (find.rs).
    for (set, find, back, replace) in [
        ("og-zilch", "/", "\\\\", "c"),
        ("default", "/", "\\\\", "c"),
    ] {
        let mut h = ten_rows("cat dog cat Cat ox\ncat\n");
        let source = zilch_core::md_bindings::built_in(set).unwrap();
        h.editor.load_markdown_bindings(set, source);
        let word = "<S-Right><S-Right><S-Right>";
        h.keys(&format!("{word}{find}"));
        assert_eq!(bottom(&h), "Search for: cat", "{set}");
        assert_eq!(selected(&h), "cat");
        h.keys("^M");
        assert_eq!(h.cursor(), (11, 0), "{set}");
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
        h.keys(&format!("<Esc>{find}<Left>r<End>s"));
        assert_eq!(bottom(&h), "Search for: carts");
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
        assert_eq!(h.cursor(), (11, 0), "{set}");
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
/// pasted, or with `^J`; each break shows as `<newline>`. (A selection of
/// several lines is where to look instead, edit.rs.)
#[test]
fn searches_of_several_lines() {
    let bottom = |h: &Harness| h.rows().last().unwrap().clone();
    let mut h = ten_rows("one\ntwo\none\ntwo\none\n");
    h.keys("/one^Jtwo<Left><Left><Left>");
    assert_eq!(bottom(&h), "Search for: one<newline>two");
    assert_eq!(h.cursor(), (24, 9));
    h.keys("<Left>");
    assert_eq!(h.cursor(), (15, 9));
    h.keys("^M");
    assert_eq!(h.cursor(), (3, 1));
    h.keys("<C-Home>c");
    h.paste("e\ntwo\n");
    assert_eq!(bottom(&h), "Old string? e<newline>two<newline>");
    h.keys("^M-^J^M!");
    assert_eq!(h.text(), "on-\non-\none\n");
    // One selected in a macro being made.
    let mut h = ten_rows("a\nb\na\nb\na\nb\n");
    h.keys("<S-Right>[/^M]");
    assert_eq!(h.cursor(), (1, 2));
    h.keys("xm");
    assert_eq!(h.cursor(), (1, 4));
    // A copied line goes without its line break, as at other questions,
    // which leave them all out.
    let mut h = ten_rows("one\ntwo\none\n");
    let source = zilch_core::md_bindings::built_in("new").unwrap();
    h.editor.load_markdown_bindings("new", source);
    // In the find box, at the top of the window.
    let top = |h: &Harness| h.screen().lines().next().unwrap_or("").to_string();
    h.keys("^C^F^V");
    assert!(top(&h).starts_with(" one "), "{}", top(&h));
    // Esc leaves the match selected, so from the top.
    h.keys("<Esc><C-Home><S-Down><S-Right>^C^F<Backspace>^V");
    assert!(top(&h).contains("ine>t "), "{}", top(&h));
    h.keys("<Esc><C-A-f>l");
    h.paste("x\ny");
    assert!(bottom(&h).ends_with(" xy"), "{}", bottom(&h));
}

/// A macro gives its own answer, whatever's selected when it runs; one made
/// with the text selected has that.
#[test]
fn macros_keep_the_text_selected() {
    let mut h = ten_rows("cat dog cat dog cat\n");
    h.keys("<S-Right><S-Right><S-Right>[cemu^Mox^M!]");
    assert_eq!(h.text(), "cat dog cat dog cat\n");
    let mut h = ten_rows("cat dog cat dog cat\n");
    h.keys("<S-Right><S-Right><S-Right>[/^M]");
    assert_eq!(h.cursor(), (11, 0));
    // `dog` is selected now.
    h.keys("<Right><S-Right><S-Right><S-Right>xm");
    assert_eq!(h.cursor(), (19, 0));
    // Replaced by what's typed, it's not in the macro.
    h.keys("m[/dog^M]m<S-Right>xm");
    assert_eq!(h.cursor(), (7, 0));
    // The search keys still search for the same thing again.
    h.keys("<S-Right><F2>");
    assert_eq!(h.cursor(), (15, 0));
}

#[test]
fn query_replace() {
    // CHANGE.BND query_replace_string: space or y replaces, n skips, keeping
    // the case of the first letters; the cursor returns to where it began.
    let mut h = ten_rows("cat Cat CAT cat cat\n");
    h.keys("ccat^Mdog^M");
    assert!(h.message().starts_with("' 'change"));
    assert_eq!(h.cursor(), (3, 0));
    h.keys(" yn.");
    assert_eq!(h.text(), "dog Dog CAT dog cat\n");
    assert_eq!(h.message(), "Replaced 3 occurrences.");
    assert_eq!(h.cursor(), (0, 0));
    assert!(h.rows()[8].starts_with("test.txt"));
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
    for set in ["og-zilch", "new"] {
        let mut h = ten_rows("a cat\nCat\nno cat\n");
        let source = zilch_core::md_bindings::built_in(set).unwrap();
        h.editor.load_markdown_bindings(set, source);
        let keys = if set == "new" { "^R" } else { "c" };
        h.keys(&format!("{keys}cat^Mdogs^M"));
        assert_eq!(selected(&h), [(0, "cat".to_string())], "{set}");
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
    h.keys(",ccat^Mox^Mynyq");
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
    h.keys("l.s/^A");
    assert!(
        h.rows()
            .last()
            .unwrap()
            .ends_with(": a ox<newline>b Cat<newline>c ox"),
        "{}",
        h.screen()
    );
    h.keys("^G^Z^Z");
    // All of them: the first, and how many.
    h.keys("gccat^Mox^M!");
    assert_eq!(h.text(), "a ox\nb Ox\nc ox\nd ox\n");
    h.keys("^Z");
    assert_eq!((selected(&h).as_str(), h.cursor()), ("cat", (5, 0)));
    assert_eq!(h.message(), "4 replacements undone; this is the first.");
    h.keys("^Y");
    assert_eq!((selected(&h).as_str(), h.cursor()), ("ox", (4, 0)));
    assert_eq!(h.message(), "4 replacements redone; this is the first.");
    // With a count, and with nothing in its place.
    h.keys("^Zg3ccat^M^M");
    assert_eq!(h.text(), "a \nb \nc \nd cat\n");
    h.keys("^Z");
    assert_eq!((selected(&h).as_str(), h.cursor()), ("cat", (5, 0)));
    h.keys("^Y");
    assert_eq!((selected(&h).as_str(), h.cursor()), ("", (2, 0)));
    // In a macro, the step is the macro's.
    let mut h = ten_rows("a cat\nb cat\n");
    h.keys("[`x`ccat^Mox^M.]^Z");
    assert_eq!(h.text(), "xa cat\nb cat\n");
    let mut h = ten_rows("a cat\nb cat\nc cat\n");
    h.keys("[`x`ccat^Mox^M.j]^Z^Z");
    h.keys("xm");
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
    h.keys("ccat^Mdog^M!");
    assert_eq!(h.text(), "dog Dog DOG\n");
    assert_eq!(h.message(), "Replaced 3 occurrences.");
}

#[test]
fn query_replace_with_a_count_asks_nothing() {
    let mut h = ten_rows("a a a a\n");
    h.keys("2ca^Mb^M");
    assert_eq!(h.text(), "b b a a\n");
    assert_eq!(h.message(), "Replaced 2 occurrences.");
}

#[test]
fn query_replace_other_keys_stop_and_equals_returns_here() {
    let mut h = ten_rows("x a\ny a\nz a\n");
    h.keys("ca^Mb^Mn=q");
    assert_eq!(h.message(), "No replacements done.");
    assert_eq!(h.cursor(), (3, 1));
    assert_eq!(h.bells, 0);
}

#[test]
fn query_replace_is_one_undo_step() {
    let mut h = ten_rows("a a a\n");
    h.keys("ca^Mbb^M!^Z");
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
        h.keys(&format!("c<Space>^M{new}^My={rest}{more}"));
        assert_eq!(h.text(), text);
        assert_eq!(h.cursor(), (column, 0), "{new:?} {rest}");
    }
}

/// New: each replacement the user agrees to is an undo step, so a mistake can
/// be undone alone; undoing goes to it.
#[test]
fn query_replace_one_at_a_time_undoes_one_at_a_time() {
    let mut h = ten_rows("a b a b\na\n");
    h.keys("lca^Mxx^M y.");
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
    for set in ["og-zilch", "default", "new"] {
        let mut h = ten_rows("a b a b a b a\n");
        let source = zilch_core::md_bindings::built_in(set).unwrap();
        h.editor.load_markdown_bindings(set, source);
        h.keys(if set == "new" { "^R" } else { "c" });
        h.keys("a^Mxyz^M^Z");
        assert!(
            h.message().starts_with("Nothing to undo. ' 'change"),
            "{set}"
        );
        assert!(h.message().len() < 80);
        // The message says when there's something to undo or redo.
        assert!(!h.message().contains("undo "), "{}", h.message());
        h.keys("yny");
        assert!(h.message().ends_with(" '^Z'undo 'Esc'stop"), "{set}");
        h.keys("^Z");
        assert!(
            h.message().ends_with(" '^Z'undo '^Y'redo 'Esc'stop"),
            "{set}"
        );
        assert!(h.message().len() <= 80);
        assert_eq!(h.text(), "xyz b a b a b a\n", "{set}");
        assert_eq!(h.cursor(), (11, 0), "{set}");
        assert!(h.message().starts_with("' 'change"), "{}", h.message());
        h.keys("^Z");
        assert_eq!(h.text(), "a b a b a b a\n", "{set}");
        assert_eq!(h.cursor(), (1, 0), "{set}");
        // Both again, the cursor on the next; nothing more to do again.
        h.keys("^Y<C-S-z>^Y");
        assert_eq!(h.text(), "xyz b a b xyz b a\n", "{set}");
        assert!(
            h.message().starts_with("Nothing to redo. ' 'change"),
            "{set}"
        );
        assert_eq!(h.cursor(), (17, 0), "{set}");
        // Undone and left; what's undone isn't counted.
        h.keys("^Zny");
        assert_eq!(h.text(), "xyz b a b a b xyz\n", "{set}");
        assert_eq!(h.message(), "Replaced 2 occurrences.", "{set}");
        // Over now: the same key undoes as always.
        h.keys("^Z^Z");
        assert_eq!(h.text(), "a b a b a b a\n", "{set}");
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
        h.keys(&format!("c<Space>^M--^M{keys}"));
        assert_eq!(h.text(), text, "{keys}");
        assert_eq!(h.cursor(), (column, 0), "{keys}");
    }
}

/// A macro's replacements are one undo step, so there's no undoing only the
/// last of them.
#[test]
fn query_replace_does_not_undo_a_whole_macro() {
    let mut h = ten_rows("a a a a\na a a a\n");
    h.keys("[ca^Mb^Myy^Zqj]");
    assert_eq!(h.text(), "b a a a\na a a a\n");
    h.keys("xm");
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
    h.keys("[ca^Mb^M  qj]");
    assert_eq!(h.text(), "b b a\na a a\n");
    h.keys("xm");
    assert_eq!(h.text(), "b b a\nb b a\n");
    h.keys("^Z");
    assert_eq!(h.text(), "b b a\na a a\n");
}

/// So are all the runs of a macro with a count.
#[test]
fn a_macro_with_a_count_undoes_in_one_step() {
    let start = "a a\n".repeat(150);
    let mut h = ten_rows(&start);
    h.keys("[ca^Mb^M qj]");
    h.keys("100xm");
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
    h.keys("ccat^Mhorse^M n!");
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
    h.keys("tjccat^Mx^M!");
    assert_eq!(h.text(), "cat Cat\nx X x\nend x\n");
    assert_eq!(h.cursor(), (0, 1));
}

// ---- Indentation -----------------------------------------------------------

#[test]
fn control_b_and_control_v_indent_lines() {
    // INDENT.RAT do_indent: by 2 columns, tabs where they fit, then the next
    // line.
    let mut h = ten_rows("a\n  b\n\nc\n");
    h.keys("^B^B");
    assert_eq!(h.text(), "  a\n    b\n\nc\n");
    assert_eq!(h.cursor(), (0, 2));
    h.keys("t4^B");
    assert_eq!(h.text(), "    a\n      b\n\n  c\n");
    h.keys("t^B^B^B");
    assert_eq!(h.text(), "      a\n\tb\n\n  c\n");
    h.keys("t^V");
    assert_eq!(h.text(), "    a\n\tb\n\n  c\n");
}

#[test]
fn tab_in_control_mode_sets_the_indent_for_insert_mode_tab() {
    // KEY1.BND get_current_indent, tab_to_indent.
    let mut h = ten_rows("\t  x\ny\n");
    h.keys("^Ij`^I");
    assert_eq!(h.text(), "\t  x\n\t  y\n");
    // Past the indent, Tab is a tab.
    h.keys("^I");
    assert_eq!(h.text(), "\t  x\n\t  \ty\n");
}

#[test]
fn insert_mode_indent_keys() {
    // INSERT.RAT in_increase_indent, in_decrease_indent;
    // KEY1.BND set_indent_at_current_column.
    let mut h = ten_rows("x\n");
    h.keys("`^E");
    assert_eq!(h.text(), "  x\n");
    assert_eq!(h.cursor(), (3, 0));
    h.keys("^E^E^E");
    assert_eq!(h.text(), "\tx\n");
    h.keys("^W");
    assert_eq!(h.text(), "      x\n");
    h.keys("^M^I");
    assert_eq!(h.text(), "      x\n      \n");
    h.keys("ab^D^M^Ic");
    assert_eq!(h.text(), "      x\n      ab\n\tc\n");
}

// ---- Deleting words (F3, F4) ----------------------------------------------

#[test]
fn f3_and_f4_delete_words() {
    // WOOD/VT.BND PF3, PF4: in control mode they also enter insert mode.
    let mut h = ten_rows("one two three\n");
    h.keys("p<F4>");
    assert_eq!(h.text(), "one three\n");
    assert!(h.rows()[8].starts_with("<I>"));
    h.keys("<F3>");
    assert_eq!(h.text(), " three\n");
}

// ---- Keyboard macros -------------------------------------------------------

#[test]
fn keyboard_macro_records_and_replays() {
    // MACRO.RAT ma_begin, ma_end, ma_invoke.
    let mut h = ten_rows("a\nb\nc\nd\n");
    h.keys("[");
    assert_eq!(h.message(), "Remembering...");
    h.keys("`-`j]");
    assert_eq!(h.message(), "Keyboard macro defined.");
    h.keys("xm2x0");
    assert_eq!(h.text(), "-a\n-b\n-c\n-d\n");
}

#[test]
fn keyboard_macros_can_be_renamed() {
    let mut h = ten_rows("abcdef\n");
    h.keys("[l]xr3[ll]");
    h.keys("x3");
    assert_eq!(h.cursor(), (4, 0));
    h.keys("xm");
    assert_eq!(h.cursor(), (6, 0));
}

#[test]
fn control_bracket_ends_a_macro_in_insert_mode() {
    let mut h = ten_rows("\n");
    h.keys("[`ab^]`xm");
    assert_eq!(h.text(), "abab\n");
}

#[test]
fn calling_macro_0_while_defining_it() {
    let mut h = ten_rows("x\n");
    h.keys("[xm");
    assert_eq!(
        h.message(),
        "You can't call a keyboard macro while defining it!"
    );
}

#[test]
fn control_at_lets_the_user_answer_a_prompt_in_a_macro() {
    // WOOD/NEW.DOC Feb 27, 1987: Return ends the user's part; the macro's
    // own Return ends the prompt. New: remembering it doesn't ask.
    let mut h = ten_rows("aa bb aa bb\n");
    h.keys("/b^Mt[/^@");
    // New: shown where it was typed, as ^J is <newline>.
    assert_eq!(h.rows().last().unwrap(), "Search for: <prompt>");
    assert_eq!(h.cursor(), (20, 9));
    h.keys("^M]");
    assert_eq!(h.message(), "Keyboard macro defined.");
    h.keys("t");
    h.keys("xmbb^M");
    assert_eq!(h.cursor(), (5, 0));
    h.keys("xmaa^M");
    assert_eq!(h.cursor(), (8, 0));
}

/// A macro remembered with `^@` is the one written by hand: what's typed
/// after it is the macro's, put after the user's part of the answer.
#[test]
fn control_at_is_remembered_as_it_is_written() {
    let og = zilch_core::md_bindings::built_in("og-zilch").expect("og-zilch");
    let written =
        format!("{og}\n%mode control\n| {{{{macro <A-f> = t/x^@abc<Return>}}}} | Find. |\n");
    for (remember, play) in [
        ("", "<A-f>"),
        ("[t/x^@abc^M]", "xm"),
        ("[t/x<C-S-2>abc^M]", "xm"),
    ] {
        let mut h = ten_rows("xabc foo fooabc xfooabc\n");
        h.editor.load_markdown_bindings("written", &written);
        if remember.is_empty() {
            h.keys(play);
        } else {
            // Shown where it was typed, and what comes after.
            let (keys, after) = remember.split_at(remember.len() - 6);
            h.keys(keys);
            assert!(h.rows().last().unwrap().ends_with(" x<prompt>"), "{keys}");
            h.keys(after);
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
    // `l` ends the selected match, so "!" goes in after it.
    h.keys("[/x^Ml`!`]t99xm");
    // The first run adds a second "!"; the second can't find an "x" after
    // the cursor, which stops the other 97, and says so.
    assert_eq!(h.text(), "a x!!\nb\n");
    assert_eq!(h.message(), "The macro stopped: Can't find it!");
}

/// New: why it stopped, in a readonly file, as in `new`.
#[test]
fn a_macro_says_it_stopped() {
    let mut h = ten_rows("one\ntwo\nthree\n");
    let source = zilch_core::md_bindings::built_in("new").unwrap();
    h.editor.load_markdown_bindings("new", source);
    h.keys("<C-A-z>m[z<Down><C-A-z>m]");
    assert_eq!(h.text(), "zone\ntwo\nthree\n");
    h.keys("<C-A-f>o<F4>");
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
    h.keys("5000j");
    assert!(h.slices > 0);
    assert_eq!(h.editor.cursor_position(), text.find("line 5001").unwrap());
    h.keys("t");
    h.key_now("9000j");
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
    let og = zilch_core::md_bindings::built_in("og-zilch").expect("og-zilch");
    let mine = og.replace("{{interrupt ^C}}", "{{interrupt ^G}}");
    h.editor.load_markdown_bindings("mine", &mine);
    assert!(h.editor.binding_warnings().is_empty());
    h.key_now("9000j");
    h.key_now("^C");
    assert!(h.editor.is_busy(), "^C waits its turn");
    h.key_now("^G");
    assert!(!h.editor.is_busy());
    assert_eq!(h.message(), "Interrupted.");
    // Map 10, which `mode_10` can't switch to.
    let mine = mine.replace("{{redraw r}}", "{{redraw r}} {{mode_10 <F9>}}");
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
    h.keys("`x`");
    assert_eq!(h.editor.next_wakeup(), Some(31_000));
    h.tick(30_000);
    assert!(h.checkpoints.is_empty());
    // Typing just before it's due delays it until a pause.
    h.tick(30_900);
    h.keys("`y`");
    h.tick(31_000);
    assert!(h.checkpoints.is_empty());
    h.tick(31_900);
    assert_eq!(h.checkpoints["test.txt"], b"xyabc\n");
    assert_eq!(h.editor.next_wakeup(), None);
    // Saving deletes it.
    h.keys("^T");
    assert!(h.checkpoints.is_empty());
}

#[test]
fn checkpoint_now_and_interval() {
    // KEY1.BND checkpoint_modified_files: ! now, n! sets the interval.
    let mut h = ten_rows("abc\n");
    h.keys("`x`!");
    assert_eq!(h.message(), "Checkpointed 1 file.");
    assert_eq!(h.checkpoints["test.txt"], b"xabc\n");
    h.keys("`z`1!");
    assert_eq!(h.message(), "Checkpointed 1 file.");
    assert_eq!(h.checkpoints["test.txt"], b"xzabc\n");
    h.keys("5!");
    assert_eq!(
        h.message(),
        "A checkpoint will be written 5 seconds after a change."
    );
    h.tick(100_000);
    h.keys("`y`");
    assert_eq!(h.editor.next_wakeup(), Some(105_000));
}

#[test]
fn undoing_to_the_saved_text_deletes_the_checkpoint() {
    let mut h = ten_rows("abc\n");
    h.keys("`x`!^Z");
    assert!(h.checkpoints.is_empty());
}

#[test]
fn exiting_without_saving_deletes_the_checkpoint() {
    let mut h = ten_rows("abc\n");
    h.keys("`x`!^Mn^M");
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
    assert!(h.rows()[8].starts_with("f.txt *"));
    h.keys("^T");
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
    let og = zilch_core::md_bindings::built_in("og-zilch").expect("og-zilch");
    let with_macro = |keys: &str| {
        let mut h = ten_rows(&text);
        let row = format!("| {{{{macro <F8> = {keys}}}}} | Test. |");
        let file = format!("{og}\n%mode control\n\n{row}\n");
        h.editor.load_markdown_bindings("test", &file);
        assert!(h.editor.binding_warnings().is_empty());
        // The window's bottom row, some way down the file, is marked.
        h.keys("20j`x`");
        assert!(h.rows()[7].contains("xline 21"), "{}", h.screen());
        h
    };
    let shows = |h: &Harness, line: &str| h.rows().iter().any(|r| r == line);
    // Searching, which leaves scrolling to the end of the event: far down
    // the file, a pause there, and back.
    for pause in ["", "2500h2500l", "^S"] {
        let mut h = with_macro(&format!("/9999^M{pause}\\\\xline^M"));
        let before = h.rows()[..8].to_vec();
        h.keys("<F8>");
        assert_eq!(h.message(), "", "both searches found something");
        let written = h.files["test.txt"].windows(5).any(|w| w == b"xline");
        assert_eq!(written, pause == "^S");
        let after = h.rows()[..8].to_vec();
        assert_eq!(after, before, "{pause}");
        assert_eq!(h.slices > 0, pause.starts_with('2'));
    }
    // Waiting for an answer, it shows where the cursor is.
    let mut h = with_macro("<C-End>/^@");
    h.keys("<F8>");
    assert!(shows(&h, "line 10000"), "{}", h.screen());
    // And when it's stopped.
    let mut h = with_macro("<C-End>9000h");
    h.key_now("<F8>");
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
        h.keys("20j`x`");
        assert!(h.rows()[7].contains("xline 21"), "{}", h.screen());
        h
    };
    let keys = "/150^M\\\\xline^M";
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
    h.keys_ahead("/150^M");
    assert!(h.rows().iter().any(|r| r == "line 150"), "{}", h.screen());

    h.files.insert("b.txt".into(), b"one\ntwo\n".to_vec());
    h.keys_ahead("wvb.txt^Mj`x`");
    assert_eq!(h.text(), "one\nxtwo\n");
}

/// Commands that make undo steps of their own, as moving a line or pasting
/// does, are in a macro's step too, with a count as well.
#[test]
fn a_macro_that_moves_lines_undoes_in_one_step() {
    let mut h = ten_rows("a\nb\nc\nd\n");
    h.keys("jj[`X`<A-Up>]");
    assert_eq!(h.text(), "a\nXc\nb\nd\n");
    h.keys("jjxm");
    assert_eq!(h.text(), "a\nXc\nXd\nb\n");
    h.keys("^Z");
    assert_eq!(h.text(), "a\nXc\nb\nd\n");
    h.keys("^Y");
    assert_eq!(h.text(), "a\nXc\nXd\nb\n");
    // A count, typed or in the macro: the line goes up twice.
    let mut h = ten_rows("a\nb\nc\nd\n");
    h.keys("jjj2<A-Up>");
    assert_eq!(h.text(), "a\nd\nb\nc\n");
    h.keys("^Z");
    assert_eq!(h.text(), "a\nb\nc\nd\n");
    let mut h = ten_rows("a\nb\nc\nd\n");
    h.keys("jjj[`Y`2<A-Up>]");
    assert_eq!(h.text(), "a\nYd\nb\nc\n");
    h.keys("jjxm");
    assert_eq!(h.text(), "a\nYc\nYd\nb\n");
    h.keys("^Z");
    assert_eq!(h.text(), "a\nYd\nb\nc\n");
}
