//! The mouse (new: the original had none). Plan section 3.8.

mod harness;

use harness::{Harness, numbered_lines};
use zilch_core::MouseKind::{Drag, Press, Release, ScrollDown, ScrollUp};
use zilch_core::Style;

#[test]
fn a_click_moves_the_cursor() {
    let mut h = Harness::new(40, 10, "apple pie\n\tbanana\ncherry\n");
    h.click(0, 6);
    assert_eq!(h.cursor(), (6, 0));
    // In a tab's columns: the tab.
    h.click(1, 3);
    assert_eq!(h.cursor(), (0, 1));
    h.click(1, 9);
    assert_eq!(h.cursor(), (9, 1));
    // Past the end of a line: its end; below the text: the end.
    h.click(2, 30);
    assert_eq!(h.cursor(), (6, 2));
    h.click(6, 5);
    assert_eq!(h.cursor(), (0, 3));
    // The message line does nothing.
    h.click(9, 0);
    assert_eq!(h.cursor(), (0, 3));
}

#[test]
fn a_click_chooses_the_window() {
    let mut h = Harness::new(40, 12, &numbered_lines(20));
    h.keys("wh");
    // Two windows of 5 lines; the new one, below, is current.
    assert_eq!(h.cursor().1, 6);
    h.click(2, 1);
    assert_eq!(h.cursor(), (1, 2));
    // The top window is current: j moves its cursor.
    h.keys("j");
    assert_eq!(h.cursor(), (0, 3));
}

#[test]
fn a_click_in_insert_mode_stays_in_insert_mode() {
    let mut h = Harness::new(40, 10, "hello world\nnext\n");
    h.keys("`");
    // Insert mode shows the rest of the cursor's line on the row below:
    // row 1 is "hello world", row 2 "next".
    h.click(2, 2);
    h.keys("X");
    assert_eq!(h.text(), "hello world\nneXxt\n");
    // Now the split is on the second line, and row 0 is "hello world".
    h.click(0, 2);
    h.keys("Y");
    assert_eq!(h.text(), "heYllo world\nneXxt\n");
}

#[test]
fn dragging_sets_marks_1_and_2() {
    let mut h = Harness::new(40, 10, "one two three\nfour\n");
    h.mouse(Press, 0, 4);
    h.mouse(Drag, 0, 6);
    // Highlighted while the button is down.
    let frame = h.editor.render();
    let selected: String = frame.rows[0]
        .spans
        .iter()
        .filter(|s| s.style == Style::Selected)
        .map(|s| s.text.as_str())
        .collect();
    assert_eq!(selected, "tw");
    h.mouse(Drag, 1, 2);
    h.mouse(Release, 1, 2);
    assert_eq!(h.message(), "Marks 1 and 2 set.");
    assert!(
        h.editor.render().rows[0]
            .spans
            .iter()
            .all(|s| s.style != Style::Selected)
    );
    h.keys("s");
    assert_eq!(h.message(), "Saved 12 characters.");
    // Backwards works too.
    h.mouse(Press, 1, 3);
    h.mouse(Release, 0, 8);
    h.keys("s");
    assert_eq!(h.message(), "Saved 9 characters.");
}

#[test]
fn a_click_leaves_the_marks_alone() {
    let mut h = Harness::new(40, 10, "one two three\n");
    h.keys(",");
    h.click(0, 8);
    h.keys("s");
    assert_eq!(h.message(), "Both marks must be set!");
}

#[test]
fn the_wheel_scrolls_the_window_under_the_pointer() {
    let mut h = Harness::new(40, 12, &numbered_lines(40));
    h.keys("wh");
    // The top window (rows 0-4) isn't current.
    h.mouse(ScrollDown, 1, 0);
    assert_eq!(h.rows()[0].trim_end(), "line 4");
    assert_eq!(h.cursor().1, 6);
    h.mouse(ScrollDown, 1, 0);
    h.mouse(ScrollUp, 1, 0);
    assert_eq!(h.rows()[0].trim_end(), "line 4");
    // In the current window the cursor stays on screen.
    h.mouse(ScrollDown, 7, 0);
    h.mouse(ScrollDown, 7, 0);
    let row = h.cursor().1;
    assert!((6..11).contains(&row), "{row}");
}

#[test]
fn dragging_a_mode_line_resizes_windows() {
    let mut h = Harness::new(40, 12, &numbered_lines(40));
    h.keys("wh");
    // Mode lines at rows 5 and 10.
    h.mouse(Press, 5, 3);
    h.mouse(Drag, 7, 3);
    h.mouse(Release, 7, 3);
    let modes: Vec<usize> = h
        .rows()
        .iter()
        .enumerate()
        .filter(|(_, r)| r.contains("UTF-8"))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(modes, [7, 10]);
    // Never below one line, or a minimum set with w#.
    h.mouse(Press, 7, 3);
    h.mouse(Drag, 10, 3);
    h.mouse(Release, 10, 3);
    let modes: Vec<usize> = h
        .rows()
        .iter()
        .enumerate()
        .filter(|(_, r)| r.contains("UTF-8"))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(modes, [8, 10]);
}

#[test]
fn a_double_click_leaves_the_buffer_list() {
    let mut h = Harness::empty(80, 12);
    h.files.insert("a.txt".into(), b"apple\n".to_vec());
    h.files.insert("b.txt".into(), b"banana\n".to_vec());
    h.open("a.txt");
    h.keys("wib.txt^M^Zwvb.txt^Mwo");
    h.keys("wl");
    let row = h.rows().iter().position(|r| r.contains("b.txt")).unwrap() as u16;
    h.click(row, 3);
    h.click(row, 3);
    // Return, as in the original: back to the windows as they were (it
    // doesn't pick the buffer clicked on).
    assert!(!h.screen().contains("Buffer list"));
    assert!(h.text().starts_with("banana"), "{}", h.text());
}

#[test]
fn the_mouse_waits_at_prompts() {
    let mut h = Harness::new(40, 10, "one\ntwo\n");
    h.keys("/");
    h.click(1, 1);
    h.keys("^G");
    assert_eq!(h.cursor(), (0, 0));
}
