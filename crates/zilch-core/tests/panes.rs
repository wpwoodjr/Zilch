//! Panes (new): a window split side by side into views of its buffer, or
//! its preview, sharing its height and mode line (panes.rs).

mod harness;

use harness::Harness;
use zilch_core::MouseKind::{Drag, Press, Release};

/// 60 columns by 20 rows: one window of 18 lines, its mode line on row 18;
/// panes split down to 10 columns.
fn editing(text: &str) -> Harness {
    let mut h = Harness::new(60, 20, text);
    h.editor.set_min_pane_columns(10);
    h
}

/// Where the dividers are on the first row of the window starting at `row`.
fn dividers(h: &Harness, row: usize) -> Vec<usize> {
    let line = &h.rows()[row];
    line.chars()
        .enumerate()
        .filter(|&(_, c)| c == '│')
        .map(|(i, _)| i)
        .collect()
}

/// The column of a button on the mode line at `row`.
/// The first pane's own `│` or `×`, before its divider.
fn own_button(h: &Harness, row: usize, c: char) -> u16 {
    h.rows()[row].chars().position(|x| x == c).unwrap() as u16
}

fn button(h: &Harness, row: usize, c: char) -> u16 {
    let bar = &h.rows()[row];
    let from_end = bar.chars().rev().position(|x| x == c).unwrap();
    (bar.chars().count() - 1 - from_end) as u16
}

/// Drags from `from` to `to` along a row, a column at a time.
fn drag(h: &mut Harness, row: u16, from: u16, to: u16) {
    h.mouse(Press, row, from);
    let cols: Vec<u16> = if to > from {
        (from + 1..=to).collect()
    } else {
        (to..from).rev().collect()
    };
    for col in cols {
        h.mouse(Drag, row, col);
    }
    h.mouse(Release, row, to);
}

#[test]
fn the_pane_button_splits_side_by_side() {
    let mut h = editing(&harness::numbered_lines(40));
    h.keys("10xj");
    let split = button(&h, 18, '│');
    h.click(18, split);
    h.keys("h");
    // Two halves, the same lines in both; the new one, on the right, is
    // current, its cursor where the other's was.
    assert_eq!(dividers(&h, 0), [30]);
    assert_eq!(h.columns(0, 30)[..18], h.columns(32, 60)[..18]);
    assert_eq!(h.cursor(), (32, 10));
    // One mode line, marked where the divider meets it.
    assert_eq!(h.rows()[18].chars().nth(30), Some('┴'));
    // Each has its own cursor.
    h.keys("xk");
    assert_eq!(h.cursor(), (32, 9));
    h.keys("pn");
    assert_eq!(h.cursor(), (0, 10));
    // Again, by the left pane's own │: three. The window's is the right
    // pane's.
    h.click(18, own_button(&h, 18, '│'));
    h.keys("h");
    assert_eq!(dividers(&h, 0), [15, 30]);
    assert_eq!(h.cursor(), (17, 10));
    // w> and w< go through them, round.
    h.keys("pn");
    assert_eq!(h.cursor(), (32, 9));
    h.keys("pn");
    assert_eq!(h.cursor(), (0, 10));
    h.keys("pppp");
    assert_eq!(h.cursor(), (17, 10));
    // No room for four panes of 15.
    h.editor.set_min_pane_columns(15);
    h.click(18, split);
    h.keys("h");
    assert_eq!(dividers(&h, 0), [15, 30]);
    assert!(h.message().contains("Can't split pane"), "{}", h.message());
}

#[test]
fn panes_close_and_give_their_columns_back() {
    let mut h = editing(&harness::numbered_lines(40));
    let split = button(&h, 18, '│');
    h.click(18, split);
    h.keys("h");
    h.click(18, split);
    h.keys("h");
    // Left 30 | 14 | 15.
    assert_eq!(dividers(&h, 0), [30, 45]);
    // The current one, the rightmost: its columns go to its neighbour.
    h.keys("pd");
    assert_eq!(dividers(&h, 0), [30]);
    assert_eq!(h.cursor().0, 32);
    // `×` closes the current pane; the last one left is a plain window.
    let close = button(&h, 18, '×');
    h.click(18, close);
    assert_eq!(dividers(&h, 0), [] as [usize; 0]);
    assert_eq!(h.rows()[0], "line 1");
    assert_eq!(h.mode_line_rows(), [18]);
    // The leftmost closing, the next is the window.
    h.click(18, split);
    h.keys("h");
    h.keys("pppd");
    assert_eq!(dividers(&h, 0), [] as [usize; 0]);
    assert_eq!(h.cursor().0, 0);
    h.keys("pd");
    assert!(h.message().starts_with("Can't"), "{}", h.message());
}

#[test]
fn dividers_drag_squash_and_come_back() {
    let mut h = editing(&harness::numbered_lines(40));
    let split = button(&h, 18, '│');
    h.click(18, split);
    h.keys("h");
    h.click(18, split);
    h.keys("h");
    assert_eq!(dividers(&h, 0), [30, 45]);
    // The first divider right: the middle pane gives way first, then the
    // last, down to nothing but its divider.
    drag(&mut h, 5, 30, 40);
    assert_eq!(dividers(&h, 0), [40, 45]);
    drag(&mut h, 5, 40, 50);
    assert_eq!(dividers(&h, 0), [50, 51]);
    // Dragging doesn't change the current pane, which keeps a column.
    assert_eq!(h.cursor().0, 53);
    // Back in later drags: the pane next to it has the columns, and the last
    // stays as it was pushed.
    drag(&mut h, 5, 50, 44);
    assert_eq!(dividers(&h, 0), [44, 51]);
    drag(&mut h, 5, 44, 30);
    assert_eq!(dividers(&h, 0), [30, 51]);
    // Squashed to nothing: the pane's divider and the next one meet.
    drag(&mut h, 5, 51, 31);
    assert_eq!(dividers(&h, 0), [30, 31]);
    // Clicking a divider opens the squashed pane beside it, as wide as it
    // was, from the one on its left first, its own divider staying put.
    h.click(5, 30);
    assert_eq!(dividers(&h, 0), [10, 31]);
}

#[test]
fn each_pane_wraps_at_its_own_width() {
    let long = format!("{}\nshort\n", "x".repeat(50));
    let mut h = editing(&long);
    let split = button(&h, 18, '│');
    h.click(18, split);
    h.keys("h");
    let (left, right) = (h.columns(0, 30), h.columns(32, 60));
    // 50 columns: two rows in each, two columns narrower on the right, which
    // has a blank column after the divider (each keeping its last column,
    // as a window does).
    assert_eq!(left[2], "short");
    assert_eq!(right[2], "short");
    assert_eq!((left[0].len(), left[1].len()), (29, 21));
    assert_eq!((right[0].len(), right[1].len()), (27, 23));
}

#[test]
fn splitting_a_window_copies_its_panes() {
    let mut h = editing(&harness::numbered_lines(40));
    let split = button(&h, 18, '│');
    h.click(18, split);
    h.keys("h");
    h.keys("wh");
    let bars = h.mode_line_rows();
    assert_eq!(bars.len(), 2);
    let top = bars[0] + 1;
    assert_eq!(dividers(&h, 0), [30]);
    assert_eq!(dividers(&h, top), [30]);
    // The copy of the current pane is current.
    assert_eq!(h.cursor(), (32, top as u16));
    // wo leaves just the current window, with its panes.
    h.keys("wo");
    assert_eq!(h.mode_line_rows(), [18]);
    assert_eq!(dividers(&h, 0), [30]);
}

#[test]
fn a_narrower_screen_takes_from_every_pane() {
    let mut h = editing(&harness::numbered_lines(40));
    let split = button(&h, 18, '│');
    h.click(18, split);
    h.keys("h");
    h.click(18, own_button(&h, 18, '│'));
    h.keys("h");
    // 30 | 14 | 14, the leftmost current.
    assert_eq!(dividers(&h, 0), [15, 30]);
    // In proportion to their widths, and back.
    for (width, at) in [(40, [10, 20]), (20, [5, 10]), (9, [2, 4]), (60, [15, 30])] {
        h.editor.handle_resize(width, 20);
        assert_eq!(dividers(&h, 0), at, "{width} columns");
    }
    h.editor.handle_resize(80, 20);
    assert_eq!(dividers(&h, 0), [20, 40]);
}

#[test]
fn another_file_goes_in_the_current_pane_only() {
    let mut h = Harness::empty(60, 20);
    h.editor.set_min_pane_columns(10);
    h.files.insert("a.md".into(), b"# A\n".to_vec());
    h.files.insert("b.txt".into(), b"b\n".to_vec());
    h.open("a.md");
    let split = button(&h, 18, '│');
    h.click(18, split);
    h.keys("h");
    h.keys("bp");
    assert_eq!(dividers(&h, 0).len(), 2);
    // The other pane shows the file still, so its preview stays.
    h.keys("ppwcb.txt^M");
    assert_eq!(dividers(&h, 0).len(), 2);
    assert_eq!(h.text(), "b\n");
    // The panes as wide, as a preview makes them (the user's, 2026-12-30).
    let first = dividers(&h, 0)[0];
    assert_eq!(h.columns(0, first)[0], "# A", "{}", h.screen());
    // In that one too: nothing here shows it, but the preview stays till
    // it's closed.
    h.keys("ppwxb.txt^M");
    assert_eq!(dividers(&h, 0).len(), 2);
    assert_eq!(h.rows()[0].matches('b').count(), 2, "{}", h.screen());
    assert!(h.rows()[0].ends_with("│ A"), "{}", h.screen());
    h.keys("pnpnqpp");
    assert_eq!(dividers(&h, 0).len(), 1);
    // Two files side by side, over a restart too.
    h.keys("wxa.md^M");
    let side_by_side = |h: &Harness| {
        let r = &h.rows()[0];
        r.starts_with("# A") && r.ends_with("│ b")
    };
    assert!(side_by_side(&h), "{}", h.screen());
    let s = h.editor.session().unwrap();
    let mut n = Harness::empty(60, 20);
    n.files = h.files.clone();
    n.editor.restore_session(&s, false);
    n.service();
    assert!(side_by_side(&n), "{}", n.screen());
    assert_eq!(n.text(), "# A\n");
}

/// Closing a window gives its lines to a neighbour showing the same, all its
/// panes counted.
#[test]
fn a_window_closes_into_one_with_the_same_panes() {
    let mut h = Harness::empty(80, 30);
    for f in ["a.txt", "b.txt"] {
        h.files.insert(f.into(), f.as_bytes().to_vec());
    }
    h.open("a.txt");
    let split = button(&h, 28, '│');
    h.click(28, split);
    h.keys("h");
    h.keys("wcb.txt^Mwh^Oa.txt^M");
    let sizes = |h: &Harness| h.mode_line_rows();
    // [a│b], [a│b] and [a], from the second.
    assert_eq!(sizes(&h).len(), 3);
    h.keys("<A-z>wp<A-z>wp");
    let before = sizes(&h);
    // The second, a pane at a time: its lines go to its neighbours.
    h.keys("pdpd");
    assert_eq!(sizes(&h).len(), 2);
    assert_eq!(*sizes(&h).last().unwrap(), *before.last().unwrap());
}

#[test]
fn a_session_keeps_panes() {
    let mut h = Harness::empty(60, 20);
    h.files
        .insert("a.txt".into(), harness::numbered_lines(40).into_bytes());
    h.open("a.txt");
    let split = button(&h, 18, '│');
    h.keys("20xj");
    h.click(18, split);
    h.keys("h");
    drag(&mut h, 5, 30, 20);
    h.keys("xkxk");
    let (rows, cursor) = (h.rows(), h.cursor());
    let s = h.editor.session().unwrap();
    let json = serde_json::to_string(&s).unwrap();
    let mut n = Harness::empty(60, 20);
    n.files.insert("a.txt".into(), h.files["a.txt"].clone());
    n.editor
        .restore_session(&serde_json::from_str(&json).unwrap(), false);
    n.service();
    assert_eq!(n.rows()[..19], rows[..19]);
    assert_eq!(n.cursor(), cursor);
    // The divider gives the columns back as before.
    drag(&mut n, 5, 20, 30);
    assert_eq!(dividers(&n, 0), [30]);
}

#[test]
fn help_lists_fill_and_the_wheel_with_panes() {
    let mut h = editing(&harness::numbered_lines(100));
    let split = button(&h, 18, '│');
    h.click(18, split);
    h.keys("h");
    let before = h.rows();
    // Help and the buffer list take the screen, and give it back.
    for show in ["<F1>", "^P"] {
        h.keys(show);
        assert!(!h.screen().contains('┴'), "{show}");
        h.keys("q");
        assert_eq!(h.rows(), before, "{show}");
        assert_eq!(h.cursor(), (32, 0), "{show}");
    }
    // The wheel scrolls the pane under the pointer.
    h.mouse(zilch_core::MouseKind::ScrollDown, 5, 5);
    assert_ne!(h.columns(0, 30)[0], "line 1");
    assert_eq!(h.columns(32, 60)[0], "line 1");
    // A second window: `+` fits the current one, panes and all.
    h.keys("wh");
    let bars = h.mode_line_rows();
    let fit = button(&h, bars[1], '+');
    h.click(bars[1] as u16, fit);
    let fitted = h.mode_line_rows();
    assert!(fitted[1] - fitted[0] > bars[1] - bars[0], "{fitted:?}");
    assert_eq!(dividers(&h, fitted[0] + 1), [30]);
}

#[test]
fn text_keeps_off_the_divider() {
    let mut h = editing(&harness::numbered_lines(40));
    let split = button(&h, 18, '│');
    h.click(18, split);
    h.keys("h");
    // Without line numbers, a blank column after the divider; the leftmost
    // pane starts at the screen's edge.
    let row = &h.rows()[0];
    assert!(row.starts_with("line 1 "), "{row}");
    assert_eq!(&row[row.find('│').unwrap()..], "│ line 1");
    // With them, they're in its place.
    h.keys("zn");
    let row = &h.rows()[0];
    assert!(row.starts_with("  1 line 1"), "{row}");
    assert_eq!(&row[row.find('│').unwrap()..], "│  1 line 1");
}

#[test]
fn the_mode_line_and_dividers_show_the_current_pane() {
    use zilch_core::Style;
    let mut h = Harness::empty(100, 20);
    h.editor.set_min_pane_columns(10);
    h.files.insert("a.md".into(), b"# A\n".to_vec());
    h.open("a.md");
    let split = button(&h, 18, '│');
    h.click(18, split);
    h.keys("h");
    h.keys("ppbp");
    // a.md | preview | a.md, the preview current, all as wide (the user's,
    // 2026-12-30).
    assert_eq!(dividers(&h, 0), [33, 67]);
    let style_at = |h: &Harness, row: usize, col: usize| {
        let frame = h.editor.render();
        let span = frame.rows[row]
            .spans
            .iter()
            .rev()
            .find(|s| s.col as usize <= col);
        span.unwrap().style
    };
    let lit = |h: &Harness| {
        let divider = |col| style_at(h, 0, col) == Style::CurrentDivider;
        // The `┴` where a divider meets it is the divider's, lit as it is.
        let bar = |col| {
            matches!(
                style_at(h, 18, col),
                Style::ModeLine | Style::CurrentDivider
            )
        };
        // The gaps before and between the window's buttons are the
        // rightmost pane's, as the rest of its part is.
        let first = button(h, 18, '—') as usize - 1;
        assert_eq!(bar(first - 1), bar(first + 3), "between the buttons");
        (
            [divider(33), divider(67)],
            [bar(15), bar(33), bar(50), bar(67), bar(80), bar(first - 1)],
        )
    };
    // The dividers beside the preview, and its part of the mode line, with
    // `Preview` under it.
    assert!(h.rows()[18].contains("┴ R   Preview "), "{}", h.rows()[18]);
    let preview = h.rows()[18].find("Preview").unwrap();
    let preview = h.rows()[18][..preview].chars().count() + 1;
    assert_eq!(
        lit(&h),
        ([true, true], [false, true, true, true, false, false])
    );
    // A button, as names are in `default`.
    assert_eq!(style_at(&h, 18, preview), Style::ModeLineButton);
    // Clicking the mode line under a pane makes it current: the right one.
    h.click(18, 80);
    assert_eq!(h.cursor().0, 69);
    assert_eq!(
        lit(&h),
        ([false, true], [false, false, false, true, true, true])
    );
    // `Preview` isn't lit when its pane isn't current.
    assert_eq!(style_at(&h, 18, preview), Style::OtherModeLineButton);
    h.click(18, 5);
    assert_eq!(h.cursor().0, 0);
    assert_eq!(
        lit(&h),
        ([true, false], [true, true, false, false, false, false])
    );
}

#[test]
fn the_current_pane_can_be_squashed_too() {
    let mut h = editing(&harness::numbered_lines(40));
    let split = button(&h, 18, '│');
    h.click(18, split);
    h.keys("h");
    // In the left pane, its divider dragged to the screen's edge: it's
    // squashed, and the right one, which has its columns, is current.
    h.keys("pp5xj");
    drag(&mut h, 5, 30, 0);
    assert_eq!(dividers(&h, 0), [0]);
    assert_eq!(h.cursor(), (2, 0));
    // And the other way, to the last column.
    drag(&mut h, 5, 0, 59);
    assert_eq!(dividers(&h, 0), [59]);
    assert_eq!(h.cursor(), (0, 5));
}

#[test]
fn clicking_a_divider_goes_to_its_window_s_last_pane() {
    // All of it showing, so there's no scroll marker for a click there to
    // take, as a click in its column does.
    let mut h = editing(&harness::numbered_lines(5));
    let split = button(&h, 18, '│');
    h.click(18, split);
    h.keys("h");
    // Two windows, each with two panes; in the top one the left pane was
    // last used, and the lower one is current.
    h.keys("pp3xjwh");
    let bars = h.mode_line_rows();
    assert!(h.cursor().1 as usize > bars[0]);
    h.keys("<Right><Right>");
    let message = h.message();
    // A click on the top one's divider: its left pane, as it was.
    h.click(2, 30);
    assert_eq!(h.cursor(), (0, 3));
    assert_eq!(h.message(), message);
    // On the current window's, nothing changes.
    h.click(2, 30);
    assert_eq!(h.cursor(), (0, 3));
}

#[test]
fn each_pane_has_its_own_r_and_star() {
    use zilch_core::Style;
    let mut h = Harness::new(80, 20, &harness::numbered_lines(40));
    h.editor.set_min_pane_columns(10);
    let split = button(&h, 18, '│');
    h.click(18, split);
    h.keys("h");
    let line = h.screen().lines().nth(18).unwrap().to_string();
    assert!(line.starts_with(" C   *   test.txt "), "{line}");
    assert!(
        line[line.find('┴').unwrap()..].starts_with("┴ C   *   test.txt "),
        "{line}"
    );
    // What a button at the left pane's columns and the right's says, and
    // whether it's bright.
    let button = |h: &Harness, col: u16| {
        let frame = h.editor.render();
        let span = frame.rows[18].spans.iter().find(|s| s.col == col).cloned();
        let span = span.expect("a button");
        let bright = matches!(
            span.style,
            Style::ModeLineButton | Style::OtherModeLineButton
        );
        (span.text, bright)
    };
    let both = |h: &Harness, col: u16| (button(h, col), button(h, 41 + col));
    let c = (" C ".to_string(), true);
    let r = (" R ".to_string(), true);
    let star = |lit| (" * ".to_string(), lit);
    assert_eq!(both(&h, 0), (c.clone(), c.clone()));
    assert_eq!(both(&h, 4), (star(false), star(false)));
    // The left pane's `C`, from the right pane: the left one is current, and
    // the buffer readonly, which both show.
    assert_eq!(h.cursor().0, 42);
    h.click(18, 1);
    assert_eq!(h.cursor().0, 0);
    assert_eq!(both(&h, 0), (r.clone(), r.clone()));
    h.click(18, 42);
    assert_eq!(h.cursor().0, 42);
    assert_eq!(both(&h, 0), (c.clone(), c));
    // Changed: both `*`s are bright.
    h.keys("`x<Esc>");
    assert_eq!(both(&h, 4), (star(true), star(true)));
}

/// A narrow pane shows its name first, as a pane can show a buffer of its
/// own, then its own `×`, then its `│`, and only then its `R` and `*`; but
/// the current one keeps its mode's letter, before the name (the user's,
/// 2026-12-28: the `R` and `*` came first, and narrow panes lost their
/// names, `│` and `×`).
#[test]
fn a_narrow_pane_shows_its_name_then_its_close_button() {
    let mut h = Harness::new(100, 20, &harness::numbered_lines(40));
    h.editor.set_min_pane_columns(4);
    let own_split = |h: &Harness| h.rows()[18].chars().position(|c| c == '│').unwrap() as u16;
    for _ in 0..3 {
        let split = own_split(&h);
        h.click(18, split);
        h.keys("h");
    }
    // Panes of 11 columns, 12 (the current one, with its letter and no room
    // for its `×`), 23 and the rest.
    let line = h.rows()[18].clone();
    assert!(
        line.starts_with("test.t    × ┴ C   test.t ┴ C   *   test.t   │   × ┴"),
        "{line}"
    );
    // The `×` closes its own pane, the next one having its columns.
    let close = line.chars().position(|c| c == '×').unwrap() as u16;
    h.click(18, close);
    assert!(
        h.rows()[18].starts_with("<C> test.tx        │   × ┴ C   *   test.t   │   × ┴"),
        "{}",
        h.rows()[18]
    );
    // The current pane at the right, under the window's buttons, keeps its
    // letter, and some of its name.
    let mut h = editing(&harness::numbered_lines(40));
    let split = button(&h, 18, '│');
    h.click(18, split);
    h.keys("h");
    let line = h.rows()[18].clone();
    assert!(line.contains("┴ C   tes   ≡"), "{line}");
    h.click(18, 1);
    assert!(h.rows()[18].contains("┴ test.tx   ≡"), "{}", h.rows()[18]);
}

#[test]
fn a_window_whose_right_pane_is_current_keeps_a_line() {
    let mut h = editing(&harness::numbered_lines(40));
    h.keys("wh");
    let split = button(&h, 18, '│');
    h.click(18, split);
    h.keys("h");
    // The lower window, its right pane current: the mode line above it
    // dragged down past it, a row at a time, leaves it a line, and it stays
    // so, not opening again.
    // Clear of the buttons, the name among them.
    let top = h.mode_line_rows()[0] as u16;
    h.mouse(Press, top, 24);
    for row in top + 1..=19 {
        h.mouse(Drag, row, 24);
        assert!(
            h.mode_line_rows()[0] <= 16,
            "{row}: {:?}",
            h.mode_line_rows()
        );
    }
    h.mouse(Release, 19, 24);
    assert_eq!(h.mode_line_rows(), [16, 18]);
    assert_eq!(h.cursor(), (32, 17));
    // `+` fits it to its current pane's text, and `-` puts it back.
    let fit = button(&h, 18, '+');
    h.click(18, fit);
    assert_eq!(h.mode_line_rows(), [0, 18]);
    let back = button(&h, 18, '-');
    h.click(18, back);
    assert_eq!(h.mode_line_rows(), [16, 18]);
}

#[test]
fn return_in_a_preview_goes_to_the_pane_it_follows() {
    let mut h = Harness::empty(80, 20);
    h.editor.set_min_pane_columns(10);
    let text: String = (1..=9).map(|i| format!("Line {i}.\n\n")).collect();
    h.files.insert("a.md".into(), text.into_bytes());
    h.open("a.md");
    let split = button(&h, 18, '│');
    h.click(18, split);
    h.keys("h");
    // The right pane, a few lines down, previewed: left | right | preview.
    h.keys("6xj");
    h.keys("bp");
    // All as wide, as a preview makes them (the user's, 2026-12-30).
    assert_eq!(dividers(&h, 0), [26, 53]);
    h.keys("^M");
    // Back in the right pane, at its place, not the leftmost one's.
    assert_eq!(h.cursor(), (28, 6));
}

#[test]
fn other_files_from_a_window_with_panes() {
    let mut h = Harness::empty(60, 20);
    h.editor.set_min_pane_columns(10);
    h.files.insert("a.md".into(), b"# A\n".to_vec());
    h.files.insert("b.txt".into(), b"b\n".to_vec());
    h.open("a.md");
    // From the preview beside its file, another file takes its place.
    h.keys("bp");
    assert_eq!(h.cursor().0, 32);
    h.keys("wcb.txt^M");
    assert_eq!(dividers(&h, 0), [30]);
    assert_eq!((h.text(), h.cursor()), ("b\n".into(), (32, 0)));
    assert_eq!(h.columns(0, 30)[0], "# A");
    // From the file, the preview beside it stays till it's closed.
    h.keys("pdbpppwcb.txt^M");
    assert_eq!(dividers(&h, 0), [30]);
    assert!(
        h.rows()[0].starts_with("b ") && h.rows()[0].ends_with("│ A"),
        "{}",
        h.screen()
    );
    h.keys("pnq");
    assert_eq!(dividers(&h, 0), [] as [usize; 0]);
    assert_eq!(h.rows()[0], "b");
    // A buffer in a new window below has a pane of its own, not copies of
    // the current window's.
    let split = button(&h, 18, '│');
    h.click(18, split);
    h.keys("h");
    h.keys("wba.md^M");
    let bars = h.mode_line_rows();
    assert_eq!(bars.len(), 2);
    assert_eq!(dividers(&h, 0), [30]);
    assert_eq!(dividers(&h, bars[0] + 1), [] as [usize; 0]);
    assert_eq!(h.text(), "# A\n");
}

/// A pane too narrow to split has columns from the others; closing either
/// half gives the other all its columns, as for windows.
#[test]
fn the_other_panes_make_room_for_a_split() {
    let mut h = editing(&harness::numbered_lines(40));
    h.editor.set_min_pane_columns(12);
    let split = button(&h, 18, '│');
    h.click(18, split);
    h.keys("h");
    h.click(18, split);
    h.keys("h");
    // 30 | 14 | 14, the last current: it needs 25. The nearest gives 2, to
    // its 12, and the next the other 9.
    assert_eq!(dividers(&h, 0), [30, 45]);
    h.click(18, button(&h, 18, '│'));
    h.keys("h");
    assert_eq!(dividers(&h, 0), [21, 34, 47]);
    assert_eq!(h.cursor().0, 49);
    // No room for a fifth.
    h.click(18, button(&h, 18, '│'));
    h.keys("h");
    assert!(h.message().contains("Can't split pane"), "{}", h.message());
    assert_eq!(dividers(&h, 0), [21, 34, 47]);
    h.keys("pd");
    assert_eq!(dividers(&h, 0), [21, 34]);
}

/// A middle pane split by its own `│` has columns from the panes on its
/// right first, then its left.
#[test]
fn a_middle_pane_borrows_from_the_right_first() {
    let mut h = Harness::new(80, 20, &harness::numbered_lines(40));
    h.editor.set_min_pane_columns(15);
    h.click(18, button(&h, 18, '│'));
    h.keys("h");
    h.tick(3000);
    h.click(18, button(&h, 18, '│'));
    h.keys("h");
    assert_eq!(dividers(&h, 0), [40, 60]);
    // The middle pane's own: it needs 31, and has 19; the last gives 4, to
    // its 15, and the first the other 8.
    let middle = h.rows()[18]
        .char_indices()
        .filter(|&(_, c)| c == '│')
        .nth(1);
    let middle = h.rows()[18][..middle.unwrap().0].chars().count() as u16;
    h.click(18, middle);
    h.keys("h");
    assert_eq!(dividers(&h, 0), [32, 48, 64]);
    assert_eq!(h.cursor().0, 50);
    h.keys("pd");
    assert_eq!(dividers(&h, 0), [32, 64]);
}

/// A pane already narrower than the least isn't narrowed further, nor
/// widened.
#[test]
fn a_narrow_pane_is_left_alone_by_a_split() {
    let mut h = editing(&harness::numbered_lines(40));
    let split = button(&h, 18, '│');
    h.click(18, split);
    h.keys("h");
    drag(&mut h, 3, 30, 4);
    assert_eq!(dividers(&h, 0), [4]);
    h.click(18, split);
    h.keys("h");
    assert_eq!(dividers(&h, 0), [4, 32]);
    h.click(18, split);
    h.keys("h");
    assert_eq!(dividers(&h, 0), [4, 32, 46]);
    // The last, of 13, needs 21: 3 from the 13 beside it, 5 from the next.
    h.click(18, split);
    h.keys("h");
    assert_eq!(dividers(&h, 0), [4, 27, 38, 49]);
}

/// The pane versions of enlarge, shrink, equalize, fit and the least width.
#[test]
fn panes_are_sized_from_the_keyboard() {
    let long = format!("{}\nshort\n", "x".repeat(40));
    let mut h = editing(&long);
    h.keys("<A-z>ph");
    let at = dividers(&h, 0)[0];
    // In the right pane: a column wider, then narrower.
    h.keys("<A-z>pe");
    assert_eq!(dividers(&h, 0), [at - 1]);
    h.keys("<A-z>ps<A-z>ps");
    assert_eq!(dividers(&h, 0), [at + 1]);
    h.keys("<A-z>pq");
    assert_eq!(dividers(&h, 0), [at]);
    // Fitted: the 40 columns, the blank one before them, and one for the
    // cursor after the line.
    h.keys("<A-z>pf");
    assert_eq!(dividers(&h, 0), [60 - 42 - 1]);
    h.keys("<A-z>pq");
    // Kept: the left pane, at its width, isn't pushed narrower.
    h.keys("<A-z>pp<A-z>p#");
    assert!(
        h.message()
            .starts_with("Pane width will not be pushed below")
    );
    h.keys("<A-z>pn<A-z>pe");
    assert_eq!(dividers(&h, 0), [at]);
    assert_eq!(h.message(), "Can't enlarge pane!");
    // With no other pane, they say so.
    h.keys("<A-z>po<A-z>pe");
    assert_eq!(h.message(), "No other pane!");
}

/// Next and previous window go window to window, each to the pane last used in it;
/// the pane menu's `n` and `p` between panes.
#[test]
fn windows_and_panes_are_stepped_through_apart() {
    let mut h = editing(&harness::numbered_lines(40));
    h.keys("<A-z>wh<A-z>wp<A-z>ph");
    // The top window's right pane; down and back up, to it again.
    let right = h.cursor();
    h.keys("<A-z>wn");
    assert!(h.cursor().1 > 9, "{:?}", h.cursor());
    h.keys("<A-z>wn");
    assert_eq!(h.cursor(), right);
    h.keys("<A-z>wp<A-z>wp");
    assert_eq!(h.cursor(), right);
    // Between the panes, round.
    h.keys("<A-z>pn");
    assert_eq!(h.cursor().0, 0);
    h.keys("<A-z>pn");
    assert_eq!(h.cursor(), right);
    h.keys("<A-z>pp<A-z>wn<A-z>wp");
    assert_eq!(h.cursor().0, 0);
}

/// A pane too narrow for its line numbers drops them, rather than drawing
/// them over the next pane; and one column is left for a line's `$`, not
/// spent on the blank before a pane's text.
#[test]
fn a_narrow_pane_drops_its_gutter() {
    let long = "a line too long for a pane of one column\n\n";
    let mut h = Harness::empty(60, 14);
    h.files.insert("a.md".into(), long.repeat(6).into_bytes());
    h.open("a.md");
    h.keys("znbp");
    h.finish_work();
    let at = dividers(&h, 0)[0] as u16;
    // The preview to the right edge but one: a `$` on its rows of text.
    drag(&mut h, 2, at, 58);
    assert_eq!(dividers(&h, 0), [58]);
    let ends: String = (0..12)
        .filter_map(|r| h.rows()[r].chars().nth(59))
        .collect();
    assert!(ends.contains('$'), "{}", h.screen());
    // And all the way left: no numbers through the preview.
    drag(&mut h, 2, 58, 0);
    assert_eq!(dividers(&h, 0), [0]);
    for row in &h.rows()[..12] {
        assert!(!row.chars().any(|c| c.is_ascii_digit()), "{}", h.screen());
    }
}

/// A divider is part of the scroll column of the pane to its left: first
/// up or down, it drags its marker, first sideways, it's the divider, and a
/// click takes the pane to that place (the user's, 2026-12-31).
#[test]
fn a_divider_is_part_of_the_scroll_column_to_its_left() {
    let mut h = editing(&harness::numbered_lines(100));
    let split = button(&h, 18, '│');
    h.click(18, split);
    h.keys("h");
    let at = dividers(&h, 0)[0] as u16;
    let left = |h: &Harness| h.columns(0, at as usize)[0].trim().to_string();
    assert_eq!(left(&h), "line 1");
    // Up or down: the left pane's marker, from the press.
    h.mouse(Press, 2, at);
    h.mouse(Drag, 9, at);
    h.mouse(Release, 9, at);
    let dragged = left(&h);
    assert_ne!(dragged, "line 1", "{}", h.screen());
    assert_eq!(dividers(&h, 0), [at as usize]);
    // A click: there, and it's current (the user's, 2026-12-31).
    h.click(3, at + 5);
    assert!(h.cursor().0 > at, "{}", h.screen());
    h.click(1, at);
    let clicked = left(&h);
    assert_ne!(clicked, dragged, "{}", h.screen());
    assert!(h.cursor().0 < at, "{}", h.screen());
    // Sideways: the divider moves, and the lines stay.
    drag(&mut h, 5, at, at - 5);
    assert_eq!(dividers(&h, 0), [at as usize - 5]);
    let narrower = h.columns(0, at as usize - 5)[0].trim().to_string();
    assert_eq!(narrower, clicked, "{}", h.screen());
    // A click in the left pane's scroll column: there, and it's current.
    h.click(3, at + 5);
    assert!(h.cursor().0 > at - 5, "{}", h.screen());
    h.click(12, at - 6);
    assert_ne!(h.columns(0, at as usize - 5)[0].trim(), clicked);
    assert!(h.cursor().0 < at - 5, "{}", h.screen());
}
