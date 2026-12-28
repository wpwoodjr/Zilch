//! Screen rows: wrapping long lines, sliding the cursor's line sideways,
//! and line numbers (rows.rs).

mod harness;

use harness::Harness;

/// The window's rows (without the mode and message lines).
fn rows(h: &Harness) -> Vec<String> {
    let mut r = h.rows();
    let n = r.len();
    r.truncate(n - 2);
    r
}

#[test]
fn text_wraps_after_a_space() {
    let h = Harness::new(20, 6, "one two three four five six seven\nx\n");
    assert_eq!(rows(&h)[..3], ["one two three four", "five six seven", "x"]);
}

/// End stops at a row's end first; the Macros menu's e goes to the line's
/// end, from anywhere in it, as its h to the start.
#[test]
fn the_macros_menu_goes_to_the_whole_line_s_ends() {
    let mut h = Harness::new(20, 6, "one two three four five six seven\nx\n");
    h.keys("<End>");
    assert_eq!(h.cursor().1, 0);
    for start in ["<C-Home>", "<C-Home><A-3><Right>", "<C-Home><Down><Right>"] {
        h.keys(&format!("{start}xe"));
        assert_eq!(h.cursor(), (14, 1), "{start}");
        h.keys("xh");
        assert_eq!(h.cursor(), (0, 0), "{start}");
    }
}

#[test]
fn up_and_down_go_by_rows() {
    let mut h = Harness::new(20, 6, "one two three four five six seven\nx\n");
    // The Macros menu's j and k go by lines, to their start.
    h.keys("<Right>xj");
    assert_eq!(h.cursor(), (0, 2));
    h.keys("xk");
    assert_eq!(h.cursor(), (0, 0));
    // Down and Up keep to the column, row by row.
    h.keys("<Down><A-6><Right>");
    assert_eq!(h.cursor(), (6, 1));
    h.keys("<Down>");
    assert_eq!(h.cursor(), (1, 2));
    h.keys("<Up>");
    assert_eq!(h.cursor(), (6, 1));
}

#[test]
fn a_list_item_wraps_under_its_text() {
    let mut h = Harness::empty(24, 6);
    h.files.insert(
        "r.md".into(),
        b"- a list item that is long enough to wrap twice over\n".to_vec(),
    );
    h.open("r.md");
    assert_eq!(
        rows(&h)[..3],
        [
            "- a list item that is",
            "  long enough to wrap",
            "  twice over"
        ]
    );
}

#[test]
fn a_line_taller_than_the_window_scrolls_by_rows() {
    let long: String = (0..30).map(|i| format!("w{i} ")).collect();
    let mut h = Harness::new(12, 4, &format!("{long}\nend\n"));
    h.bind(&["goto_last_lines_of_file <F5>"]);
    assert_eq!(rows(&h), ["w0 w1 w2", "w3 w4 w5"]);
    h.keys("<Down><Down><Down><Down><Down>");
    assert_eq!(
        (rows(&h), h.cursor()),
        (vec!["w12 w13".into(), "w14 w15".into()], (0, 1))
    );
    h.keys("<C-Up>");
    assert_eq!(rows(&h), ["w9 w10 w11", "w12 w13"]);
    h.keys("<F5>");
    assert_eq!(
        (rows(&h), h.cursor()),
        (vec!["w28 w29".into(), "end".into()], (0, 0))
    );
}

/// The original's insert mode, splitting the line at the cursor
/// (`insert=split`), as `default`'s doesn't.
fn split_insert(h: &mut Harness) {
    h.bind_markdown("%define 1 insert write indicator=I insert=split exit=control\n");
}

#[test]
fn insert_mode_shows_the_rest_of_the_line_from_the_cursor_and_wraps_it() {
    let mut h = Harness::new(20, 5, "alpha beta gamma delta epsilon\n");
    split_insert(&mut h);
    h.keys("<A-8><Right>`X");
    assert_eq!(
        rows(&h),
        ["alpha beX", "         ta gamma", "delta epsilon"]
    );
    assert_eq!(h.cursor(), (9, 0));
}

#[test]
fn code_doesnt_wrap_and_wu_turns_it_on() {
    let mut h = Harness::empty(20, 5);
    h.files.insert(
        "m.rs".into(),
        b"fn main() { let x = 1; let y = 2; }\n".to_vec(),
    );
    h.open("m.rs");
    assert_eq!(rows(&h)[0], "fn main() { let x =$");
    h.keys("bw");
    assert_eq!(h.message(), "Long lines wrap.");
    assert_eq!(rows(&h)[..2], ["fn main() { let x", "= 1; let y = 2; }"]);
}

#[test]
fn line_numbers_on_a_lines_first_row() {
    let mut h = Harness::new(20, 6, "one two three four five six seven\nx\n");
    h.keys("<Down><A-6><Right>");
    h.keys("zn");
    assert_eq!(h.message(), "Line numbers on.");
    assert_eq!(
        rows(&h),
        [
            "  1 one two three",
            "    four five six",
            "    seven",
            "  2 x"
        ]
    );
    // The cursor stays on the same character ("i" of "six").
    assert_eq!(h.cursor(), (15, 1));
    // A click goes past the numbers.
    h.click(3, 4);
    assert_eq!(h.cursor(), (4, 3));
    h.keys("zn");
    assert_eq!(h.message(), "Line numbers off.");
    assert_eq!(rows(&h)[0], "one two three four");
}

#[test]
fn a_sliding_line_keeps_its_number() {
    let mut h = Harness::empty(16, 5);
    h.files
        .insert("m.rs".into(), b"let total = first + second;\n".to_vec());
    h.open("m.rs");
    h.keys("zn");
    assert_eq!(rows(&h)[0], "  1 let total =$");
    h.keys("<End>");
    assert_eq!(rows(&h)[0], "  1 $econd;");
    assert_eq!(h.cursor(), (11, 0));
}

#[test]
fn previews_have_no_numbers_and_dont_wrap() {
    let mut h = Harness::empty(40, 12);
    h.files.insert("a.md".into(), b"# A\n\nText.\n".to_vec());
    h.open("a.md");
    h.keys("znbp");
    let r = rows(&h);
    assert!(r[0].starts_with("  1 # A"), "{r:?}");
    assert!(r.iter().any(|row| row == "A"), "{r:?}");
}

#[test]
fn a_session_keeps_wrapping_and_line_numbers() {
    let mut h = Harness::new(20, 6, "one two three four five six seven\n");
    h.keys("bwzn");
    let s = h.editor.session().unwrap();
    let mut h2 = Harness::empty(20, 6);
    h2.files.insert(
        "test.txt".into(),
        b"one two three four five six seven\n".to_vec(),
    );
    h2.editor.restore_session(&s, false);
    h2.service();
    assert_eq!(rows(&h2)[0], "  1 one two three f$");
}

#[test]
fn a_slid_line_moves_only_when_the_cursor_leaves_it() {
    let mut h = Harness::empty(20, 5);
    let line: String = (0..12).map(|i| format!("w{i} ")).collect();
    h.files
        .insert("m.rs".into(), format!("{line}\n").into_bytes());
    h.open("m.rs");
    // To the end: slid, the end shown.
    h.keys("<End>");
    let slid = rows(&h)[0].clone();
    assert_eq!((slid.as_str(), h.cursor()), ("$9 w10 w11", (11, 0)));
    // A click on the first character after the `$`: the line stays put.
    h.click(0, 1);
    assert_eq!((rows(&h)[0].clone(), h.cursor()), (slid.clone(), (1, 0)));
    // So does moving within it.
    h.keys("<A-5><Right>");
    assert_eq!((rows(&h)[0].clone(), h.cursor()), (slid.clone(), (6, 0)));
    // Past the `$`: it slides back half a row.
    h.keys("<A-6><Left>");
    assert_ne!(rows(&h)[0], slid);
    assert_eq!(h.cursor().0, 9);
}

#[test]
fn insert_mode_at_a_lines_start_numbers_it_once() {
    let mut h = Harness::new(20, 6, "first line\nsecond line\n");
    split_insert(&mut h);
    h.keys("znxj`");
    assert_eq!(
        rows(&h),
        ["  1 first line", "  2", "    second line", "  3"]
    );
}

/// The slide of a long line doesn't stay for the next: one that fits shows
/// whole, a longer one from as near its start as shows the cursor.
#[test]
fn going_from_a_slid_line_shows_the_next_whole() {
    let long = |n: usize| "0123456789".repeat(n);
    let text = format!(
        "{}\nthis one is not too long\n{}\n{}\n",
        long(20),
        long(8),
        &long(6)[..59]
    );
    let mut h = Harness::with_bytes(60, 12, text.as_bytes());
    h.keys("bw<End>");
    assert!(h.rows()[0].starts_with('$'));
    let at = h.cursor();
    h.keys("<Down>");
    assert_eq!(h.rows()[1], "this one is not too long");
    assert_eq!(h.cursor(), (24, 1));
    // Going on to a line of 80: most of it shows, not just its end.
    h.keys("<Up>");
    assert_eq!(h.cursor(), at);
    h.keys("<Down><Down>");
    assert_eq!(h.rows()[2].len(), 80 - 29);
    assert_eq!(h.cursor(), (80 - 29, 2));
    // One that just fits, with the cursor after its end.
    h.keys("<Down>");
    assert_eq!(h.rows()[3], long(6)[..59]);
    assert_eq!(h.cursor(), (59, 3));
}
