//! Selection (new; the original had marks and `Save`). Bound in the
//! `default` set only.

mod harness;

use harness::{Harness, numbered_lines};
use zilch_core::Style;

fn with_default(text: &str) -> Harness {
    let mut h = Harness::new(40, 10, text);
    let source = zilch_core::md_bindings::built_in("default").expect("default");
    h.editor.load_markdown_bindings("default", source);
    h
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
    h.keys("<Up>llll<S-Down>");
    assert_eq!(selected(&h), "two three|four");
    // A repeat count extends it through every repeat.
    h.keys("<C-S-End>");
    assert_eq!(selected(&h), "two three|four");
    h.keys("<C-S-Home>");
    assert_eq!(selected(&h), "one ");
    h.keys("t2<S-Right>");
    assert_eq!(selected(&h), "on");
}

#[test]
fn moving_without_shift_ends_it_and_left_and_right_go_to_its_ends() {
    let mut h = with_default("one two three\nfour\n");
    h.keys("llll<S-Right><S-Right><S-Right>");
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
    h.keys("^J^J^J");
    assert_eq!(selected(&h), "");
    h.keys("^K^K^K");
    assert_eq!(selected(&h), "line 1");
    h.keys("<S-Down>");
    assert_eq!(selected(&h), "line 1|line 2");
    // Insert mode keeps it; typing ends it (for now; replacing it comes
    // later).
    h.keys("`");
    assert_eq!(selected(&h), "line 1|line 2");
    h.keys("Z");
    assert_eq!(selected(&h), "");
    assert!(h.text().starts_with("line 1\nline 2\nZline 3\n"));
}

#[test]
fn a_click_ends_it_and_each_window_has_its_own() {
    let mut h = with_default(&numbered_lines(30));
    h.keys("<S-Right><S-Right>");
    h.click(2, 0);
    assert_eq!(selected(&h), "");
    // Two windows on one buffer: rows 0-3 and 5-7. The lower one is
    // current; a click in the upper one leaves its selection.
    h.keys("wh");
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

/// `default`'s Home goes to the line's text first, then its start; Ctrl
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
    h.keys("`<Down><End><S-Home>");
    assert_eq!(selected(&h), "two three");
}
