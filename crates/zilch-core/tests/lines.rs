//! Moving and commenting lines, going to one by number, and selecting all
//! (new).

mod harness;

use harness::{Harness, numbered_lines};

fn open(path: &str, text: &str) -> Harness {
    let mut h = Harness::empty(40, 10);
    h.files.insert(path.into(), text.as_bytes().to_vec());
    h.open(path);
    h
}

/// What's selected, as copying it has it.
fn copied(h: &mut Harness) -> String {
    h.keys("^C");
    h.editor.buffer_text("Save").expect("Save")
}

#[test]
fn select_all_takes_the_whole_file_without_moving() {
    let text = numbered_lines(50);
    let mut h = open("a.txt", &text);
    h.keys("mjmj");
    let (cursor, screen) = (h.cursor(), h.screen());
    h.keys("^A");
    assert_eq!((h.cursor(), h.screen()), (cursor, screen));
    assert_eq!(copied(&mut h), text);
    // Typing replaces it, and undo brings it back.
    h.keys("`x<Esc>");
    assert_eq!(h.text(), "x");
    h.keys("^Z");
    assert_eq!(h.text(), text);
    // Readonly mode too.
    h.keys("fr^A");
    assert_eq!(copied(&mut h), text);
}

#[test]
fn goto_line_counts_from_one_and_stops_at_the_last() {
    let mut h = open("a.txt", &numbered_lines(50));
    let at = |h: &Harness| {
        let c = h.cursor();
        (c.0, h.rows()[c.1 as usize].trim().to_string())
    };
    let line = |n: usize| numbered_lines(50).lines().nth(n - 1).unwrap().to_string();
    h.keys("<Right><Right>^G37^M");
    assert_eq!(at(&h), (0, line(37)));
    h.keys("^G1^M");
    assert_eq!(at(&h), (0, line(1)));
    h.keys("^G999^M");
    assert_eq!(at(&h).1, "");
    h.keys("mk");
    assert_eq!(at(&h), (0, line(50)));
    for (answer, message) in [
        ("", "Aborted."),
        ("0", "\"0\" isn't a line number."),
        ("x", "\"x\" isn't a line number."),
    ] {
        h.keys(&format!("^G{answer}^M"));
        assert_eq!(h.message(), message);
        assert_eq!(at(&h), (0, line(50)));
    }
}

#[test]
fn lines_move_with_alt_and_shift() {
    let mut h = open("a.txt", "one\ntwo\nthree\n");
    // In control and insert modes.
    for enter in ["", "<Esc>"] {
        h.keys(&format!("{enter}<A-S-Down>"));
        assert_eq!(h.text(), "two\none\nthree\n", "{enter}");
        h.keys("<A-S-Up>");
        assert_eq!(h.text(), "one\ntwo\nthree\n", "{enter}");
        h.keys(enter);
    }
}

#[test]
fn lines_move_with_the_cursor_and_undo_puts_them_back() {
    let mut h = open("a.txt", "one\ntwo\nthree\n");
    h.keys("<Right><Right><A-Down>");
    assert_eq!((h.text(), h.cursor()), ("two\none\nthree\n".into(), (2, 1)));
    h.keys("<A-Down>");
    assert_eq!((h.text(), h.cursor()), ("two\nthree\none\n".into(), (2, 2)));
    // Not past the end, so the file keeps its last line break.
    h.keys("<A-Down>");
    assert_eq!((h.text(), h.cursor()), ("two\nthree\none\n".into(), (2, 2)));
    h.keys("^Z");
    assert_eq!(h.text(), "two\none\nthree\n");
    h.keys("^Z");
    assert_eq!(h.text(), "one\ntwo\nthree\n");
    h.keys("<A-Up>");
    assert_eq!(h.text(), "one\ntwo\nthree\n");
    // A count.
    h.keys("2<A-Down>");
    assert_eq!(h.text(), "two\nthree\none\n");
    h.keys("2<A-Up>");
    assert_eq!(h.text(), "one\ntwo\nthree\n");
}

#[test]
fn lines_move_past_a_last_line_with_no_line_break() {
    let mut h = open("a.txt", "one\ntwo\nthree");
    h.keys("mj<Right><A-Down>");
    assert_eq!((h.text(), h.cursor()), ("one\nthree\ntwo".into(), (1, 2)));
    h.keys("<A-Up><A-Up>");
    assert_eq!((h.text(), h.cursor()), ("two\none\nthree".into(), (1, 0)));
}

#[test]
fn selected_lines_move_together_and_stay_selected() {
    let mut h = open("a.txt", "a\nbb\ncc\nd\n");
    // From inside "bb" to inside "cc".
    h.keys("mj<Right><S-Down>");
    assert_eq!(copied(&mut h), "b\nc");
    h.keys("<A-Down>");
    assert_eq!(h.text(), "a\nd\nbb\ncc\n");
    assert_eq!(copied(&mut h), "b\nc");
    h.keys("<A-Up><A-Up>");
    assert_eq!(h.text(), "bb\ncc\na\nd\n");
    assert_eq!(copied(&mut h), "b\nc");
    h.keys("^Z^Z^Z");
    assert_eq!(h.text(), "a\nbb\ncc\nd\n");
    assert_eq!(copied(&mut h), "b\nc", "undo selects it again");
    // Ending at a line's start leaves that line alone.
    let mut h = open("a.txt", "a\nb\nc\n");
    h.keys("<S-Down><A-Down>");
    assert_eq!(h.text(), "b\na\nc\n");
    assert_eq!(copied(&mut h), "a\n");
}

/// Redoing a command that kept the selection selects it again, where the
/// command left it, as undoing it does where it was.
#[test]
fn redo_selects_what_the_command_kept_selected() {
    let text = "a\nBb\ncc\nd\n";
    for key in ["<A-Down>", "<A-Up>", "<Esc>^I", "<A-/>", "<C-A-b>m\\^"] {
        let mut h = open("a.rs", text);
        h.keys("<C-Home><Down><S-Down><S-Right>");
        assert_eq!(copied(&mut h), "Bb\nc");
        h.keys(key);
        let (after, kept, cursor) = (h.text(), copied(&mut h), h.cursor());
        assert_ne!(after, text, "{key}");
        for _ in 0..2 {
            h.keys("^Z");
            assert_eq!(h.text(), text, "{key}");
            assert_eq!(copied(&mut h), "Bb\nc", "{key}");
            h.keys("^Y");
            assert_eq!(h.text(), after, "{key}");
            assert_eq!(
                (copied(&mut h), h.cursor()),
                (kept.clone(), cursor),
                "{key}"
            );
        }
    }
    // With nothing selected, nothing is.
    let mut h = open("a.txt", text);
    h.keys("<Down><A-Down>^Z^Y");
    assert_eq!(copied(&mut h), "Bb\n");
}

#[test]
fn toggle_comment_lines_up_with_the_least_indented() {
    let text = "fn f() {\n    if x {\n\n        y();\n    }\n}\n";
    let mut h = open("a.rs", text);
    h.keys("mj<S-Down><S-Down><S-Down><S-Down><A-/>");
    let commented = "fn f() {\n    // if x {\n\n    //     y();\n    // }\n}\n";
    assert_eq!(h.text(), commented);
    h.keys("<A-/>");
    assert_eq!(h.text(), text);
    h.keys("^Z");
    assert_eq!(h.text(), commented);
    h.keys("^Z");
    assert_eq!(h.text(), text);
    // One line with nothing selected: the cursor stays with its text.
    h.keys("<C-Home>mj");
    h.keys("<Home><Right><A-/>");
    assert_eq!(h.text().lines().nth(1), Some("    // if x {"));
    assert_eq!(h.cursor(), (8, 1));
    h.keys("<A-/>");
    assert_eq!((h.text().as_str(), h.cursor()), (text, (5, 1)));
    // Only some are comments: the rest become them too.
    let mut h = open("a.py", "# a\nb\n");
    h.keys("<S-Down><S-Down><A-/>");
    assert_eq!(h.text(), "# # a\n# b\n");
}

#[test]
fn toggle_comment_with_a_closing_a_blank_line_and_none() {
    let mut h = open("a.md", "- some text\n\nlast");
    h.keys("<A-/>");
    assert_eq!(h.text(), "<!-- - some text -->\n\nlast");
    h.keys("<A-/>");
    assert_eq!(h.text(), "- some text\n\nlast");
    // A blank line, on its own: ready for typing in.
    h.keys("mj<A-/>`x<Esc>");
    assert_eq!(h.text(), "- some text\n<!-- x -->\nlast");
    h.keys("^Z<A-/>");
    assert_eq!(h.text(), "- some text\n\nlast");
    h.keys("mj<A-/><A-/>");
    assert_eq!(h.text(), "- some text\n\nlast");
    let mut h = open("a.txt", "a\n");
    h.keys("<A-/>");
    assert_eq!(h.text(), "a\n");
    assert_eq!(h.message(), "No comments are set for Text.");
}

/// Readonly mode doesn't bind the ones that change the text; a file that
/// does is told why they don't work.
#[test]
fn readonly_mode_refuses_before_changing_anything() {
    let mut h = open("a.rs", "a\nb\n");
    h.editor.load_markdown_bindings(
        "test",
        "%mode control\n{{enter_readonly_mode x}}\n%mode readonly\n\
         {{move_lines_down d}} {{toggle_comment c}} {{cut k}}\n",
    );
    h.keys("x");
    for key in ["d", "c", "k"] {
        h.keys(key);
        assert_eq!(h.text(), "a\nb\n");
        assert_eq!(h.message(), "The text can't be changed in readonly mode.");
    }
}

/// Ctrl+Up and Ctrl+Down, in every mode with text.
#[test]
fn ctrl_up_and_down_scroll_a_line() {
    for mode in ["", "<Esc>", "fr"] {
        let mut h = Harness::new(40, 10, &numbered_lines(50));
        let first = |h: &Harness| {
            let rows = h.rows();
            let row = rows.iter().find(|r| !r.trim().is_empty());
            row.expect("a row with text").trim().to_string()
        };
        let line = |n: usize| numbered_lines(50).lines().nth(n).unwrap().to_string();
        h.keys(&format!("<Down><Down><Down>{mode}"));
        h.keys("<C-Down><C-Down>");
        assert_eq!(first(&h), line(2), "{mode}");
        // The cursor stays on its line while that's in the window.
        assert_eq!(h.cursor(), (0, 1), "{mode}");
        h.keys("<C-Down><C-Down>");
        assert_eq!((first(&h), h.cursor()), (line(4), (0, 0)), "{mode}");
        h.keys("<C-Up>");
        assert_eq!((first(&h), h.cursor()), (line(3), (0, 1)), "{mode}");
        assert_eq!(h.text(), numbered_lines(50));
    }
}

#[test]
fn the_alt_keys_work_while_typing_too() {
    for mode in ["", "<Esc>"] {
        let mut h = Harness::empty(40, 10);
        h.files.insert("a.rs".into(), b"a\nb\n".to_vec());
        h.open("a.rs");
        h.keys(&format!("{mode}^A<A-/>"));
        assert_eq!(h.text(), "// a\n// b\n", "{mode}");
        h.keys("<C-/>");
        assert_eq!(h.text(), "a\nb\n", "{mode}");
        h.keys("^G1^M<A-Down>");
        assert_eq!(h.text(), "b\na\n", "{mode}");
        h.keys("<A-Up><A-Down><A-Up>");
        assert_eq!(h.text(), "a\nb\n", "{mode}");
    }
}
