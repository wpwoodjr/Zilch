//! The mouse (new: the original had none). Plan section 3.8.

mod harness;

use harness::{Harness, numbered_lines};
use zilch_core::MouseKind::{Drag, Move, Press, Release, ScrollDown, ScrollUp};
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

/// A drag selects, which sets marks 1 and 2 (back-ported to `og-zilch`),
/// so `s` saves it; the marks stay when the selection ends.
#[test]
fn dragging_selects_and_sets_marks_1_and_2() {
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
    // Still selected when it's let go.
    assert!(
        h.editor.render().rows[1]
            .spans
            .iter()
            .any(|s| s.style == Style::Selected)
    );
    h.keys("s");
    assert_eq!(h.message(), "Saved 12 characters.");
    // Moving ends the selection; the marks stay.
    h.keys("j");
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
fn a_double_click_does_nothing_in_the_buffer_list_for_now() {
    let mut h = Harness::empty(80, 12);
    h.files.insert("a.txt".into(), b"apple\n".to_vec());
    h.files.insert("b.txt".into(), b"banana\n".to_vec());
    h.open("a.txt");
    h.keys("wib.txt^M^Zwvb.txt^Mwo");
    h.keys("wl");
    let row = h.rows().iter().position(|r| r.contains("b.txt")).unwrap() as u16;
    h.click(row, 3);
    h.click(row, 3);
    // It was Return there, before the mouse's events were bindings; what
    // it does in the buffer list is to be decided.
    assert!(h.screen().contains("Buffer list"));
    h.keys("^M");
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

/// New: moving to another window sends `<LeaveWindow>` and `<EnterWindow>`;
/// og-zilch binds the first in insert and overstrike modes to go back to
/// control mode, as the original had you do before changing windows.
#[test]
fn a_click_in_another_window_leaves_insert_mode() {
    let mut h = Harness::new(40, 12, &numbered_lines(20));
    h.keys("wh`");
    assert!(h.rows()[10].starts_with("<I> "), "{:?}", h.rows()[10]);
    h.click(2, 0);
    h.keys("j");
    // Control mode: j moved down rather than being typed.
    assert_eq!(h.cursor(), (0, 3));
    assert_eq!(h.text(), numbered_lines(20));
    // Back in the window left, control mode too.
    h.click(7, 0);
    h.keys("j");
    assert_eq!(h.text(), numbered_lines(20));
}

/// New: each buffer keeps its own mode. Without a `<LeaveWindow>` binding,
/// a buffer left in insert mode is in insert mode when shown again; and
/// `<EnterWindow>` runs on arriving.
#[test]
fn each_buffer_keeps_its_mode() {
    let og = zilch_core::md_bindings::built_in("og-zilch").expect("og-zilch");
    let mine = og
        .replace(
            "| {{exit_insert_mode_without_popping_mappings <LeaveWindow>",
            "| {{redraw <F20>",
        )
        .replace("| {{set_mark1 < ,}}", "| {{set_mark1 < , <EnterWindow>}}");
    let mut h = Harness::new(40, 12, "aaa\n");
    h.editor.load_markdown_bindings("mine", &mine);
    assert!(
        h.editor.binding_warnings().is_empty(),
        "{:?}",
        h.editor.binding_warnings()
    );
    // A second buffer below; type in the first.
    h.keys("wh");
    h.keys("wxother^M");
    h.click(0, 0);
    h.keys("`x");
    // To the other buffer: control mode there, and <EnterWindow> set mark 1.
    h.click(7, 0);
    assert!(h.message().contains("Mark 1"), "{}", h.message());
    h.keys("j");
    // Back: still in insert mode, so j is typed.
    h.click(0, 1);
    h.keys("j`");
    assert_eq!(h.text(), "xjaaa\n");
}

/// New: the mouse's events are keys a bindings file binds, with the area,
/// the button, the number of clicks and modifiers in the name.
#[test]
fn mouse_events_are_keys() {
    use zilch_core::{Button, Mods, Mouse};
    let source = "\
%mode control
| {{move_to_pointer <Click>}} | |
| {{set_mark1 <DoubleClick>}} | |
| {{set_mark2 <TripleClick>}} | |
| {{redraw <S-Click> <RightClick> <MiddleClick> <ModeLineClick> <MessageLineClick>}} | |
| {{enter_insert_mode i}} | |
%mode insert
| {{in_self_insert a-z}} | |
| {{mode_0 ^[}} | |
%mode running
| {{interrupt ^C}} | |
%mode prompt
| {{exit_prompt_mode ^M}} | |
";
    let mut h = Harness::new(40, 10, "one two\n");
    h.editor.load_markdown_bindings("mine", source);
    assert!(
        h.editor.binding_warnings().is_empty(),
        "{:?}",
        h.editor.binding_warnings()
    );
    let press = |button, mods: u8, row, col| Mouse {
        kind: Press,
        button,
        mods: Mods(mods),
        row,
        col,
    };
    // One, two and three presses in the same place.
    h.mouse(Press, 0, 4);
    assert_eq!(h.cursor(), (4, 0));
    h.mouse(Press, 0, 4);
    assert_eq!(h.message(), "Mark 1 set.");
    h.mouse(Press, 0, 4);
    assert_eq!(h.message(), "Mark 2 set.");
    // Other buttons, modifiers and places.
    for m in [
        press(Button::Left, Mods::SHIFT, 0, 1),
        press(Button::Right, 0, 0, 2),
        press(Button::Middle, 0, 0, 3),
        press(Button::Left, 0, 8, 0),
        press(Button::Left, 0, 9, 0),
    ] {
        let before = h.redraws;
        h.mouse_event(m);
        assert_eq!(h.redraws, before + 1, "{m:?}");
    }
    assert_eq!(h.cursor(), (4, 0));
    // Insert mode binds no mouse events: a click does nothing there.
    h.keys("i");
    h.mouse(Press, 0, 0);
    h.keys("x^[");
    assert_eq!(h.text(), "one xtwo\n");
    assert!(!h.message().contains("isn't bound"), "{}", h.message());
}

/// The mouse's commands use where the event happened, so they're only for
/// its events (and the paste commands for `<Paste>`).
#[test]
fn mouse_commands_need_mouse_events() {
    let mut h = Harness::new(40, 10, "");
    h.editor.load_markdown_bindings(
        "mine",
        "%mode control\n| {{move_to_pointer m <Click>}} | |\n| {{paste ^V}} | |\n\
         %mode running\n{{interrupt ^C}}\n%mode prompt\n| {{exit_prompt_mode ^M}} | |\n",
    );
    assert_eq!(
        h.editor.binding_warnings().join("\n"),
        "mine:2: move_to_pointer is only for the mouse's events (`<Click>`), not `m`\n\
         mine:3: paste is only for a paste (`<Paste>`), not `^V`"
    );
}

/// Dragging past the window scrolls it only through `select_to_pointer`, at
/// a steady pace while the button is held (`<Drag>` comes again on a timer),
/// faster the further beyond; back inside, it stops. With `<Drag>` unbound,
/// nothing scrolls.
#[test]
fn dragging_past_the_window_scrolls_only_if_bound() {
    let og = zilch_core::md_bindings::built_in("og-zilch").expect("og-zilch");
    let mut h = Harness::new(40, 12, &numbered_lines(40));
    let top = |h: &Harness| h.rows()[0].trim_end().to_string();
    // Two windows: rows 0-4 and 6-9, mode lines 5 and 10; 11 is the
    // message line.
    h.keys("wh");
    let first = top(&h);
    assert!(h.rows()[5].contains("test.txt"), "{:?}", h.rows());
    // In the top window, two rows beyond its bottom (in the other window).
    h.mouse(Press, 2, 0);
    h.mouse(Drag, 6, 0);
    let scrolled = top;
    let one = scrolled(&h);
    assert_ne!(one, first);
    // Held still: again after the repeat, at most every 33 ms.
    h.tick(20);
    assert_eq!(scrolled(&h), one);
    h.tick(60);
    let two = scrolled(&h);
    assert_ne!(two, one);
    // Moving up, but still below the window: still down, more slowly.
    h.mouse(Drag, 5, 0);
    h.tick(100);
    assert_eq!(scrolled(&h), two);
    h.tick(160);
    let three = scrolled(&h);
    assert_ne!(three, two);
    // Back inside: it stops.
    h.mouse(Drag, 2, 0);
    h.tick(400);
    h.tick(800);
    assert_eq!(scrolled(&h), three);
    // On the window's top row it scrolls up: nothing is above the top
    // window.
    h.mouse(Drag, 0, 0);
    assert_eq!(scrolled(&h), two);
    h.tick(900);
    assert_eq!(scrolled(&h), one);
    h.mouse(Release, 0, 0);
    assert_eq!(h.editor.next_wakeup(), None);
    let mine = og.replace("{{select_to_pointer <Drag> <S-Click> <S-Drag>}}", "");
    let mut h = Harness::new(40, 10, &numbered_lines(30));
    h.editor.load_markdown_bindings("mine", &mine);
    let before = h.rows()[0].clone();
    h.mouse(Press, 3, 0);
    h.mouse(Drag, 9, 0);
    h.mouse(Drag, 9, 0);
    assert_eq!(h.rows()[0], before);
}

/// A terminal may not report letting go beyond its edge; the next move with
/// no button held ends the drag where it last was.
#[test]
fn a_move_after_a_lost_release_ends_the_drag() {
    let mut h = Harness::new(40, 10, &numbered_lines(30));
    h.mouse(Press, 3, 0);
    h.mouse(Drag, 7, 2);
    h.mouse(Drag, 9, 2);
    // Let go off the screen: nothing comes. The pointer comes back in.
    h.mouse(Move, 2, 5);
    assert_eq!(h.editor.next_wakeup(), None);
    let top = h.rows()[0].clone();
    h.tick(1000);
    assert_eq!(h.rows()[0], top, "no more scrolling");
    // Moving with nothing held does nothing.
    h.mouse(Move, 4, 1);
    assert_eq!(h.rows()[0], top);
}

/// Not from the screen's last row, where terminals report a pointer below
/// the screen and may not report letting go: the bottom window scrolls from
/// its own last row and its mode line.
#[test]
fn dragging_onto_the_screens_last_row_doesnt_scroll() {
    let mut h = Harness::new(40, 10, &numbered_lines(30));
    let before = h.rows()[0].clone();
    // Rows 0-7 are the window, 8 its mode line, 9 the message line.
    h.mouse(Press, 3, 0);
    h.mouse(Drag, 9, 0);
    h.tick(1000);
    assert_eq!(h.rows()[0], before);
    assert_eq!(h.cursor().1, 7, "on the window's bottom row");
    h.mouse(Drag, 8, 0);
    assert_ne!(h.rows()[0], before, "the mode line scrolls");
    h.mouse(Release, 8, 0);
}

/// A click on a window's mode line makes it current without moving its
/// cursor, so a selection in it stays; a click in its text would end it.
#[test]
fn clicking_a_mode_line_switches_to_its_window() {
    let mut h = Harness::new(40, 12, "one two three\nfour\n");
    h.keys("wh<S-Right><S-Right>");
    let (col, row) = h.cursor();
    let rows = h.rows();
    // The mode lines; the selection's window is the one whose mode line is
    // the first below the cursor, and the other window's text is clicked.
    let mode_lines: Vec<usize> = (0..rows.len())
        .filter(|&r| {
            h.editor.render().rows[r]
                .spans
                .iter()
                .any(|s| s.style == Style::ModeLine)
        })
        .collect();
    let own_mode_line = *mode_lines.iter().find(|&&r| r > row as usize).unwrap();
    let other_text = if own_mode_line == mode_lines[0] {
        own_mode_line + 1
    } else {
        0
    };
    h.click(other_text as u16, 0);
    assert_ne!(h.cursor(), (col, row));
    h.click(own_mode_line as u16, 5);
    assert_eq!(h.cursor(), (col, row));
    h.keys("<S-Right>");
    h.keys("s");
    assert_eq!(h.message(), "Saved 3 characters.");
}
