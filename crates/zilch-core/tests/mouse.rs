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
    h.keys("xj");
    assert_eq!(h.cursor(), (0, 3));
}

#[test]
fn a_click_in_insert_mode_stays_in_insert_mode() {
    let mut h = Harness::new(40, 10, "hello world\nnext\n");
    // The original's insert mode, which splits the line.
    h.bind_markdown(
        "%define 1 insert write indicator=I insert=split exit=control cursor=blinking-bar menu\n",
    );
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

/// A drag selects, which sets marks 1 and 2, so selecting between them
/// gets it back; the marks stay when the selection ends.
#[test]
fn dragging_selects_and_sets_marks_1_and_2() {
    let mut h = Harness::new(40, 10, "one two three\nfour\n");
    // How much is between the marks, copied.
    let marked = |h: &mut Harness| {
        h.keys("<A-z>bkm^C");
        let saved = h.editor.buffer_text("Save").unwrap_or_default();
        saved.chars().count()
    };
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
    assert_eq!(marked(&mut h), 12);
    // Moving ends the selection; the marks stay.
    h.keys("xj");
    assert!(
        h.editor.render().rows[0]
            .spans
            .iter()
            .all(|s| s.style != Style::Selected)
    );
    assert_eq!(marked(&mut h), 12);
    // Backwards works too.
    h.mouse(Press, 1, 3);
    h.mouse(Release, 0, 8);
    assert_eq!(marked(&mut h), 9);
}

#[test]
fn a_click_leaves_the_marks_alone() {
    let mut h = Harness::new(40, 10, "one two three\n");
    h.keys("<A-z>bk1");
    h.click(0, 8);
    h.keys("<A-z>bkm");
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

/// New: a phone's terminal, scrolled by touch, says every scroll is at the
/// top left: there the current window scrolls, not the top one.
#[test]
fn a_wheel_at_the_top_left_scrolls_the_current_window() {
    let mut h = Harness::new(40, 12, &numbered_lines(40));
    h.keys("wh");
    // The bottom window (rows 6-10) is current.
    h.mouse(ScrollDown, 0, 0);
    assert_eq!(h.rows()[0].trim_end(), "line 1");
    assert_eq!(h.rows()[6].trim_end(), "line 4");
    // Anywhere else, the window under the pointer, as before.
    h.tick(500);
    h.mouse(ScrollDown, 0, 1);
    assert_eq!(h.rows()[0].trim_end(), "line 4");
    // A tap in the top window makes it current: then it's the one.
    h.tick(1000);
    h.click(2, 3);
    h.mouse(ScrollDown, 0, 0);
    assert_eq!(h.rows()[0].trim_end(), "line 7");
    assert_eq!(h.rows()[6].trim_end(), "line 4");
}

/// New: a touch screen says each scroll is where the finger is now, so a
/// swipe goes on scrolling the window it began in, even over another.
#[test]
fn a_swipe_scrolls_the_window_it_began_in() {
    let mut h = Harness::new(40, 12, &numbered_lines(40));
    h.keys("wh");
    // Windows at rows 0-4 and 6-10: down from the bottom one into the top.
    for (ms, row) in [(0, 8), (100, 6), (200, 3), (300, 2)] {
        h.tick(ms);
        h.mouse(ScrollUp, row, 5);
    }
    h.tick(400);
    h.mouse(ScrollDown, 2, 5);
    assert_eq!(h.rows()[0].trim_end(), "line 1", "the top one didn't move");
    assert_ne!(h.rows()[6].trim_end(), "line 1");
    // A pause, and the next is wherever it is.
    h.tick(1000);
    h.mouse(ScrollDown, 2, 5);
    assert_eq!(h.rows()[0].trim_end(), "line 4");
}

#[test]
fn dragging_a_mode_line_resizes_windows() {
    let mut h = Harness::new(40, 12, &numbered_lines(40));
    h.keys("wh");
    // Mode lines at rows 5 and 10, pressed past the name.
    h.mouse(Press, 5, 19);
    h.mouse(Drag, 7, 19);
    h.mouse(Release, 7, 19);
    let modes = h.mode_line_rows();
    assert_eq!(modes, [7, 10]);
    // The bottom one to one line, as it's current, which dragging another's
    // mode line doesn't change; else to nothing but its mode line.
    for (keys, bars) in [("", [8, 10]), ("<A-z>wp", [9, 10])] {
        h.keys(keys);
        let row = h.mode_line_rows()[0] as u16;
        h.tick(row as u64 * 1000);
        drag_bar(&mut h, row, 10);
        assert_eq!(h.mode_line_rows(), bars);
    }
}

/// New: a double-click on a buffer in the buffer list opens it, as Return
/// does.
#[test]
fn a_double_click_opens_a_buffer_from_the_list() {
    let mut h = Harness::empty(80, 12);
    h.files.insert("a.txt".into(), b"apple\n".to_vec());
    h.files.insert("b.txt".into(), b"banana\n".to_vec());
    h.open("a.txt");
    h.keys("wcb.txt^M^P");
    let row = h.rows().iter().position(|r| r.contains("a.txt")).unwrap() as u16;
    h.click(row, 3);
    assert!(h.screen().contains("Buffer list"), "a click only moves");
    h.click(row, 3);
    assert!(!h.screen().contains("Buffer list"));
    assert_eq!(h.text(), "apple\n");
    assert_eq!(h.rows()[0], "banana", "in a new window below");
    // Not on a buffer: said, and the list stays.
    h.keys("^P");
    h.click(0, 3);
    h.click(0, 3);
    assert_eq!(h.message(), "There's no buffer on this line.");
    assert!(h.screen().contains("Buffer list"));
}

/// A click in the text cancels a question, as Esc does, then does what it
/// does; one on the question's row leaves it.
#[test]
fn a_click_cancels_a_prompt() {
    let mut h = Harness::new(40, 10, "one\ntwo\n");
    h.keys("^G1");
    h.click(9, 1);
    assert_eq!(h.rows()[9].trim_end(), "Line number? 1");
    h.click(1, 1);
    assert_eq!(h.cursor(), (1, 1));
    h.keys("xj");
    assert_eq!(h.cursor(), (0, 2));
}

/// New: moving to another window sends `<LeaveWindow>` and `<EnterWindow>`;
/// The original bound the first in insert and overstrike modes to go back to
/// control mode, as the original had you do before changing windows.
#[test]
fn a_click_in_another_window_leaves_insert_mode() {
    let mut h = Harness::new(40, 12, &numbered_lines(20));
    h.bind_markdown("%mode insert\n{{exit_insert_mode_without_popping_mappings <LeaveWindow>}}\n");
    h.keys("wh`");
    assert!(h.rows()[10].starts_with("<I> "), "{:?}", h.rows()[10]);
    h.click(2, 0);
    h.keys("xj");
    // Control mode: mj moved down rather than being typed.
    assert_eq!(h.cursor(), (0, 3));
    assert_eq!(h.text(), numbered_lines(20));
    // Back in the window left, control mode too.
    h.click(7, 0);
    h.keys("xj");
    assert_eq!(h.text(), numbered_lines(20));
}

/// New: each buffer keeps its own mode. Without a `<LeaveWindow>` binding,
/// a buffer left in insert mode is in insert mode when shown again; and
/// `<EnterWindow>` runs on arriving.
#[test]
fn each_buffer_keeps_its_mode() {
    let mut h = Harness::new(40, 12, "aaa\n");
    h.bind_markdown("%mode control\n{{set_mark1 <EnterWindow>}}\n");
    // A second buffer below; type in the first.
    h.keys("wh");
    h.keys("wxother^M");
    h.click(0, 0);
    h.keys("`x");
    // To the other buffer: control mode there, and <EnterWindow> set mark 1.
    h.click(7, 0);
    assert!(h.message().contains("Mark 1"), "{}", h.message());
    h.keys("xj");
    // Back: still in insert mode, so j is typed.
    h.click(0, 1);
    h.keys("j<Esc>");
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
    let mine = harness::SET.replace(
        "| {{select_to_pointer <Drag> <S-Click> <S-Drag> <A-Click> <A-Drag>}} | |\n",
        "",
    );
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
                .any(|s| matches!(s.style, Style::ModeLine | Style::OtherModeLine))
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
    // Past the name, which has a menu.
    h.click(own_mode_line as u16, 19);
    assert_eq!(h.cursor(), (col, row));
    h.keys("<S-Right>^C");
    assert_eq!(h.editor.buffer_text("Save").as_deref(), Some("one"));
}

/// New: on a mode line, a double-click fits its window to the file, as `wf`
/// does, or puts the sizes back, and the middle button closes the window. A
/// run of clicks stays with the mode line it started on, though fitting the
/// window moves it.
#[test]
fn clicks_on_the_mode_line_size_windows() {
    let mode_rows = |h: &Harness| -> Vec<usize> {
        let rows = h.editor.render().rows;
        let is_mode = |r: &zilch_core::Row| {
            r.spans
                .iter()
                .any(|s| matches!(s.style, Style::ModeLine | Style::OtherModeLine))
        };
        (0..rows.len()).filter(|&i| is_mode(&rows[i])).collect()
    };
    {
        let mut h = Harness::empty(40, 22);
        for name in ["a.txt", "b.txt", "c.txt"] {
            h.files.insert(name.into(), b"one\ntwo\n".to_vec());
        }
        let group = ["a.txt", "b.txt", "c.txt"].map(String::from).to_vec();
        h.editor.open_file_groups(&[group], false);
        h.service();
        let start = mode_rows(&h);
        assert_eq!(start, [6, 13, 20]);
        // Two lines and the empty last one; the rest to the window below.
        h.click(6, 15);
        h.click(6, 15);
        assert_eq!(mode_rows(&h), [3, 13, 20]);
        // A third click, where the mode line was, isn't on the text there
        // now: nothing moves and nothing's selected.
        h.click(6, 15);
        assert_eq!(mode_rows(&h), [3, 13, 20]);
        let selected = |s: &zilch_core::Span| s.style == Style::Selected;
        let rows = h.editor.render().rows;
        assert!(!rows.iter().any(|r| r.spans.iter().any(selected)));
        h.tick(1500);
        h.click(3, 15);
        h.click(3, 15);
        assert_eq!(mode_rows(&h), start);
        // A window that isn't current.
        h.tick(2500);
        h.click(13, 15);
        h.click(13, 15);
        assert_eq!(mode_rows(&h), [6, 10, 20]);
        // Again: the sizes from before. And again: it fits once more.
        for (time, row, sizes) in [(3500, 10, [6, 13, 20]), (4500, 13, [6, 10, 20])] {
            h.tick(time);
            h.click(row, 15);
            h.click(row, 15);
            assert_eq!(mode_rows(&h), sizes);
        }
        // Sizes changed since (a drag): it fits the window, from those.
        h.tick(5500);
        h.mouse(Press, 10, 15);
        h.mouse(Drag, 15, 15);
        h.mouse(Release, 15, 15);
        assert_eq!(mode_rows(&h), [6, 15, 20]);
        for (time, row, sizes) in [(6500, 15, [6, 10, 20]), (7500, 10, [6, 15, 20])] {
            h.tick(time);
            h.click(row, 15);
            h.click(row, 15);
            assert_eq!(mode_rows(&h), sizes);
        }
        // The × closes the window clicked, not the current one; the middle
        // button doesn't (it did, before the ×).
        h.tick(8500);
        h.mouse_event(zilch_core::Mouse {
            button: zilch_core::Button::Middle,
            ..zilch_core::Mouse::left(Press, 6, 19)
        });
        assert_eq!(mode_rows(&h), [6, 15, 20]);
        let x = h.rows()[6].chars().position(|c| c == '×').unwrap();
        h.click(6, x as u16);
        assert_eq!(mode_rows(&h), [15, 20]);
        assert!(h.rows()[15].contains("b.txt"));
    }
}

/// Two windows of 10 rows, onto a.txt and `second`, which may be a.txt too,
/// 60 lines each. The top one, current, shows lines 10 to 19, its cursor on
/// line `cursor`. Its mode line is row 10, the other's row 21.
fn scrolled(second: &str, cursor: usize) -> Harness {
    let mut h = Harness::empty(40, 23);
    for name in ["a.txt", "b.txt"] {
        h.files.insert(name.into(), numbered_lines(60).into_bytes());
    }
    let group = ["a.txt", second].map(String::from).to_vec();
    h.editor.open_file_groups(&[group], false);
    h.service();
    for _ in 0..3 {
        h.mouse(ScrollDown, 0, 0);
    }
    h.keys(&"xj".repeat(cursor - 10));
    assert_eq!(top_and_bar(&h), ("line 10".into(), 10));
    assert_eq!(h.cursor(), (0, cursor as u16 - 10));
    h
}

/// The first row of the screen, and the row of the first mode line.
fn top_and_bar(h: &Harness) -> (String, usize) {
    let rows = h.rows();
    let bar = h.mode_line_rows()[0];
    (rows[0].clone(), bar)
}

/// The top window's mode line, dragged from row to row, from past the name.
fn drag_bar(h: &mut Harness, from: u16, to: u16) {
    h.mouse(Press, from, 19);
    let (mut row, down) = (from, to > from);
    while row != to {
        row = if down { row + 1 } else { row - 1 };
        h.mouse(Drag, row, 19);
    }
    h.mouse(Release, to, 19);
}

/// New: a window that had to scroll because it shrank shows what it did
/// again as soon as it has grown enough to, however its size changes.
#[test]
fn a_window_that_shrank_and_grew_shows_what_it_did() {
    // Dragged up and down. The cursor's on line 15, the sixth row.
    let mut h = scrolled("b.txt", 15);
    drag_bar(&mut h, 10, 6);
    assert_eq!(top_and_bar(&h).0, "line 10", "still in view");
    drag_bar(&mut h, 6, 2);
    assert_eq!(top_and_bar(&h), ("line 15".into(), 2));
    drag_bar(&mut h, 2, 5);
    assert_ne!(top_and_bar(&h).0, "line 10", "not big enough yet");
    drag_bar(&mut h, 5, 6);
    assert_eq!(top_and_bar(&h), ("line 10".into(), 6));
    assert_eq!(h.cursor(), (0, 5));

    // A double-click on the other window's, and another.
    let mut h = scrolled("b.txt", 19);
    let double = |h: &mut Harness, time| {
        h.tick(time);
        h.click(21, 19);
        h.click(21, 19);
    };
    double(&mut h, 1000);
    assert_eq!(top_and_bar(&h).1, 0, "squashed");
    double(&mut h, 2000);
    assert_eq!(top_and_bar(&h), ("line 10".into(), 10));

    // A window opened below, and closed.
    let mut h = scrolled("b.txt", 19);
    h.keys("wbnotes^M");
    assert_ne!(top_and_bar(&h).0, "line 10");
    h.keys("pd");
    assert_eq!(top_and_bar(&h), ("line 10".into(), 10));
    assert_eq!(h.cursor(), (0, 9));

    // Split, and the top half closed: the bottom one takes its place.
    h.keys("wh<A-z>wppd");
    assert_eq!(top_and_bar(&h), ("line 10".into(), 10));
}

/// It stays where it is if it has been scrolled since, or the cursor has
/// gone from what it showed; editing above it isn't scrolling.
#[test]
fn a_window_scrolled_since_it_shrank_stays_there() {
    // Scrolled with the wheel, the cursor still in the old view.
    let mut h = scrolled("b.txt", 19);
    drag_bar(&mut h, 10, 4);
    let (top, _) = top_and_bar(&h);
    h.mouse(ScrollUp, 0, 0);
    let (now, _) = top_and_bar(&h);
    assert!(now != top && now != "line 10", "{now}");
    drag_bar(&mut h, 4, 10);
    assert_eq!(top_and_bar(&h), (now, 10));

    // The cursor moved, but nothing scrolled: the old view.
    let mut h = scrolled("b.txt", 19);
    drag_bar(&mut h, 10, 4);
    h.keys("xk");
    drag_bar(&mut h, 4, 10);
    assert_eq!(top_and_bar(&h), ("line 10".into(), 10));
    assert_eq!(h.cursor(), (0, 8));

    // A cursor that went out of view by itself leaves nothing to go back
    // to: growing the window shows more below.
    let mut h = scrolled("b.txt", 19);
    h.keys("9xj");
    let (top, _) = top_and_bar(&h);
    assert_ne!(top, "line 10");
    drag_bar(&mut h, 10, 12);
    assert_eq!(top_and_bar(&h), (top, 12));

    // Two lines put in above, from the other window, onto the same file.
    let mut h = scrolled("a.txt", 19);
    drag_bar(&mut h, 10, 4);
    h.keys("<A-z>wn`new^Mnew^M<Esc>");
    drag_bar(&mut h, 4, 10);
    assert_eq!(top_and_bar(&h), ("line 10".into(), 10));
}

/// On a key, the command that fits a window only sees to sizes, so it works
/// in a macro, where windows scroll once at the end.
#[test]
fn fitting_a_window_works_in_a_macro() {
    // The keys typed, then run as a macro: the windows end up the same.
    for (keys, without, back) in [
        ("<A-z>wn<F7>", "<A-z>wn", false),
        ("<A-z>wn<F7><A-z>wp", "<A-z>wn<A-z>wp", true),
        ("<A-z>wn<F7><F7><A-z>wp", "<A-z>wn<A-z>wp", true),
    ] {
        let file = format!(
            "%mode control\n\n| {{{{toggle_fill_window <F7>}}}} | |\n\
             | {{{{macro <F8> = {keys}}}}} | Test. |\n"
        );
        let run = |keys: &str| {
            let mut h = scrolled("b.txt", 19);
            h.bind_markdown(&file);
            h.keys(keys);
            (h.rows()[..22].to_vec(), h.cursor())
        };
        let typed = run(keys);
        assert_eq!(typed == run(without), back, "{keys}");
        assert_eq!(run("<F8>"), typed, "{keys}");
    }
}

/// After fitting a window, a double-click puts the sizes back however it's
/// been scrolled since, as the button says; the next fits it to what it
/// shows then.
#[test]
fn a_double_click_after_scrolling_puts_the_sizes_back() {
    let start = |lines: usize| {
        let mut h = Harness::empty(40, 23);
        for (name, n) in [("a.txt", lines), ("b.txt", 60)] {
            h.files.insert(name.into(), numbered_lines(n).into_bytes());
        }
        let group = ["a.txt", "b.txt"].map(String::from).to_vec();
        h.editor.open_file_groups(&[group], false);
        h.service();
        h
    };
    let double = |h: &mut Harness, time: u64| {
        h.tick(time);
        let row = top_and_bar(h).1 as u16;
        h.click(row, 19);
        h.click(row, 19);
    };
    let button = |h: &Harness| {
        let bar = &h.rows()[top_and_bar(h).1];
        bar.trim_end().chars().rev().nth(4).unwrap()
    };
    let mut h = start(15);
    double(&mut h, 1000);
    assert_eq!(top_and_bar(&h), ("line 1".into(), 16));
    assert_eq!(button(&h), '-');
    h.mouse(ScrollDown, 0, 0);
    h.mouse(ScrollDown, 0, 0);
    assert_eq!(button(&h), '-', "scrolled");
    double(&mut h, 2000);
    assert_eq!(top_and_bar(&h), ("line 7".into(), 10), "as it was");
    assert_eq!(button(&h), '+');
    h.mouse(ScrollUp, 0, 0);
    double(&mut h, 3000);
    assert_eq!(top_and_bar(&h), ("line 4".into(), 13), "from there");
    double(&mut h, 4000);
    assert_eq!(top_and_bar(&h), ("line 4".into(), 10), "as it was");

    // Too long to fit, wherever it's scrolled to.
    let mut h = start(60);
    double(&mut h, 1000);
    assert_eq!(top_and_bar(&h), ("line 1".into(), 20));
    h.mouse(ScrollDown, 0, 0);
    assert_eq!(button(&h), '-');
    double(&mut h, 2000);
    assert_eq!(top_and_bar(&h), ("line 4".into(), 10));

    // Fitting another window where that changes nothing (it can't grow,
    // as the first is at its w# size) leaves the first's sizes to be put
    // back.
    let mut h = start(15);
    double(&mut h, 1000);
    assert_eq!(top_and_bar(&h), ("line 1".into(), 16));
    h.keys("w#");
    let other = h.mode_line_rows()[1] as u16;
    h.tick(2000);
    h.click(other, 19);
    h.click(other, 19);
    assert_eq!(h.mode_line_rows(), [16, 21]);
    assert!(h.cursor().1 > 16, "the other is current");
    assert_eq!(button(&h), '-');
    double(&mut h, 3000);
    assert_eq!(top_and_bar(&h), ("line 1".into(), 10));

    // `wf` only fits, but the button then puts the sizes back; fitted again
    // after scrolling, those from before the first.
    let mut h = start(15);
    h.keys("wf");
    assert_eq!(top_and_bar(&h), ("line 1".into(), 16));
    assert_eq!(button(&h), '-');
    h.keys("wf");
    assert_eq!((top_and_bar(&h).1, button(&h)), (16, '-'));
    h.mouse(ScrollDown, 0, 0);
    h.keys("wf");
    assert_eq!((top_and_bar(&h).1, button(&h)), (13, '-'));
    double(&mut h, 1000);
    assert_eq!((top_and_bar(&h).1, button(&h)), (10, '+'));

    // Moving the cursor without scrolling isn't scrolling.
    let mut h = start(15);
    double(&mut h, 1000);
    h.keys("xjxjmj");
    double(&mut h, 2000);
    assert_eq!(top_and_bar(&h).1, 10);

    // The other window fitted, squashing this one; then this one: it's
    // opened, showing what it did, and fitted from there.
    let mut h = start(25);
    for _ in 0..3 {
        h.mouse(ScrollDown, 0, 0);
    }
    h.keys(&"xj".repeat(9));
    h.tick(1000);
    h.click(21, 19);
    h.click(21, 19);
    assert_eq!(top_and_bar(&h).1, 0, "squashed");
    double(&mut h, 2000);
    assert_eq!(top_and_bar(&h), ("line 10".into(), 17));
    assert_eq!(h.rows()[15], "line 25");
}

/// A mode line dragged takes lines from the windows it moves towards, the
/// nearest first; dragged back in the same drag, it gives them back, and in
/// a later one, all to the window next to it.
#[test]
fn dragging_a_mode_line_pushes_the_windows_beyond() {
    // Four windows over 23 rows.
    let four = || {
        let mut h = Harness::new(40, 24, &numbered_lines(60));
        h.keys("whwhwhwq<A-z>wn");
        assert_eq!(h.mode_line_rows(), [5, 11, 17, 22]);
        h
    };
    let mut h = four();
    drag_bar(&mut h, 5, 9);
    assert_eq!(h.mode_line_rows(), [9, 11, 17, 22], "the nearest first");
    drag_bar(&mut h, 9, 5);
    assert_eq!(h.mode_line_rows(), [5, 11, 17, 22]);
    drag_bar(&mut h, 5, 12);
    assert_eq!(h.mode_line_rows(), [12, 13, 17, 22], "then the next");
    drag_bar(&mut h, 12, 22);
    assert_eq!(h.mode_line_rows(), [19, 20, 21, 22], "then the furthest");
    // There's no more room. Later, back up: b, next to it, has them all.
    drag_bar(&mut h, 19, 21);
    assert_eq!(h.mode_line_rows(), [19, 20, 21, 22]);
    // Not a double-click, though it's pressed in the same place.
    h.tick(1000);
    drag_bar(&mut h, 19, 12);
    assert_eq!(h.mode_line_rows(), [12, 20, 21, 22]);
    h.keys("y");
    drag_bar(&mut h, 12, 5);
    assert_eq!(h.mode_line_rows(), [5, 20, 21, 22]);
    drag_bar(&mut h, 5, 3);
    assert_eq!(h.mode_line_rows(), [3, 20, 21, 22]);

    // A window enlarged both ways, then its mode lines dragged back, in
    // either order: those next to them have the lines, and a and e, pushed
    // further, stay as they are.
    for up_first in [true, false] {
        let mut h = Harness::new(40, 31, &numbered_lines(60));
        h.keys("whwhwhwqwhwq");
        assert_eq!(h.mode_line_rows(), [5, 11, 17, 23, 29]);
        drag_bar(&mut h, 17, 24);
        drag_bar(&mut h, 11, 4);
        assert_eq!(h.mode_line_rows(), [3, 4, 24, 25, 29]);
        let back = [(4, 11), (24, 17)];
        for (from, to) in if up_first { back } else { [back[1], back[0]] } {
            drag_bar(&mut h, from, to);
        }
        assert_eq!(h.mode_line_rows(), [3, 11, 17, 25, 29]);
    }

    // Sizes changed some other way since: dragged back, the mode line gives
    // b, next to it, the lines, as always.
    let mut h = four();
    drag_bar(&mut h, 5, 16);
    assert_eq!(h.mode_line_rows(), [16, 17, 18, 22]);
    h.keys("<A-z>wn<A-z>we");
    let rows = h.mode_line_rows();
    assert_eq!(rows, [11, 18, 19, 22], "a's mode line gives b one back");
    drag_bar(&mut h, rows[0] as u16, 5);
    assert_eq!(h.mode_line_rows(), [5, 18, 19, 22]);

    // Upwards: its own first, then the nearest.
    let mut h = four();
    drag_bar(&mut h, 17, 9);
    assert_eq!(h.mode_line_rows(), [5, 8, 9, 22], "a's current");
    drag_bar(&mut h, 9, 0);
    assert_eq!(h.mode_line_rows(), [1, 2, 3, 22]);

    // Too far, and back again before letting go.
    let mut h = four();
    h.mouse(Press, 5, 19);
    h.mouse(Drag, 14, 19);
    assert_eq!(h.mode_line_rows(), [14, 15, 17, 22]);
    h.mouse(Drag, 5, 19);
    assert_eq!(h.mode_line_rows(), [5, 11, 17, 22]);
    h.mouse(Release, 5, 19);

    // A window's own smallest size (`w#`) holds.
    let mut h = four();
    h.keys("<A-z>wp<A-z>wp");
    h.keys("<A-z>ws<A-z>ws");
    let sizes = h.mode_line_rows();
    h.keys("w#");
    drag_bar(&mut h, sizes[0] as u16, 20);
    let rows = h.mode_line_rows();
    assert_eq!(rows[2] - rows[1] - 1, sizes[2] - sizes[1] - 1, "{rows:?}");
    assert_eq!(rows[1] - rows[0], 1);
    assert_eq!(rows[3] - rows[2], 1);
}

/// Windows over 23 rows, showing a file each, a, b and so on, this long, the
/// last current.
fn files_of(lengths: &[usize]) -> Harness {
    let mut h = Harness::empty(60, 24);
    let names: Vec<String> = ('a'..).take(lengths.len()).map(String::from).collect();
    for (name, &n) in names.iter().zip(lengths) {
        h.files.insert(name.clone(), numbered_lines(n).into_bytes());
    }
    h.editor.open_file_groups(&[names], false);
    h.service();
    h.keys("wp");
    h
}

/// Four of them, too long to fit.
fn four_files() -> Harness {
    let h = files_of(&[60; 4]);
    assert_eq!(h.mode_line_rows(), [5, 11, 17, 22]);
    h
}

/// The name on the mode line of the window with the cursor.
fn current_bar(h: &Harness) -> String {
    let row = h.cursor().1 as usize;
    let bar = h.mode_line_rows().into_iter().find(|&b| b > row).unwrap();
    let rows = h.rows();
    let mut words = rows[bar].split_whitespace();
    let word = words.next().unwrap();
    // After the mode's letter, `<C>`.
    match word.starts_with('<') {
        true => words.next().unwrap().to_string(),
        false => word.to_string(),
    }
}

/// Enlarging a window takes lines as dragging its mode line down does, the
/// nearest window's first, then by the one above it, but not below a `w#`
/// size; shrinking it gives them to the window below (`WINDOW.RAT:155-181`).
/// A new window leaves each a line.
#[test]
fn enlarging_a_window_squashes_others() {
    let mut h = four_files();
    h.keys("<A-z>wp6<A-z>we");
    assert_eq!(h.mode_line_rows(), [5, 9, 21, 22]);
    assert_eq!(current_bar(&h), "c");
    h.keys("6<A-z>ws");
    assert_eq!(h.mode_line_rows(), [5, 9, 15, 22]);
    // All it can, and no more.
    h.keys("20<A-z>we");
    assert_eq!(h.mode_line_rows(), [0, 1, 21, 22]);
    h.keys("<A-z>we");
    assert_eq!(h.message(), "Can't enlarge window!");
    h.keys("20<A-z>ws");
    // The one below has them; a and b stay squashed.
    assert_eq!(h.mode_line_rows(), [0, 1, 3, 22]);

    let mut h = four_files();
    h.keys("w#<A-z>wp6<A-z>we");
    assert_eq!(h.mode_line_rows(), [4, 5, 17, 22]);

    let mut h = four_files();
    h.keys("<A-z>wp3<A-z>we");
    assert_eq!(h.mode_line_rows(), [5, 11, 20, 22]);
    h.keys("<A-z>wnwvnew.txt^M");
    assert!(h.mode_line_rows().windows(2).all(|r| r[1] - r[0] > 1));
}

/// Dragging squashes the windows it pushes to nothing but their mode lines;
/// going into one opens it, as high as it was, by taking back the lines from
/// the window that has them, its mode line staying put.
#[test]
fn a_squashed_window_opens_when_its_gone_into() {
    // a over the others.
    let squashed = || {
        let mut h = four_files();
        h.keys("<A-z>wn");
        drag_bar(&mut h, 5, 22);
        assert_eq!(h.mode_line_rows(), [19, 20, 21, 22]);
        assert_eq!(current_bar(&h), "a");
        h.tick(1000);
        h
    };
    // By key.
    for (keys, bars) in [("wn", [14, 20, 21, 22]), ("wpwpwp", [5, 11, 17, 22])] {
        let mut h = squashed();
        h.keys(keys);
        assert_eq!(h.mode_line_rows(), bars, "{keys}");
        assert_eq!(current_bar(&h), "b", "{keys}");
    }
    // From the buffer list.
    let mut h = squashed();
    h.keys("^P");
    let is_b = |r: &String| r.split('│').any(|c| c.trim() == "b");
    let row = h.rows().iter().position(is_b).unwrap() as u16;
    h.click(row, 3);
    h.click(row, 3);
    assert_eq!(h.mode_line_rows(), [14, 20, 21, 22], "{}", h.screen());
    assert_eq!(current_bar(&h), "b");
    // By a click on its mode line: when the button's let go, as it may be to
    // drag it.
    let mut h = squashed();
    h.mouse(Press, 20, 19);
    assert_eq!(h.mode_line_rows(), [19, 20, 21, 22]);
    assert_eq!(current_bar(&h), "a");
    h.mouse(Release, 20, 19);
    assert_eq!(h.mode_line_rows(), [14, 20, 21, 22]);
    assert_eq!(current_bar(&h), "b");
    // Its mode line dragged up pushes a, and c has the lines; down, with
    // nothing below to give, it stays; it isn't gone into either way. A click then opens it, if it's
    // still squashed, as high as before.
    for (to, bars, clicked) in [
        (17, [16, 17, 21, 22], [11, 17, 21, 22]),
        (21, [19, 20, 21, 22], [14, 20, 21, 22]),
    ] {
        let mut h = squashed();
        drag_bar(&mut h, 20, to);
        assert_eq!(h.mode_line_rows(), bars, "{to}");
        assert_eq!(current_bar(&h), "a");
        h.tick(5000);
        h.click(bars[1] as u16, 19);
        assert_eq!(current_bar(&h), "b");
        assert_eq!(h.mode_line_rows(), clicked, "{to}");
    }
    // Squashed by its own, which then pushed a: dragged back down, it opens
    // first, the nearest.
    let mut h = four_files();
    drag_bar(&mut h, 11, 1);
    h.tick(1000);
    assert_eq!(h.mode_line_rows(), [0, 1, 17, 22]);
    drag_bar(&mut h, 1, 4);
    assert_eq!(h.mode_line_rows(), [0, 4, 17, 22]);
    assert_eq!(current_bar(&h), "d");
    // Along the mode line is still a click.
    let mut h = squashed();
    h.mouse(Press, 20, 19);
    h.mouse(Drag, 20, 14);
    h.mouse(Release, 20, 14);
    assert_eq!(h.mode_line_rows(), [14, 20, 21, 22]);
    // The mode line above it, back where it was: b has the lines, and c and
    // d stay squashed.
    let mut h = squashed();
    drag_bar(&mut h, 19, 5);
    assert_eq!(h.mode_line_rows(), [5, 20, 21, 22]);
    assert_eq!(current_bar(&h), "a");

    // Its cursor and the first line it shows are as they were.
    let mut h = Harness::new(40, 24, &numbered_lines(60));
    h.keys("wbb^M<A-z>wp20xj<A-z>wn");
    h.service();
    let shown = h.rows()[..10].to_vec();
    h.keys("whwq<A-z>wp");
    let before = h.rows();
    let bars = h.mode_line_rows();
    drag_bar(&mut h, bars[1] as u16, 0);
    assert_eq!(h.mode_line_rows()[0], 0);
    h.keys("<A-z>wp");
    assert_eq!(h.mode_line_rows()[0], bars[0]);
    assert_eq!(h.rows()[..bars[0]], before[..bars[0]]);
    assert!(shown.contains(&before[0]));

    // The wheel does nothing to one that's squashed.
    let mut h = squashed();
    let before = h.screen();
    h.mouse(ScrollDown, 20, 5);
    assert_eq!(h.screen(), before);
}

/// New: a second click on the mode line of a window a click opened squashes
/// it again, and the window current before is again, as it was; typing in it
/// meanwhile doesn't matter, but sizes changed since do. A window that was
/// open isn't squashed by a click.
#[test]
fn a_second_click_puts_away_a_window_a_click_opened() {
    // a over the others.
    let squashed = || {
        let mut h = four_files();
        h.keys("<A-z>wn");
        drag_bar(&mut h, 5, 22);
        assert_eq!(h.mode_line_rows(), [19, 20, 21, 22]);
        h.tick(1000);
        h
    };
    let mut h = squashed();
    let before = h.screen();
    h.click(20, 19);
    assert_eq!(h.mode_line_rows(), [14, 20, 21, 22]);
    assert_eq!(current_bar(&h), "b");
    h.keys("`typed<Esc>");
    h.tick(5000);
    h.click(20, 19);
    assert_eq!(h.mode_line_rows(), [19, 20, 21, 22]);
    assert_eq!(current_bar(&h), "a");
    assert_eq!(h.screen().replace("b*", "b "), before.replace("b*", "b "));
    // Again, then once more: it opens and is put away each time.
    h.tick(9000);
    h.click(20, 19);
    assert_eq!(current_bar(&h), "b");
    h.tick(13000);
    h.click(20, 19);
    assert_eq!(
        (h.mode_line_rows(), current_bar(&h)),
        (vec![19, 20, 21, 22], "a".into())
    );
    // Sizes changed since: it stays.
    let mut h = squashed();
    h.click(20, 19);
    h.keys("we");
    let bars = h.mode_line_rows();
    h.tick(5000);
    h.click(20, 19);
    assert_eq!((h.mode_line_rows(), current_bar(&h)), (bars, "b".into()));
    // One that was open stays open.
    let mut h = four_files();
    let bars = h.mode_line_rows();
    let row = bars[1] as u16;
    h.click(row, 19);
    let current = current_bar(&h);
    h.tick(5000);
    h.click(row, 19);
    assert_eq!((h.mode_line_rows(), current_bar(&h)), (bars, current));
}

/// New: a squashed window opens to the height last given it by a mode line
/// beside it (`ws`, `we`, a drag), not to all it's owed from before.
#[test]
fn a_squashed_window_opens_to_the_size_last_given_it() {
    let mut h = four_files();
    let bars = h.mode_line_rows();
    assert_eq!(bars, [5, 11, 17, 22]);
    // b: two lines less, then squashed by a's mode line; a's current.
    h.click(7, 3);
    h.keys("wsws");
    assert_eq!(h.mode_line_rows(), [5, 9, 17, 22]);
    h.click(2, 3);
    h.tick(1000);
    drag_bar(&mut h, 5, 8);
    assert_eq!(h.mode_line_rows(), [8, 9, 17, 22]);
    h.tick(5000);
    h.click(9, 19);
    assert_eq!(current_bar(&h), "b");
    assert_eq!(h.mode_line_rows(), [5, 9, 17, 22]);
    // The same by dragging its own mode line.
    let mut h = four_files();
    h.click(7, 3);
    h.tick(1000);
    drag_bar(&mut h, 11, 8);
    h.click(2, 3);
    h.tick(5000);
    drag_bar(&mut h, 5, 7);
    assert_eq!(h.mode_line_rows(), [7, 8, 17, 22]);
    h.tick(9000);
    h.click(8, 19);
    assert_eq!(h.mode_line_rows(), [5, 8, 17, 22]);
}

/// One line isn't a size to open to: it's often a window on its way to being
/// squashed, kept a line as it's current; and a window gone into with one
/// line opens as one with none does (the user's, 2026-12-28).
#[test]
fn a_window_pushed_to_one_line_opens_as_it_was_before() {
    // Gone into, by key and by a click, which another click undoes.
    let one_line = || {
        let mut h = four_files();
        h.keys("<A-z>wp");
        drag_bar(&mut h, 11, 15);
        h.keys("<A-z>wp");
        assert_eq!(h.mode_line_rows(), [5, 15, 17, 22]);
        assert_eq!(current_bar(&h), "b");
        h
    };
    let mut h = one_line();
    h.keys("<A-z>wn");
    assert_eq!(h.mode_line_rows(), [5, 11, 17, 22]);
    let mut h = one_line();
    h.tick(1000);
    h.click(17, 19);
    assert_eq!(
        (h.mode_line_rows(), current_bar(&h)),
        (vec![5, 11, 17, 22], "c".into())
    );
    h.tick(5000);
    h.click(17, 19);
    assert_eq!(
        (h.mode_line_rows(), current_bar(&h)),
        (vec![5, 15, 17, 22], "b".into())
    );
    // Made one line high in it, by its own mode line: it stays so, until
    // it's left and gone into again.
    let mut h = four_files();
    h.keys("<A-z>wp");
    h.tick(1000);
    drag_bar(&mut h, 17, 13);
    assert_eq!(h.mode_line_rows(), [5, 11, 13, 22]);
    h.keys("xj");
    assert_eq!(h.mode_line_rows(), [5, 11, 13, 22]);
    // Its five lines from b, above, first.
    h.keys("<A-z>wp<A-z>wn");
    assert_eq!(h.mode_line_rows(), [5, 7, 13, 22]);
    // By `ws`, as a count or one at a time: that's the size chosen, so it
    // stays one line high gone into again, and opens so after it's squashed.
    for keys in ["4<A-z>ws", "<A-z>ws<A-z>ws<A-z>ws<A-z>ws"] {
        let mut h = four_files();
        h.keys("<A-z>wp");
        h.keys(keys);
        assert_eq!(h.mode_line_rows(), [5, 11, 13, 22], "{keys}");
        h.keys("<A-z>wp<A-z>wn");
        assert_eq!(h.mode_line_rows(), [5, 11, 13, 22], "{keys}");
        h.keys("<A-z>wp");
        h.tick(1000);
        drag_bar(&mut h, 11, 12);
        assert_eq!(h.mode_line_rows(), [5, 12, 13, 22], "{keys}");
        h.keys("<A-z>wn");
        assert_eq!(h.mode_line_rows(), [5, 11, 13, 22], "{keys}");
    }
    // A run of `we` pushing d to nothing, a line at a time: d opens to the
    // four lines it had before the run, not those it had on the way.
    let mut h = four_files();
    h.keys("<A-z>wp6<A-z>we");
    assert_eq!(h.mode_line_rows(), [5, 9, 21, 22]);
    h.keys("<A-z>wn");
    assert_eq!(h.mode_line_rows(), [5, 9, 17, 22]);
    // Squashed from another window.
    let mut h = four_files();
    h.keys("<A-z>wp");
    assert_eq!(current_bar(&h), "c");
    h.tick(9000);
    drag_bar(&mut h, 11, 15);
    assert_eq!(h.mode_line_rows(), [5, 15, 17, 22], "c keeps a line");
    h.keys("<A-z>wp");
    h.tick(1000);
    drag_bar(&mut h, 15, 16);
    assert_eq!(h.mode_line_rows(), [5, 16, 17, 22]);
    h.keys("<A-z>wn");
    assert_eq!(current_bar(&h), "c");
    assert_eq!(h.mode_line_rows(), [5, 11, 17, 22]);
}

/// Opening one leaves the others their `w#` sizes, if it can have a line;
/// and one set to one line isn't squashed.
#[test]
fn smallest_sizes_and_squashed_windows() {
    let mut h = four_files();
    h.keys("<A-z>wp<A-z>wp");
    for _ in 0..4 {
        h.keys("<A-z>ws");
    }
    h.keys("w#");
    assert_eq!(h.message(), "Window size will not be pushed below 1 line.");
    let rows = h.mode_line_rows();
    drag_bar(&mut h, rows[0] as u16, 22);
    let rows = h.mode_line_rows();
    assert_eq!(rows, [18, 20, 21, 22]);
    // The top one kept as it is: one line for the last all the same.
    h.keys("wpw#wp");
    assert_eq!(h.mode_line_rows(), [17, 19, 20, 22]);
    assert_eq!(current_bar(&h), "d");
}

/// A mode line moved gives all the lines it takes to the window next to it
/// on the side it moves away from, opening it if it's squashed; the windows
/// it pushed further stay as they are (the user's, 2026-12-28).
#[test]
fn a_mode_line_gives_its_lines_to_the_window_next_to_it() {
    // a over the others, b current.
    let squashed = || {
        let mut h = four_files();
        h.keys("wn");
        drag_bar(&mut h, 5, 19);
        h.tick(1000);
        assert_eq!(h.mode_line_rows(), [19, 20, 21, 22]);
        h
    };
    let steps = |h: &mut Harness, steps: &[(u16, u16, [usize; 4])]| {
        for (n, &(from, to, bars)) in steps.iter().enumerate() {
            drag_bar(h, from, to);
            h.tick(10_000 + 1000 * n as u64);
            assert_eq!(h.mode_line_rows(), bars, "{from} to {to}");
        }
    };
    // a's back up: b has them all, however far.
    let mut h = squashed();
    steps(
        &mut h,
        &[
            (19, 16, [16, 20, 21, 22]),
            (16, 12, [12, 20, 21, 22]),
            (12, 5, [5, 20, 21, 22]),
        ],
    );
    // b's, squashed, is like any other: up, it pushes a, and c, under it,
    // opens with the lines (the user's case: c couldn't be opened but by a
    // click); back down, b has them, and c is squashed again.
    let mut h = squashed();
    steps(
        &mut h,
        &[
            (20, 17, [16, 17, 21, 22]),
            (17, 13, [12, 13, 21, 22]),
            (13, 11, [10, 11, 21, 22]),
            (11, 20, [10, 20, 21, 22]),
            (10, 5, [5, 20, 21, 22]),
        ],
    );
    // b's, up: b first, keeping a line if it's current, then a, and c has
    // them; back down, b has them, and a stays as it is.
    for (keys, a) in [("", 2), ("wnwn", 1)] {
        let mut h = four_files();
        h.keys(keys);
        steps(
            &mut h,
            &[
                (11, 3, [a, 3, 17, 22]),
                (3, 5, [a, 5, 17, 22]),
                (5, 11, [a, 11, 17, 22]),
                (11, 13, [a, 13, 17, 22]),
            ],
        );
    }
    // a's `w#` size holds for b's mode line, but not for its own.
    let mut h = four_files();
    h.keys("wnw#");
    steps(
        &mut h,
        &[
            (5, 19, [19, 20, 21, 22]),
            (20, 3, [5, 6, 21, 22]),
            (5, 3, [3, 6, 21, 22]),
        ],
    );
    // Two drags, and back: b, the nearest, has them, not c, which gave
    // them.
    let mut h = four_files();
    h.keys("wn");
    steps(
        &mut h,
        &[
            (5, 10, [10, 11, 17, 22]),
            (10, 13, [13, 14, 17, 22]),
            (13, 10, [10, 14, 17, 22]),
            (10, 5, [5, 14, 17, 22]),
        ],
    );
}

/// Until it's let go, a mode line or divider dragged back to where it was
/// pressed puts every size back as it was, however far it went, and the
/// tops of the windows it squeezed (new).
#[test]
fn a_drag_brought_back_before_its_let_go_undoes_it() {
    let mut seed: u64 = 2026;
    let mut pick = |n: usize| {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) as usize % n
    };
    for round in 0..30 {
        let n = 3 + pick(3);
        let lengths: Vec<usize> = (0..n).map(|_| [30, 60][pick(2)]).collect();
        let mut h = files_of(&lengths);
        for _ in 0..pick(n) {
            h.keys("wn");
        }
        let (start, screen) = (h.mode_line_rows(), h.rows());
        let i = pick(n - 1);
        let from = start[i] as u16;
        let mut path = Vec::new();
        h.tick(1000 * round);
        h.mouse(Press, from, 19);
        for _ in 0..1 + pick(4) {
            let to = pick(23) as u16;
            path.push(to);
            h.mouse(Drag, to, 19);
        }
        h.mouse(Drag, from, 19);
        h.mouse(Release, from, 19);
        assert_eq!(
            h.mode_line_rows(),
            start,
            "round {round}: {lengths:?} {path:?}"
        );
        assert_eq!(h.rows(), screen, "round {round}: {lengths:?} {path:?}");
    }
}

/// Every drag of a mode line, however the windows were before, takes lines
/// only from the windows on the side it moves into, and gives them all to
/// the window next to it on the other.
#[test]
fn a_drag_moves_lines_only_to_the_window_beside_it() {
    let mut seed: u64 = 1228;
    let mut pick = |n: usize| {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) as usize % n
    };
    let heights = |bars: &[usize]| {
        let mut top = 0;
        let heights = bars.iter().map(|&b| {
            let height = b - top;
            top = b + 1;
            height
        });
        heights.collect::<Vec<usize>>()
    };
    let mut time = 0;
    for round in 0..40 {
        let n = 3 + pick(3);
        let lengths: Vec<usize> = (0..n).map(|_| [30, 60][pick(2)]).collect();
        let mut h = files_of(&lengths);
        for _ in 0..1 + pick(6) {
            let before = h.mode_line_rows();
            let windows = before.len();
            let i = pick(windows - 1);
            let (from, to) = (before[i] as u16, pick(23) as u16);
            if to == from {
                // A click, which opens a squashed window.
                continue;
            }
            time += 1000;
            h.tick(time);
            drag_bar(&mut h, from, to);
            let after = h.mode_line_rows();
            let (was, now) = (heights(&before), heights(&after));
            let what =
                format!("round {round}: {lengths:?} {i} from {from} to {to}: {before:?} {after:?}");
            let moved = after[i].abs_diff(before[i]);
            let (gets, gives) = match to > from {
                true => (i, i + 1..windows),
                false => (i + 1, 0..i + 1),
            };
            assert_eq!(now[gets], was[gets] + moved, "{what}");
            for j in (0..windows).filter(|&j| j != gets) {
                match gives.contains(&j) {
                    true => assert!(now[j] <= was[j], "{what}"),
                    false => assert_eq!(now[j], was[j], "{what}"),
                }
            }
        }
    }
}

/// The sizes put back, all the same, and lines going to squashed windows.
#[test]
fn other_commands_and_squashed_windows() {
    // a over the others' lines: b and c squashed, d with 3 lines.
    let squashed = || {
        let mut h = four_files();
        h.keys("<A-z>wn");
        drag_bar(&mut h, 5, 16);
        assert_eq!(h.mode_line_rows(), [16, 17, 18, 22]);
        h.tick(1000);
        h
    };
    let mut h = squashed();
    h.keys("wq");
    assert_eq!(h.mode_line_rows(), [5, 11, 17, 22]);
    // Shrinking: to those that were squeezed, the nearest first.
    let mut h = squashed();
    h.keys("<A-z>ws<A-z>ws");
    assert_eq!(h.mode_line_rows(), [14, 17, 18, 22]);
    // Going into one, then closing it: c, current, opens with its lines.
    let mut h = squashed();
    h.keys("<A-z>wp");
    assert_eq!(h.mode_line_rows(), [16, 17, 18, 22], "d's from a");
    h.keys("pd");
    assert_eq!(h.mode_line_rows(), [16, 17, 22]);
    assert_eq!(current_bar(&h), "c");
    // Splitting leaves them, and so does a new window.
    let mut h = squashed();
    h.keys("wh");
    assert_eq!(h.mode_line_rows(), [8, 16, 17, 18, 22]);
    h.keys("wbe^M");
    assert_eq!(h.mode_line_rows(), [8, 12, 16, 17, 18, 22]);
    // Another page, and back.
    let mut h = squashed();
    h.keys("<A-#>1^M<A-#>0^M");
    h.service();
    assert!(h.mode_line_rows() == [16, 17, 18, 22], "{}", h.screen());
    // Opened by a click on its mode line, fitted by a double-click, then
    // put back.
    let mut h = squashed();
    h.tick(5000);
    h.click(18, 19);
    let opened = h.mode_line_rows();
    assert_eq!(opened, [11, 12, 18, 22]);
    h.click(18, 19);
    assert_eq!(h.mode_line_rows(), [0, 1, 21, 22]);
    h.tick(9000);
    h.click(21, 19);
    h.click(21, 19);
    assert_eq!(h.mode_line_rows(), opened);
}

/// Rows after the end of files go before lines of text, however windows are
/// resized, and aren't given back; then the nearest lines.
#[test]
fn blank_rows_go_first() {
    let long = 60;
    // b is full, and c has 2 lines and the row its file ends on.
    let start = || {
        let h = files_of(&[long, long, 2, long]);
        assert_eq!(h.mode_line_rows(), [5, 11, 17, 22]);
        h
    };
    // Dragged: b slides down whole, then shrinks.
    let mut h = start();
    let b = h.rows()[6..11].to_vec();
    drag_bar(&mut h, 5, 7);
    assert_eq!(h.mode_line_rows(), [7, 13, 17, 22]);
    assert_eq!(h.rows()[8..13], b[..]);
    h.tick(1000);
    drag_bar(&mut h, 7, 9);
    assert_eq!(h.mode_line_rows(), [9, 13, 17, 22]);
    // Back, later and bit by bit: b has them all, c's blank rows not being
    // owed.
    h.tick(2000);
    drag_bar(&mut h, 9, 8);
    assert_eq!(h.mode_line_rows(), [8, 13, 17, 22]);
    h.tick(3000);
    drag_bar(&mut h, 8, 6);
    assert_eq!(h.mode_line_rows(), [6, 13, 17, 22]);
    h.tick(4000);
    drag_bar(&mut h, 6, 5);
    assert_eq!(h.mode_line_rows(), [5, 13, 17, 22]);
    // Up: a's blank rows first, then its own window's lines.
    let mut h = files_of(&[2, long, long, long]);
    drag_bar(&mut h, 11, 9);
    assert_eq!(h.mode_line_rows(), [3, 9, 17, 22]);
    h.tick(1000);
    drag_bar(&mut h, 9, 5);
    assert_eq!(h.mode_line_rows(), [3, 5, 17, 22]);

    // Enlarged: c's, though b is nearer; then the nearest, b.
    let mut h = start();
    h.keys("<A-z>wn<A-z>we<A-z>we");
    assert_eq!(h.mode_line_rows(), [7, 13, 17, 22]);
    h.keys("<A-z>we");
    assert_eq!(h.mode_line_rows(), [8, 13, 17, 22]);
    let mut h = start();
    h.keys("<A-z>we");
    assert_eq!(h.mode_line_rows(), [5, 11, 16, 22]);

    // Fitted: 8 lines need 4 more, 2 of them c's.
    let mut h = files_of(&[8, long, 2, long]);
    h.keys("<A-z>wnwf");
    assert_eq!(h.mode_line_rows(), [9, 13, 17, 22]);
}

/// `wf` squashes the others, all but those with a `w#` size, if the file
/// doesn't fit otherwise; fitted again they're as they were, showing what
/// they did, or where they've been scrolled to since.
#[test]
fn fitting_squashes_the_others() {
    // The last of three, long; the first with its cursor down the window.
    let start = || {
        let mut h = Harness::empty(60, 24);
        let names = ["a.txt", "b.txt", "c.txt"].map(String::from);
        for name in &names {
            let text = numbered_lines(60).into_bytes();
            h.files.insert(name.clone(), text);
        }
        h.editor.open_file_groups(&[names.to_vec()], false);
        h.service();
        h.keys("25xj<A-z>wn<A-z>wn");
        h
    };
    let mut h = start();
    let (bars, rows) = (h.mode_line_rows(), h.rows());
    assert_eq!(bars.len(), 3, "{}", h.screen());
    h.keys("wf");
    assert_eq!(h.mode_line_rows(), [0, 1, 22]);
    assert_eq!(current_bar(&h), "c.txt");
    let double = |h: &mut Harness, row: u16| {
        h.tick(1000);
        h.click(row, 19);
        h.click(row, 19);
    };
    double(&mut h, 22);
    assert_eq!(h.mode_line_rows(), bars);
    assert_eq!(h.rows()[..bars[0]], rows[..bars[0]]);

    // Gone into, one opens as high as it was.
    h.keys("wf<A-z>wp<A-z>wp");
    assert_eq!(h.mode_line_rows()[0], bars[0]);

    // One with a smallest size isn't squashed; scrolled while it's small,
    // it stays there.
    let mut h = start();
    h.keys("<A-z>wp<A-z>wp<A-z>ws<A-z>wsw#<A-z>wn<A-z>wn");
    let (bars, rows) = (h.mode_line_rows(), h.rows());
    h.keys("wf");
    assert_eq!(h.mode_line_rows(), [bars[0], bars[0] + 1, 22]);
    h.mouse(ScrollUp, 0, 5);
    let top = h.rows()[0].clone();
    assert_ne!(top, rows[0]);
    double(&mut h, 22);
    assert_eq!((h.rows()[0].clone(), h.mode_line_rows()), (top, bars));
}

/// `+` and `-` go between the same two views, though the cursor's too far
/// down to be shown by the smaller window without scrolling, unless the
/// window's been scrolled since.
#[test]
fn fitting_again_goes_back_to_the_same_top() {
    // b ends on the screen when it's fitted; the others don't.
    for lengths in [[60, 16, 60], [60, 90, 60]] {
        let mut h = files_of(&lengths);
        h.keys("<A-z>wn<A-z>wn");
        let toggle = |h: &mut Harness| {
            let row = h.mode_line_rows()[1];
            let bar = h.rows()[row].clone();
            let col = bar.chars().position(|c| c == '+' || c == '-').unwrap();
            h.click(row as u16, col as u16);
        };
        assert_eq!(current_bar(&h), "b");
        toggle(&mut h);
        h.keys(&"xj".repeat(13));
        let fitted = (h.screen(), h.cursor());
        toggle(&mut h);
        let small = (h.screen(), h.cursor());
        assert_ne!(small, fitted);
        let top = h.rows()[h.mode_line_rows()[0] + 1].clone();
        assert!(!top.ends_with(" 1"), "it scrolled: {top}");
        for _ in 0..2 {
            toggle(&mut h);
            assert_eq!((h.screen(), h.cursor()), fitted);
            toggle(&mut h);
            assert_eq!((h.screen(), h.cursor()), small);
        }
        // Scrolled: from there.
        h.keys("xkxkxkxkxkxk");
        let before = h.rows()[h.mode_line_rows()[0] + 1].clone();
        assert_ne!(before, top);
        toggle(&mut h);
        assert_eq!(h.rows()[h.mode_line_rows()[0] + 1], before);
    }
}

/// Closing a fitted window gives back the lines it took first, as its `-`
/// would, if that's what it says.
#[test]
fn closing_a_fitted_window_puts_the_sizes_back() {
    for by_key in [true, false] {
        // c fitted over the others, then closed: b has its lines.
        let mut h = four_files();
        h.keys("<A-z>wpwf");
        assert_eq!(h.mode_line_rows(), [0, 1, 21, 22]);
        if by_key {
            h.keys("pd");
        } else {
            let bar = h.rows()[21].clone();
            let close = bar.chars().position(|c| c == '×').unwrap();
            h.click(21, close as u16);
        }
        assert_eq!(h.mode_line_rows(), [5, 17, 22], "{by_key}");
        assert_eq!(current_bar(&h), "b");
    }
    // From another window, which stays current.
    let mut h = files_of(&[60, 60, 9, 60]);
    h.keys("<A-z>wpwf<A-z>wn");
    let bars = h.mode_line_rows();
    assert_ne!(bars, [5, 11, 17, 22]);
    let bar = h.rows()[bars[2]].clone();
    let close = bar.chars().position(|c| c == '×').unwrap();
    h.click(bars[2] as u16, close as u16);
    assert_eq!(h.mode_line_rows(), [5, 17, 22]);
    assert_eq!(current_bar(&h), "d");
    // If the sizes have changed since, b, its heir, has its lines, as for
    // any window, and d stays squashed.
    let mut h = files_of(&[60, 60, 9, 60]);
    h.keys("<A-z>wpwf<A-z>we");
    h.keys("pd");
    assert_eq!(h.mode_line_rows(), [5, 21, 22]);
}

/// There has to be room for a line for every window, squashed or not, for a
/// new one, and on a smaller screen.
#[test]
fn room_for_a_line_for_every_window() {
    let mut h = Harness::new(60, 12, "x\n");
    // Four over 11 rows: room for one more.
    h.keys("whwhwq<A-z>wp<A-z>wpwhwq<A-z>wp");
    assert_eq!(h.mode_line_rows().len(), 4, "{}", h.screen());
    let top = h.mode_line_rows()[0] as u16;
    drag_bar(&mut h, top, 10);
    assert_eq!(h.mode_line_rows(), [7, 8, 9, 10]);
    h.keys("wh");
    assert_eq!(h.mode_line_rows().len(), 5);
    h.keys("<A-z>wp<A-z>we");
    h.keys("wh");
    assert_eq!(h.message(), "Can't split window!");
    h.keys("wbe^M");
    assert_eq!(h.message(), "Can't make a new window!");
    assert_eq!(h.mode_line_rows().len(), 5);

    // Smaller: squashed ones stay so while there's room.
    let mut h = four_files();
    h.keys("<A-z>wn");
    drag_bar(&mut h, 5, 22);
    assert_eq!(h.mode_line_rows(), [19, 20, 21, 22]);
    h.editor.handle_resize(60, 14);
    h.service();
    assert_eq!(h.mode_line_rows(), [9, 10, 11, 12]);
    h.editor.handle_resize(60, 24);
    h.service();
    assert_eq!(h.mode_line_rows(), [19, 20, 21, 22]);
}

/// On a smaller screen, windows are squashed before any go, the current one
/// keeping a line, and open again when there's room, but for those squashed
/// by dragging. Between them, the line goes where the cursor does.
#[test]
fn a_smaller_screen_squashes_windows() {
    let resize = |h: &mut Harness, rows: u16| {
        h.editor.handle_resize(60, rows);
        h.service();
        h.mode_line_rows()
    };
    let mut h = four_files();
    h.keys("<A-z>wp<A-z>wp");
    assert_eq!(current_bar(&h), "b");
    assert_eq!(resize(&mut h, 8), [1, 3, 5, 6], "d's has gone");
    assert_eq!(resize(&mut h, 7), [1, 3, 4, 5], "and c's");
    assert_eq!(resize(&mut h, 6), [0, 2, 3, 4]);
    assert_eq!(current_bar(&h), "b");
    h.keys("<A-z>wn");
    assert_eq!(h.mode_line_rows(), [0, 1, 3, 4]);
    assert_eq!(current_bar(&h), "c");
    h.click(4, 19);
    assert_eq!(h.mode_line_rows(), [0, 1, 2, 4]);
    assert_eq!(current_bar(&h), "d");
    h.keys("wh");
    assert_eq!(h.message(), "Can't split window!");
    h.keys("wq");
    assert_eq!(h.mode_line_rows(), [0, 1, 2, 4]);
    // Too small for all the mode lines and a line.
    assert_eq!(resize(&mut h, 5), [0, 1, 3], "c goes");
    // Bigger again: what the screen took back, in proportion.
    assert_eq!(resize(&mut h, 24), [6, 14, 22]);

    // In proportion to their heights, and back as they were.
    let mut h = four_files();
    drag_bar(&mut h, 5, 3);
    h.tick(1000);
    assert_eq!(resize(&mut h, 12), [1, 5, 8, 10]);
    assert_eq!(resize(&mut h, 50), [7, 24, 37, 48]);
    assert_eq!(resize(&mut h, 24), [3, 11, 17, 22]);

    let mut h = four_files();
    h.keys("<A-z>wn");
    drag_bar(&mut h, 5, 10);
    assert_eq!(resize(&mut h, 6), [1, 2, 3, 4]);
    assert_eq!(resize(&mut h, 24), [10, 11, 17, 22], "as they were");
}

/// What a window shows first comes back with its size, through any number of
/// sizes, if the cursor's still where it can be seen from there.
#[test]
fn a_windows_top_survives_every_size() {
    let mut h = Harness::new(60, 24, &numbered_lines(60));
    h.keys("wbb^M<A-z>wp29xj<A-z>wn");
    let tops = |h: &Harness| h.rows()[0].clone();
    h.keys("<A-z>wp");
    let (top, rows) = (tops(&h), h.mode_line_rows());
    h.keys("<A-z>wn");
    for height in [16, 12, 9, 6, 5, 7, 11, 24] {
        h.editor.handle_resize(60, height);
        h.service();
    }
    for to in [7, 4, 2, 0] {
        let bars = h.mode_line_rows();
        // Up by the mode line of the one below.
        h.tick(1000);
        drag_bar(&mut h, bars[1] as u16, to + 2);
    }
    h.keys("<A-z>wpwq");
    assert_eq!((tops(&h), h.mode_line_rows()), (top, rows));
}

/// However windows are dragged, clicked, opened and closed, they fill the
/// screen, the current one has a line, and there's room for one for each
/// when one's opened.
#[test]
fn windows_always_fill_the_screen() {
    let mut h = Harness::new(60, 20, &numbered_lines(60));
    let mut seed: u64 = 12345;
    let mut pick = |n: usize| {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) as usize % n
    };
    let (mut height, mut most, mut squashed) = (20u16, 0, 0);
    let commands = [
        "wh", "wh", "wh", "wn", "wp", "pd", "wo", "<A-z>we", "<A-z>ws", "wf", "w#", "wq", "wbb^M",
        "wbc^M", "5mj", "<A-+>", "<A-->", "^P^M",
    ];
    for step in 0..3000 {
        h.tick(if pick(3) == 0 { 10 } else { 1000 });
        let bars = h.mode_line_rows();
        let (before, bar) = (bars.len(), bars[pick(bars.len())] as u16);
        let what = match pick(10) {
            0..5 => {
                let to = pick(height as usize) as u16;
                h.mouse(Press, bar, 19);
                h.mouse(Drag, pick(height as usize) as u16, 19);
                h.mouse(Drag, to, 19);
                h.mouse(Release, to, 19);
                format!("drag {bar} to {to}")
            }
            5 => {
                h.click(bar, 19);
                format!("click {bar}")
            }
            6 if pick(4) == 0 => {
                height = 4 + pick(22) as u16;
                h.editor.handle_resize(60, height);
                h.service();
                format!("{height} rows")
            }
            _ => {
                let keys = commands[pick(commands.len())];
                // `wo` seldom, so there are windows to squash.
                let keys = if keys == "wo" && pick(5) > 0 {
                    "wh"
                } else {
                    keys
                };
                h.keys(keys);
                keys.to_string()
            }
        };
        let at = format!("step {step}: {what}\n{}", h.screen());
        let bars = h.mode_line_rows();
        assert_eq!(bars.last(), Some(&(height as usize - 2)), "{at}");
        // A line for every window, for a new one.
        let room = bars.len() * 2 < height as usize;
        assert!(room || bars.len() <= before, "{at}");
        assert!(bars.len() + 1 < height as usize, "{at}");
        let (_, row) = h.cursor();
        assert!(!bars.contains(&(row as usize)) && row < height - 1, "{at}");
        most = most.max(bars.len());
        squashed += bars.windows(2).filter(|b| b[1] == b[0] + 1).count();
        // A smaller screen, if every window still fits, and back.
        if pick(4) == 0 {
            let least = bars.len() + 2;
            for height in [least + pick(height as usize - least + 1), height as usize] {
                h.editor.handle_resize(60, height as u16);
                h.service();
            }
            assert_eq!(h.mode_line_rows(), bars, "{at}");
        }
    }
    assert!(most > 5 && squashed > 300, "{most} {squashed}");
}

/// The lines of a window that closes go to its heir, the neighbour that
/// becomes current (`WINDOW.RAT:203-228`), and those of one that shrinks to
/// the window below, else above (`WINDOW.RAT:155-181`), however the others
/// were squeezed. Until 2026-12-28 they went back to the windows it took
/// them from.
#[test]
fn freed_lines_go_to_the_neighbour() {
    // b's mode line dragged up to two lines, c given them; then a's down
    // over the others.
    let squeezed = || {
        let mut h = four_files();
        h.keys("<A-z>wn");
        drag_bar(&mut h, 11, 8);
        h.tick(1000);
        assert_eq!(h.mode_line_rows(), [5, 8, 17, 22]);
        drag_bar(&mut h, 5, 19);
        h.tick(2000);
        assert_eq!(h.mode_line_rows(), [19, 20, 21, 22]);
        h
    };
    // a closed: b, its heir, has them all.
    let mut h = squeezed();
    h.keys("pd");
    assert_eq!(h.mode_line_rows(), [20, 21, 22]);
    assert_eq!(current_bar(&h), "b");
    // Shrunk by key: b, below, has them; c and d stay squashed.
    let mut h = squeezed();
    h.keys("4<A-z>ws");
    assert_eq!(h.mode_line_rows(), [15, 20, 21, 22]);
    h.keys("14<A-z>ws");
    assert_eq!(h.mode_line_rows(), [1, 20, 21, 22]);
    // d, gone into, opens as high as it was, from b; shrunk, the bottom
    // one, it gives c, above, a line.
    h.keys("<A-z>wp");
    assert_eq!(h.mode_line_rows(), [1, 16, 17, 22]);
    h.keys("<A-z>ws");
    assert_eq!(h.mode_line_rows(), [1, 16, 18, 22]);
    // A smaller screen, with a window closed there, and back.
    let mut h = four_files();
    for height in [12, 6] {
        h.editor.handle_resize(60, height);
        h.service();
    }
    h.keys("<A-z>wnpd");
    h.editor.handle_resize(60, 24);
    h.service();
    // What the screen took from each, back, a's to b, its heir (with the
    // line going into it took from d), and the rest in proportion.
    let rows = h.mode_line_rows();
    assert_eq!(rows, [9, 17, 22]);
    // Sized by the user: not given any.
    let mut h = four_files();
    drag_bar(&mut h, 5, 3);
    h.tick(1000);
    h.keys("<A-z>wn<A-z>wn<A-z>wnpd");
    assert_eq!(h.mode_line_rows(), [3, 17, 22]);
    // One that took nothing closed: its neighbour has them, as in the
    // original, whatever a has squeezed.
    let mut h = four_files();
    h.keys("<A-z>wn");
    drag_bar(&mut h, 5, 8);
    assert_eq!(h.mode_line_rows(), [8, 11, 17, 22]);
    h.keys("<A-z>wppd");
    assert_eq!(h.mode_line_rows(), [8, 11, 22]);
    // On a copy of the page.
    let mut h = squeezed();
    h.keys("<A-#>1^Mpd");
    assert_eq!(h.mode_line_rows(), [20, 21, 22]);
    h.keys("<A-->");
    assert_eq!(h.mode_line_rows(), [19, 20, 21, 22]);
}

/// Dragging a mode line doesn't change which window is current, and squashes
/// its own window as well as others, if it isn't current; dragged back in a
/// later drag, it opens with all the lines.
#[test]
fn a_window_squashed_by_its_own_mode_line() {
    // b's, up over a.
    let squashed = || {
        let mut h = four_files();
        drag_bar(&mut h, 11, 1);
        h.tick(1000);
        assert_eq!(h.mode_line_rows(), [0, 1, 17, 22]);
        assert_eq!(current_bar(&h), "d");
        h
    };
    let mut h = squashed();
    h.click(1, 19);
    assert_eq!(current_bar(&h), "b");
    let bars = h.mode_line_rows();
    assert_eq!(bars[1] - bars[0], 6, "as high as it was: {bars:?}");
    // Its mode line dragged back down opens it, not going into it; a stays
    // squashed.
    let mut h = squashed();
    drag_bar(&mut h, 1, 3);
    h.tick(2000);
    assert_eq!(h.mode_line_rows(), [0, 3, 17, 22]);
    drag_bar(&mut h, 3, 9);
    h.tick(3000);
    assert_eq!(h.mode_line_rows(), [0, 9, 17, 22]);
    assert_eq!(current_bar(&h), "d");
    // c, which has their lines, closed: b, its heir, has them all.
    let mut h = squashed();
    h.keys("<A-z>wppd");
    assert_eq!(h.mode_line_rows(), [0, 17, 22]);
    // Not with a larger screen.
    let mut h = squashed();
    h.editor.handle_resize(60, 34);
    h.service();
    assert_eq!(h.mode_line_rows(), [0, 1, 25, 32], "c and d in proportion");
    // The bottom one's can't be moved, but dragging it isn't a click either,
    // wherever the button's let go.
    let mut h = four_files();
    h.keys("<A-z>wn");
    drag_bar(&mut h, 5, 22);
    let bars = h.mode_line_rows();
    for to in [20, 22, 23] {
        h.tick(1000 * to as u64);
        h.mouse(Press, 22, 19);
        h.mouse(Drag, 20, 19);
        h.mouse(Drag, to, 19);
        h.mouse(Release, to, 19);
        assert_eq!(
            (h.mode_line_rows(), current_bar(&h)),
            (bars.clone(), "a".into())
        );
    }
    h.tick(30000);
    h.click(22, 19);
    assert_eq!(current_bar(&h), "d");
    // Over others too, in one go, and back.
    let mut h = four_files();
    h.mouse(Press, 17, 19);
    h.mouse(Drag, 4, 19);
    assert_eq!(h.mode_line_rows(), [2, 3, 4, 22]);
    h.mouse(Drag, 17, 19);
    h.mouse(Release, 17, 19);
    assert_eq!(h.mode_line_rows(), [5, 11, 17, 22]);
    assert_eq!(current_bar(&h), "d");
}

/// A window shrinks itself by its own mode line below its `w#` size, which
/// is only how far other windows push it; those above still hold theirs.
#[test]
fn a_window_shrinks_itself_below_its_minimum() {
    let mut h = Harness::new(40, 24, &numbered_lines(60));
    h.keys("whwh");
    let rows = h.mode_line_rows();
    assert_eq!(rows.len(), 3);
    // The top two at their sizes as minimums.
    h.keys("<A-z>wpw#<A-z>wpw#");
    assert_eq!(
        h.message(),
        format!("Window size will not be pushed below {} lines.", rows[0])
    );
    // The middle one's own mode line, up to the top: it's squashed, and the
    // top window stays as it was.
    drag_bar(&mut h, rows[1] as u16, 0);
    let after = h.mode_line_rows();
    assert_eq!(after[0], rows[0], "{after:?}");
    assert_eq!(after[1], rows[0] + 1, "{after:?}");
    // The top one's own, to the top: one line, as it's current.
    drag_bar(&mut h, rows[0] as u16, 0);
    assert_eq!(h.mode_line_rows()[0], 1);
}

/// Each mode line has a `+` that fits its window, or puts the sizes back, a
/// `×` that closes it, and a `—` and `│` that split it, at its end; `=` is
/// in the `—` menu.
#[test]
fn mode_lines_have_buttons() {
    let mode_rows = |h: &Harness| h.mode_line_rows();
    let mut h = Harness::new(60, 24, &"line\n".repeat(40));
    h.keys("<A-z>wh<A-z>wh");
    let start = mode_rows(&h);
    assert_eq!(start.len(), 3);
    let (top, middle) = (start[0] as u16, start[1] as u16);
    let bar = &h.rows()[top as usize];
    assert!(
        bar.starts_with("<C> test.txt")
            && bar.ends_with("≡   │   —   +   ×")
            && !bar.contains("UTF"),
        "{bar}"
    );
    let col = |c: char| bar.chars().position(|x| x == c).unwrap() as u16;
    let (max, close) = (col('+'), col('×'));
    // The column either side does too. The top window isn't current, and
    // becomes it.
    h.tick(1000);
    assert!(h.cursor().1 > top);
    h.click(top, max + 1);
    let fitted = mode_rows(&h);
    assert_ne!(fitted, start);
    assert!(h.cursor().1 < top);
    // Its button now puts the sizes back, and says so; the others' don't.
    let shows = |h: &Harness, row: usize| {
        let bar = &h.rows()[row];
        (bar.contains(" -   ×"), bar.contains(" +   ×"))
    };
    assert_eq!(shows(&h, fitted[0]), (true, false));
    assert_eq!(shows(&h, fitted[1]), (false, true));
    // Scrolled since, it still puts them back.
    h.keys("<C-Down>");
    assert_eq!(shows(&h, fitted[0]), (true, false));
    h.keys("<C-Up>");
    // Again: the sizes go back.
    h.click(fitted[0] as u16, max - 1);
    assert_eq!(mode_rows(&h), start, "{}", h.screen());
    assert_eq!(shows(&h, start[0]), (false, true));
    // Only the current window's mode line is the lighter grey, after its R.
    let frame = h.editor.render();
    let style = |row: usize| frame.rows[row].spans[1].style;
    assert_eq!(style(start[0]), Style::ModeLine);
    assert_eq!(style(start[1]), Style::OtherModeLine);
    assert_eq!(style(start[2]), Style::OtherModeLine);
    // The buttons are blocks of their own, each three columns.
    // Those touching in one style are one block.
    let blocks = |row: usize, style: Style| {
        // (where it ends, its text)
        let mut blocks: Vec<(usize, String)> = Vec::new();
        for s in frame.rows[row].spans.iter().filter(|s| s.style == style) {
            let (col, end) = (s.col as usize, s.col as usize + s.text.chars().count());
            match blocks.last_mut() {
                Some(b) if b.0 == col => *b = (end, b.1.clone() + &s.text),
                _ => blocks.push((end, s.text.clone())),
            }
        }
        blocks.into_iter().map(|b| b.1).collect::<Vec<_>>()
    };
    let all = [" ≡ ", " │ ", " — ", " + ", " × "];
    // The names too.
    let named = |row, style| {
        // After the mode's letter, a button too.
        let blocks = blocks(row, style);
        assert_eq!(blocks[..2], [" C ", " test.txt "]);
        assert_eq!(blocks[2..], all);
    };
    named(start[0], Style::ModeLineButton);
    named(start[1], Style::OtherModeLineButton);
    assert!(blocks(start[1], Style::ModeLineButton).is_empty());
    // Pressed twice in the same place at once: two clicks, not a
    // double-click on the bar that comes under it.
    h.tick(3000);
    h.click(middle, close);
    let one = mode_rows(&h);
    assert_eq!(one.len(), 2);
    let under = h.rows()[middle as usize].clone();
    h.click(middle, close);
    let two = mode_rows(&h);
    if under.ends_with('×') {
        assert_eq!(two.len(), 1, "{}", h.screen());
    } else {
        assert_eq!(two, one, "{}", h.screen());
    }
    // — splits the window it's on when clicked twice (once is its menu); its
    // menu's = evens them all out.
    let mut h = Harness::new(60, 24, &"line\n".repeat(40));
    h.keys("<A-z>wh");
    let start = mode_rows(&h);
    let bar = h.rows()[start[0]].clone();
    let col = |c: char| bar.chars().position(|x| x == c).unwrap() as u16;
    let split = col('—');
    assert!(h.cursor().1 as usize > start[0]);
    h.click(start[0] as u16, split);
    h.click(start[0] as u16, split);
    assert_eq!(mode_rows(&h), [5, 11, 22]);
    assert!((6..11).contains(&h.cursor().1), "the new one is current");
    h.click(start[0] as u16, split);
    h.click(start[0] as u16, split);
    assert_eq!(mode_rows(&h), [5, 8, 11, 22]);
    let row = h.cursor().1;
    assert!((9..11).contains(&row));
    h.click(11, split);
    h.keys("q");
    assert_eq!(mode_rows(&h), [5, 11, 17, 22]);
    assert!((12..17).contains(&h.cursor().1), "still current");
    // Narrow, those two go first, then the encoding.
    h.editor.handle_resize(35, 24);
    let bar = h.rows()[22].clone();
    assert!(bar.ends_with(" ≡   —   +   ×"), "{bar}");
    h.editor.handle_resize(34, 24);
    let bar = h.rows()[22].clone();
    assert!(bar.ends_with(" ≡   +   ×") && !bar.contains('—'), "{bar}");
    // Narrow, the buttons stay and the encoding goes.
    h.editor.handle_resize(23, 24);
    let bar = h.rows()[22].clone();
    assert!(
        bar.starts_with("test.txt ") && bar.ends_with(" +   ×"),
        "{bar}"
    );
    // Narrower still, the name is cut for them.
    h.editor.handle_resize(19, 24);
    assert_eq!(h.rows()[22], "test.    ≡   +   ×");
}

/// New: the mode's letter before the name on a mode line, `C` or `R`, is a
/// button that goes into readonly mode and out of it, and the `*` beside it one
/// that saves the file; both for the window they're on. The name is like the
/// rest of the line.
#[test]
fn readonly_and_the_star_are_buttons() {
    {
        let (help, typed) = ("<F1>", "<Esc>x<Esc>");
        let mut h = Harness::empty(60, 23);
        for name in ["a.txt", "b.txt"] {
            h.files.insert(name.into(), numbered_lines(4).into_bytes());
        }
        let group = ["a.txt", "b.txt"].map(String::from).to_vec();
        h.editor.open_file_groups(&[group], false);
        h.service();
        // As it is on the screen, and whether it's readonly: the mode's
        // letter `R` rather than `C`, a button either way.
        let bar = |h: &Harness, i: usize| {
            let row = h.mode_line_rows()[i];
            let first = h.editor.render().rows[row].spans[0].clone();
            let bright = matches!(
                first.style,
                Style::ModeLineButton | Style::OtherModeLineButton
            );
            assert!(bright);
            assert!([" C ", " R "].contains(&first.text.as_str()));
            let readonly = first.text == " R ";
            let line = h.screen().lines().nth(row).unwrap().to_string();
            (row as u16, line, readonly)
        };
        // The other window's, each column of it: that window becomes
        // current, in its own map.
        for (col, i) in [(0, 1), (1, 0), (2, 1), (1, 1), (1, 0), (0, 1)] {
            let was = bar(&h, i).2;
            let other = bar(&h, 1 - i);
            h.click(bar(&h, i).0, col);
            assert_eq!(bar(&h, i).2, !was, "{col}");
            assert_eq!(bar(&h, 1 - i), other);
            assert_eq!(h.cursor().1 > bar(&h, 0).0, i == 1);
        }
        assert!(!bar(&h, 0).2 && !bar(&h, 1).2);

        // The star, from the other window: bright once it's changed, and
        // dim again once saved.
        let star = |h: &Harness, row: usize| {
            let frame = h.editor.render();
            let span = frame.rows[row].spans.iter().find(|s| s.col == 4).cloned();
            let span = span.expect("the * button");
            assert_eq!(span.text, " * ");
            matches!(
                span.style,
                Style::ModeLineButton | Style::OtherModeLineButton
            )
        };
        h.click(0, 0);
        let (row, line, _) = bar(&h, 0);
        let name = line.get(8..).unwrap_or_default();
        assert!(name.trim_start().starts_with("a.txt  "), "{line}");
        assert!(!star(&h, row as usize));
        h.keys(typed);
        assert!(star(&h, row as usize));
        for col in [4, 5, 6] {
            h.files.insert("a.txt".into(), Vec::new());
            h.click(20, 0);
            // One click saves.
            h.click(row, col);
            assert!(h.files["a.txt"].starts_with(b"x"), "{col}");
            assert!(!star(&h, row as usize));
            assert!(h.cursor().1 < row);
            h.keys(typed);
        }

        // A double-click after them fits the window, and it can be dragged
        // there; by the name too, where that isn't a button.
        let col = 18;
        h.tick(10_000);
        h.click(row, col);
        assert!(!bar(&h, 0).2);
        h.click(row, col);
        let fitted = bar(&h, 0).0;
        assert_ne!(fitted, row);
        h.tick(20_000);
        drag_bar(&mut h, fitted, row);
        assert_eq!(bar(&h, 0).0, row);

        // Help is always readonly: its `R` is dim, and a click on it says so.
        h.keys(help);
        let row = h.mode_line_rows()[0];
        let line = h.screen().lines().nth(row).unwrap().to_string();
        assert!(line.starts_with(" R  "), "{line}");
        let first = &h.editor.render().rows[row].spans[0];
        assert_eq!(first.style, Style::ModeLineButtonOff);
        h.click(row as u16, 1);
        let said = h.message();
        assert!(said.starts_with("Help can't be made writable"), "{said}");
        assert_eq!(h.screen().lines().nth(row).unwrap(), line);
    }
}

/// In insert mode it has its letter, and a click leaves it for control
/// mode. As with the keys, readonly is only between that and
/// itself: `C`, then `R`, then `C`.
#[test]
fn the_readonly_button_shows_the_mode() {
    let mut h = Harness::new(60, 10, "one\n");
    let shown = |h: &Harness| {
        let first = h.editor.render().rows[8].spans[0].clone();
        let line = h.screen().lines().nth(8).unwrap().to_string();
        // The name a button, with its block's space, or not.
        let after = line[3..].strip_prefix("  *  ").unwrap_or_default();
        assert!(after.trim_start().starts_with("test.txt"), "{line}");
        (first.text, first.style == Style::ModeLineButton)
    };
    assert_eq!(shown(&h), (" C ".into(), true));
    // Insert mode to readonly and back.
    h.keys("`");
    assert_eq!(shown(&h), (" I ".into(), true));
    for mark in [" R ", " I ", " R ", " I "] {
        h.click(8, 1);
        assert_eq!(shown(&h), (mark.into(), true));
    }
}

/// On a narrow screen `│` goes first, then `—`, then the end of the name,
/// and last the mode's letter and the `*`, the `*` then after the name.
#[test]
fn a_narrow_mode_line_keeps_its_buttons() {
    let line = |width: u16| {
        let mut h = Harness::empty(width, 10);
        h.files.insert("long-name.txt".into(), b"x\n".to_vec());
        h.open("long-name.txt");
        h.keys("<Esc>y<Esc>");
        h.screen().lines().nth(8).unwrap().to_string()
    };
    assert_eq!(line(44), " C   *   long-name.txt    ≡   │   —   +   ×");
    assert_eq!(line(43), " C   *   long-name.txt       ≡   —   +   ×");
    assert_eq!(line(40), " C   *   long-name.txt    ≡   —   +   ×");
    assert_eq!(line(39), " C   *   long-name.txt       ≡   +   ×");
    assert_eq!(line(34), " C   *   long-name.tx   ≡   +   ×");
    assert_eq!(line(31), " C   *   long-name   ≡   +   ×");
    assert_eq!(line(30), " long-name.txt *    ≡   +   ×");
    assert_eq!(line(20), " long *   ≡   +   ×");
}

/// New: a mode line's button that would do nothing is dim: `+` and `×` on
/// the only window (but the `×` of the buffer list and help closes them,
/// and with other pages, the window's page), and `—` on one too low to
/// split. The `*` is dim where nothing's changed; the mode's letter only
/// on what can't be made writable (help, the buffer list, a preview), as
/// elsewhere a click on it always changes the mode.
#[test]
fn buttons_with_nothing_to_do_are_dim() {
    let dim = |h: &Harness| {
        let frame = h.editor.render();
        let rows = h.mode_line_rows().into_iter().map(|r| &frame.rows[r]);
        rows.map(|row| {
            let off = |s: &&zilch_core::Span| {
                matches!(
                    s.style,
                    Style::ModeLineButtonOff | Style::OtherModeLineButtonOff
                )
            };
            let text: String = row.spans.iter().filter(off).map(|s| &*s.text).collect();
            text.replace(' ', "")
        })
        .collect::<Vec<_>>()
    };
    let mut h = Harness::new(60, 12, "one\n");
    assert_eq!(dim(&h), ["*+×"]);
    for show in ["^P", "<F1>"] {
        h.keys(show);
        assert_eq!(dim(&h), ["R+"], "{show}");
        h.keys("q");
    }
    h.keys("wh");
    assert_eq!(dim(&h), ["*", "*"]);
    // The top one made two lines high.
    while h.mode_line_rows()[0] > 2 {
        h.keys("<A-z>we");
    }
    // It can still be split: the other gives it a line.
    assert_eq!(dim(&h), ["*", "*"]);
    h.keys("wo");
    assert_eq!(dim(&h), ["*+×"]);
    // With another page, it closes this one.
    h.keys("<A-#>1<Enter>");
    assert_eq!(dim(&h), ["*+"]);
    let rows = h.rows();
    let col = rows[10].chars().position(|c| c == '×').unwrap();
    h.click(10, col as u16);
    assert_eq!(h.message(), "Page 1 is gone; this is page 0.");
    assert_eq!(dim(&h), ["*+×"]);
}

/// Names are buttons, as a click has a menu, the buffer list's too.
#[test]
fn names_are_buttons() {
    let mut h = Harness::empty(80, 24);
    for f in ["a.txt", "b.txt"] {
        h.files.insert(f.into(), f.as_bytes().to_vec());
    }
    h.open("a.txt");
    h.keys("^Ob.txt^M");
    let style = |h: &Harness, name: &str| {
        let rows = h.editor.render().rows;
        let bars = h.mode_line_rows();
        let mut spans = bars.iter().flat_map(|&r| &rows[r].spans);
        let span = spans.find(|s| s.text.contains(name)).unwrap();
        (
            span.style,
            span.text.trim_end() == format!(" {name}"),
            span.col,
        )
    };
    assert_eq!(style(&h, "b.txt"), (Style::ModeLineButton, true, 8));
    assert_eq!(style(&h, "a.txt"), (Style::OtherModeLineButton, true, 8));
    h.keys("^P");
    assert_eq!(style(&h, "Buffer list").0, Style::ModeLineButton);
}

/// Alt+click and Alt+drag extend the selection, as Shift+click and
/// Shift+drag do, for terminals that keep Shift+click for themselves (the
/// Pixel's: `testfiles/mouse-pixel.log`).
#[test]
fn alt_click_extends_the_selection() {
    {
        let mut h = Harness::empty(60, 12);
        h.files
            .insert("a.txt".into(), b"one two three four five\n".to_vec());
        h.open("a.txt");
        use zilch_core::{Button, Mods, Mouse};
        let alt = |kind, col| Mouse {
            kind,
            button: Button::Left,
            mods: Mods(Mods::ALT),
            row: 0,
            col,
        };
        let shown = |h: &Harness| {
            let row = &h.editor.render().rows[0];
            let on = row.spans.iter().find(|s| s.style == Style::Selected);
            on.map(|s| s.text.clone()).unwrap_or_default()
        };
        h.mouse(Press, 0, 4);
        h.mouse(Drag, 0, 7);
        h.mouse(Release, 0, 7);
        assert_eq!(shown(&h), "two");
        h.mouse_event(alt(Press, 13));
        h.mouse_event(alt(Release, 13));
        assert_eq!(shown(&h), "two three");
        h.mouse_event(alt(Press, 14));
        h.mouse_event(alt(Drag, 18));
        h.mouse_event(alt(Release, 18));
        assert_eq!(shown(&h), "two three four");
    }
}

/// The rows of the scroll marker in the last column, by their style.
fn marker_rows(h: &Harness) -> Vec<usize> {
    let frame = h.editor.render();
    let last = (frame.width - 1) as usize;
    frame
        .rows
        .iter()
        .enumerate()
        .filter(|(_, r)| {
            r.spans.iter().any(|s| {
                let at = s.col as usize;
                matches!(s.style, Style::ScrollMarker(_))
                    && (at..at + s.text.chars().count()).contains(&last)
            })
        })
        .map(|(i, _)| i)
        .collect()
}

/// A scroll marker, two rows in a pane's last column, shows where the window
/// is in its file, behind the text there; dragging it scrolls through the
/// file, the cursor staying in the window, and only it is dragged (the
/// user's, 2026-12-28).
#[test]
fn the_scroll_marker_shows_the_place_and_drags_through_the_file() {
    // Ten rows of text, rows 0 to 9, of 100 lines.
    let mut h = Harness::new(40, 12, &numbered_lines(100));
    assert_eq!(marker_rows(&h), [0, 1]);
    // Not when it all shows.
    let short = Harness::new(40, 12, &numbered_lines(5));
    assert_eq!(marker_rows(&short), Vec::<usize>::new());
    // One row in a window of 2 to 5; in one of 2 it has only the start
    // and the end, and is at the nearer.
    for (rows, at) in [(3, vec![1]), (5, vec![2]), (6, vec![2, 3])] {
        let mut small = Harness::new(40, rows + 2, &numbered_lines(100));
        small.keys("50xj");
        assert_eq!(marker_rows(&small), at, "{rows} rows");
    }
    let mut two = Harness::new(40, 4, &numbered_lines(100));
    two.keys("20xj");
    assert_eq!(marker_rows(&two), [0]);
    two.keys("60xj");
    assert_eq!(marker_rows(&two), [1]);
    two.keys("<C-Home>20xj");
    two.mouse(Press, 0, 39);
    two.mouse(Drag, 1, 39);
    two.mouse(Release, 1, 39);
    assert_eq!(two.rows()[1], "line 100");
    two.mouse(Press, 1, 39);
    two.mouse(Drag, 0, 39);
    two.mouse(Release, 0, 39);
    assert_eq!(two.rows()[0], "line 1");
    // Down a little: off the top, as the start no longer shows.
    h.mouse(ScrollDown, 3, 5);
    assert_eq!(marker_rows(&h), [1, 2]);
    h.keys("<C-End>");
    assert_eq!(marker_rows(&h), [8, 9]);
    // In code, a `$` under it still shows.
    let mut code = Harness::empty(10, 12);
    code.files
        .insert("a.rs".into(), "0123456789abc\n".repeat(30).into_bytes());
    code.open("a.rs");
    assert_eq!(code.rows()[0], "012345678$");
    assert_eq!(marker_rows(&code), [0, 1]);
    // Dragged from the top to halfway: the line halfway to the last
    // screenful at the top, the cursor taken along.
    h.keys("<C-Home>");
    h.mouse(Press, 0, 39);
    h.mouse(Drag, 2, 39);
    h.mouse(Drag, 4, 39);
    // Halfway through its characters, as its lines wrap.
    assert_eq!(h.rows()[0], "line 51");
    assert_eq!(marker_rows(&h), [4, 5]);
    assert_eq!(h.cursor(), (0, 0));
    // To the bottom, held by its second row: the last screenful.
    h.mouse(Drag, 9, 39);
    h.mouse(Release, 9, 39);
    assert_eq!(h.rows()[0], "line 91");
    assert_eq!(marker_rows(&h), [8, 9]);
    // Back to the top, taken by its second row: the start.
    h.mouse(Press, 9, 39);
    h.mouse(Drag, 0, 39);
    h.mouse(Release, 0, 39);
    assert_eq!(h.rows()[0], "line 1");
    assert_eq!(h.cursor().1, 9);
    // Let go where it was pressed, it's a click on what's under it: the
    // end of a line, or a `$`, which slides the lines.
    h.click(1, 39);
    assert_eq!(h.cursor(), (6, 1));
    code.click(0, 9);
    assert_eq!(code.cursor().1, 0);
    assert_ne!(code.rows()[5], "012345678$", "{}", code.screen());
    // A blank cell of the rest of the column takes the marker there, and
    // drags it from there (the user's, 2026-12-31: it was the text's, and
    // a drag selected); the cursor stays.
    let mut h = Harness::new(40, 12, &numbered_lines(100));
    h.mouse(Press, 5, 39);
    assert_eq!(marker_rows(&h), [4, 5], "{}", h.screen());
    let jumped = h.rows()[0].clone();
    assert_ne!(jumped, "line 1");
    h.mouse(Drag, 7, 39);
    h.mouse(Release, 7, 39);
    assert_eq!(marker_rows(&h), [6, 7], "{}", h.screen());
    h.mouse(Press, 2, 39);
    h.mouse(Release, 2, 39);
    assert_eq!(marker_rows(&h), [1, 2], "{}", h.screen());
    let frame = h.editor.render();
    let rows = frame.rows.iter();
    assert!(
        rows.flat_map(|r| &r.spans)
            .all(|s| s.style != Style::Selected)
    );
    // One with a character in it is the text's: the column's only one is
    // a `$` for a line cut off (lines that wrap stop a column short),
    // which slides the lines.
    let long = format!("{}\n", "x".repeat(60)).repeat(100);
    let mut h = Harness::new(40, 12, &long);
    h.keys("bw");
    assert_eq!(h.rows()[5], "x".repeat(39) + "$");
    h.click(5, 39);
    assert!(h.rows()[5].starts_with('$'), "{}", h.screen());
    assert_eq!(h.rows()[0], h.rows()[5], "{}", h.screen());
}

/// In a file that wraps, the scroll marker goes by characters, as a few
/// long lines can be thousands of rows (`testfiles/long-line.txt`).
#[test]
fn the_scroll_marker_goes_by_characters_where_lines_wrap() {
    let line: String = (0..3000).map(|i| format!("{i:05} ")).collect();
    let mut h = Harness::new(40, 12, &format!("{line}\n{line}\nend\n"));
    let first = |h: &Harness| h.rows()[0].split(' ').next().unwrap().to_string();
    assert_eq!(marker_rows(&h), [0, 1]);
    // Halfway down its column: halfway through the text, in its second line.
    h.mouse(Press, 0, 39);
    h.mouse(Drag, 4, 39);
    h.mouse(Release, 4, 39);
    assert_eq!(marker_rows(&h), [4, 5]);
    let n: usize = first(&h).parse().unwrap();
    assert!(n < 100, "{}", h.screen());
    // A quarter: halfway through the first line.
    h.mouse(Press, 4, 39);
    h.mouse(Drag, 2, 39);
    h.mouse(Release, 2, 39);
    let n: usize = first(&h).parse().unwrap();
    assert!((1300..1700).contains(&n), "{}", h.screen());
    assert_eq!(marker_rows(&h), [2, 3]);
}

/// Where the sideways marker is on the mode line at `row`: the four blank
/// columns in a button's shade.
fn side_marker_at(h: &Harness, row: usize) -> Option<usize> {
    let frame = h.editor.render();
    let spans = &frame.rows[row].spans;
    spans
        .iter()
        .find(|s| {
            matches!(s.style, Style::ModeLineButton | Style::OtherModeLineButton)
                && s.text == "    "
        })
        .map(|s| s.col as usize)
}

/// A sideways marker in the blank stretch of a pane's mode line shows how
/// far its lines are scrolled sideways, by the widest on screen; dragged
/// along it scrolls them, dragged up or down it's the mode line (the
/// user's, 2026-12-28).
#[test]
fn the_sideways_marker_shows_and_drags_how_far_the_lines_are_scrolled() {
    let line: String = (0..10).map(|i| format!("{i}abcdefgh,")).collect();
    let code = |width, text: &str| {
        let mut h = Harness::empty(width, 12);
        h.files.insert("a.rs".into(), text.as_bytes().to_vec());
        h.open("a.rs");
        h
    };
    let mut h = code(60, &format!("{line}\n").repeat(30));
    // Between the name (to column 13) and the buttons (from 40), a column
    // from the name: at the start of its stretch.
    assert_eq!(side_marker_at(&h, 10), Some(15));
    // Dragged to the end of its stretch: as far as the lines go.
    h.mouse(Press, 10, 16);
    h.mouse(Drag, 10, 50);
    h.mouse(Release, 10, 50);
    assert!(h.rows()[0].ends_with("9abcdefgh,"), "{}", h.screen());
    assert_eq!(side_marker_at(&h, 10), Some(36));
    // Taken by its second column to halfway.
    h.mouse(Press, 10, 37);
    h.mouse(Drag, 10, 26);
    h.mouse(Release, 10, 26);
    assert_eq!(side_marker_at(&h, 10), Some(25));
    assert!(h.rows()[0].starts_with('$'), "{}", h.screen());
    assert!(!h.rows()[0].ends_with("9abcdefgh,"), "{}", h.screen());
    // And back to the start.
    h.mouse(Press, 10, 26);
    h.mouse(Drag, 10, 2);
    h.mouse(Release, 10, 2);
    assert!(h.rows()[0].starts_with("0abcdefgh,"), "{}", h.screen());
    assert_eq!(side_marker_at(&h, 10), Some(15));

    // With two windows: a click on the marker is a click on the mode line,
    // which goes into its window; up or down from it moves the mode line.
    h.keys("wh");
    let top = h.cursor().1;
    let (other, line) = if top < 5 { (10, 6) } else { (5, 0) };
    assert_eq!(side_marker_at(&h, other), Some(15));
    h.click(other as u16, 16);
    assert_eq!(h.cursor().1, line);
    // Not a double-click.
    h.tick(1000);
    h.mouse(Press, 5, 16);
    h.mouse(Drag, 3, 16);
    h.mouse(Release, 3, 16);
    assert!(h.rows()[3].contains("a.rs"), "{}", h.screen());
    assert!(h.rows()[0].starts_with("0abcdefgh,"), "{}", h.screen());

    // None where everything shows, where lines wrap, or where the stretch
    // is too short for it to move in.
    let short = code(60, "short\n");
    assert_eq!(side_marker_at(&short, 10), None);
    let wraps = Harness::new(60, 12, &format!("{line}\n").repeat(30));
    assert_eq!(side_marker_at(&wraps, 10), None);
    let narrow = code(40, &format!("{line}\n").repeat(30));
    assert_eq!(side_marker_at(&narrow, 10), None);
}
