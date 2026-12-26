//! New: the find box at the top of the window, in `new` (find.rs).

mod harness;

use harness::Harness;
use zilch_core::Style;

fn open(text: &str) -> Harness {
    let mut h = Harness::empty(80, 8);
    h.files.insert("a.txt".into(), text.as_bytes().to_vec());
    h.open("a.txt");
    let source = zilch_core::md_bindings::built_in("new").expect("new");
    h.editor.load_markdown_bindings("new", source);
    h
}

/// The window's rows, a character for each column of the text: `S` where
/// it's selected, `F` a match highlighted, `.` the rest.
fn marks(h: &Harness, rows: usize) -> Vec<String> {
    let frame = h.editor.render();
    frame.rows[..rows]
        .iter()
        .map(|r| {
            let mut s = String::new();
            for span in &r.spans {
                while s.len() < span.col as usize {
                    s.push('.');
                }
                let c = match span.style {
                    Style::Selected => 'S',
                    Style::Found(_) => 'F',
                    _ => '.',
                };
                s.extend(span.text.chars().map(|_| c));
            }
            s.trim_end_matches('.').chars().take(22).collect()
        })
        .collect()
}

/// Where the box starts: 58 columns wide, on 80.
const LEFT: usize = 22;

/// The box, from its left.
fn find_box(h: &Harness, row: usize) -> String {
    let line = h.screen().lines().nth(row).unwrap_or("").to_string();
    line.chars().skip(LEFT).collect()
}

#[test]
fn it_searches_as_you_type_and_counts() {
    let mut h = open("one foo\ntwo foo\nfoo three\n");
    h.keys("^F");
    // Empty at first: nothing searched for yet.
    assert_eq!(find_box(&h, 0).trim(), "Aa |ab| .* Sel  ↑   ↓");
    h.keys("fo");
    assert_eq!(
        find_box(&h, 0),
        " fo                   1 of 3        Aa |ab| .* Sel  ↑   ↓"
    );
    assert_eq!(marks(&h, 3), ["....SS", "....FF", "FF"]);
    // The cursor's in the box, after what's typed.
    assert_eq!(h.cursor(), (25, 0));
    h.keys("x");
    assert!(find_box(&h, 0).contains("No results"));
    assert_eq!(marks(&h, 3), ["", "", ""]);
    // The keys, on the message line.
    assert!(h.message().is_empty());
    assert!(
        h.screen()
            .lines()
            .last()
            .unwrap()
            .starts_with("Return next, ^\\ previous")
    );
}

#[test]
fn return_goes_on_round_past_the_end_and_back() {
    let mut h = open("one foo\ntwo foo\nfoo three\n");
    h.keys("^Ffoo");
    assert!(find_box(&h, 0).contains("1 of 3"));
    h.keys("<Return>");
    assert!(find_box(&h, 0).contains("2 of 3"));
    assert_eq!(marks(&h, 3), ["....FFF", "....SSS", "FFF"]);
    h.keys("<F3><Return>");
    assert!(find_box(&h, 0).contains("1 of 3"));
    h.keys("^\\");
    assert!(
        find_box(&h, 0).contains("3 of 3"),
        "{} {}",
        find_box(&h, 0),
        h.message()
    );
    h.keys("<A-Return>");
    assert!(find_box(&h, 0).contains("2 of 3"));
    // Esc closes it, the match still selected; F3 goes on from it, the
    // way the box last went.
    h.keys("<Esc>");
    assert_eq!(h.screen().lines().next(), Some("one foo"));
    assert_eq!(marks(&h, 3), ["", "....SSS", ""]);
    h.keys("<F3>");
    assert_eq!(marks(&h, 3), ["....SSS", "", ""]);
    // Opened again, it starts with the match, selected.
    h.keys("^F");
    assert!(find_box(&h, 0).starts_with(" foo "));
    assert!(find_box(&h, 0).contains("1 of 3"));
    h.keys("t");
    assert!(find_box(&h, 0).starts_with(" t "));
}

#[test]
fn toggles_change_what_matches() {
    let mut h = open("Foo food foo\n");
    h.keys("^Ffoo");
    assert!(find_box(&h, 0).contains("1 of 3"));
    h.keys("<A-c>");
    assert!(find_box(&h, 0).contains("1 of 2"));
    assert_eq!(marks(&h, 1), ["....SSS..FFF"]);
    h.keys("<A-o>");
    assert!(find_box(&h, 0).contains("1 of 1"));
    h.keys("<A-c><A-w>");
    assert!(find_box(&h, 0).contains("1 of 3"));
    // A regular expression.
    h.keys("<A-o>^U<A-x>fo+d?\\\\b");
    assert!(find_box(&h, 0).contains("1 of 3"), "{}", find_box(&h, 0));
    h.keys("(");
    assert!(find_box(&h, 0).contains("Not a regex"));
    assert!(h.message().starts_with("Can't search for that"));
}

#[test]
fn a_selection_of_lines_is_where_it_looks() {
    let mut h = open("foo\nfoo a\nfoo b\nfoo\n");
    h.keys("<Down><S-Down><S-Down>^F");
    assert_eq!(find_box(&h, 0).trim(), "Aa |ab| .* Sel  ↑   ↓");
    h.keys("foo");
    assert!(find_box(&h, 0).contains("1 of 2"));
    assert_eq!(marks(&h, 4), ["", "SSS", "FFF", ""]);
    h.keys("<Return><Return>");
    assert!(find_box(&h, 0).contains("1 of 2"));
    // Alt+L: everywhere, and back.
    h.keys("<A-l>");
    assert!(find_box(&h, 0).contains("of 4"));
    h.keys("<A-l>");
    assert!(find_box(&h, 0).contains("1 of 2"));
}

#[test]
fn it_takes_a_row_of_its_own_rather_than_hide_text() {
    let long = "x".repeat(40);
    let mut h = open(&format!("{long}\nfoo\n"));
    h.keys("^Ffoo");
    let screen = h.screen();
    let rows: Vec<&str> = screen.lines().collect();
    assert!(rows[0].starts_with(&" ".repeat(LEFT)));
    assert_eq!(rows[1], long);
    assert_eq!(rows[2], "foo");
    h.keys("<Esc>");
    assert_eq!(h.screen().lines().next(), Some(long.as_str()));
}

#[test]
fn a_click_turns_a_toggle() {
    let mut h = open("Foo foo\n");
    h.keys("^Ffoo");
    assert!(find_box(&h, 0).contains("1 of 2"));
    let at = LEFT as u16 + find_box(&h, 0).find("Aa").unwrap() as u16;
    h.click(0, at);
    assert!(find_box(&h, 0).contains("1 of 1"));
    // A click in the text closes it.
    h.click(0, 1);
    assert_eq!(h.screen().lines().next(), Some("Foo foo"));
}

#[test]
fn sel_says_what_to_do_with_no_lines_selected() {
    let mut h = open("foo\n");
    h.keys("^Ffoo<A-l>");
    assert_eq!(
        h.message(),
        "Nothing to look in: select the lines first, then open the find box."
    );
}

#[test]
fn the_keys_that_find_step_through_it() {
    let mut h = open("foo\nfoo\nfoo\nfoo\n");
    h.keys("^Ffoo^F");
    assert!(find_box(&h, 0).contains("2 of 4"));
    h.keys("^\\^\\");
    assert!(find_box(&h, 0).contains("4 of 4"));
    // F3 the way it last went, back; Return forward.
    h.keys("<F3>");
    assert!(find_box(&h, 0).contains("3 of 4"));
    h.keys("<Return><F3>");
    assert!(find_box(&h, 0).contains("1 of 4"));
    // At other questions ^F is still the cursor's.
    h.keys("<Esc>^Rab<Left>^Fc");
    assert_eq!(h.screen().lines().last(), Some("Old string? abc"));
}

#[test]
fn its_buttons_and_what_is_typed_take_clicks() {
    let mut h = open("foo\nfoo\nfoo\n");
    h.keys("^Ffoo");
    let at = |h: &Harness, s: &str| {
        let b = find_box(h, 0);
        (LEFT + b[..b.find(s).unwrap()].chars().count()) as u16
    };
    // The arrows are buttons, blocks of three columns, as a mode line's.
    let row = &h.editor.render().rows[0].spans;
    let styled = |style| -> String {
        row.iter()
            .filter(|s| s.style == style)
            .map(|s| s.text.as_str())
            .collect()
    };
    assert_eq!(styled(Style::FindButton), " ↑  ↓ ");
    let gap = row.iter().position(|s| s.text == "↑").unwrap() + 2;
    assert_eq!(row[gap].style, Style::FindBox);
    // The last, at the right edge.
    assert_eq!(row.last().unwrap().style, Style::FindButton);
    // Each takes the spaces either side of its arrow.
    let down = at(&h, "↓");
    h.click(0, down + 1);
    assert!(find_box(&h, 0).contains("2 of 3"));
    h.click(0, down - 1);
    assert!(find_box(&h, 0).contains("3 of 3"));
    let up = at(&h, "↑");
    h.click(0, up - 1);
    h.click(0, up);
    h.click(0, up + 1);
    assert!(find_box(&h, 0).contains("3 of 3"));
    // A toggle, the space after it too.
    let sel = at(&h, "Sel");
    h.click(0, sel + 3);
    assert!(
        h.message().starts_with("Nothing to look in"),
        "{}",
        h.message()
    );
    // Between the f and the o: typing goes there.
    h.click(0, LEFT as u16 + 2);
    h.keys("x");
    assert!(find_box(&h, 0).starts_with(" fxoo "));
    // No ×: a click in the text closes it.
    assert!(!find_box(&h, 0).contains('×'));
    h.click(2, 0);
    assert_eq!(h.screen().lines().next(), Some("foo"));
}

#[test]
fn an_empty_match_shows_where_it_is() {
    let mut h = open("ab cd\n");
    h.keys("^F<A-x>\\\\b");
    assert!(find_box(&h, 0).contains("1 of 4"), "{}", find_box(&h, 0));
    assert_eq!(marks(&h, 1), ["S"]);
    h.keys("<Return>");
    assert_eq!(marks(&h, 1), ["..S"]);
    // At the end of the line, a space.
    h.keys("<Return><Return>");
    assert_eq!(marks(&h, 1), [".....S"]);
    // Without .*, \ quotes the next key, as at other questions.
    h.keys("<A-x>^U\\\\\\\\");
    assert!(find_box(&h, 0).starts_with(" \\ "), "{}", find_box(&h, 0));
}

#[test]
fn esc_gives_back_the_lines_unless_it_went_somewhere() {
    let mut h = open("foo\nfoo a\nfoo b\nfoo\n");
    h.keys("^Ffoo<Esc><C-Home>");
    // The last search finds one in them; Esc at once gives them back.
    h.keys("<Down><S-Down><S-Down>^F<Esc>");
    assert_eq!(marks(&h, 4), ["", "SSSSS", "SSSSS", ""]);
    // Gone to one, it's that.
    h.keys("^F<Return><Esc>");
    assert_eq!(marks(&h, 4), ["", "", "SSS", ""]);
}

#[test]
fn the_selection_it_looks_in_lasts_in_another_window() {
    let scoped = |h: &Harness| {
        let rows = h.editor.render().rows;
        rows.iter()
            .filter(|r| {
                r.spans
                    .iter()
                    .any(|s| matches!(s.style, Style::SearchScope(_)))
            })
            .count()
    };
    let mut h = open("foo\nfoo a\nfoo b\nfoo\n");
    h.keys("<C-A-w>s<Down><S-Down><S-Down>^Ffoo<Esc>");
    assert_eq!(scoped(&h), 2);
    h.keys("<A-N>");
    assert_eq!(scoped(&h), 2);
    h.keys("<A-N><F3>");
    assert_eq!(scoped(&h), 2);
}
