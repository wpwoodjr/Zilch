//! New: the find box at the top of the window, in `default` (find.rs).

mod harness;

use harness::Harness;
use zilch_core::Style;

fn open(text: &str) -> Harness {
    let mut h = Harness::empty(80, 8);
    h.files.insert("a.txt".into(), text.as_bytes().to_vec());
    h.open("a.txt");
    let source = zilch_core::md_bindings::built_in("default").expect("default");
    h.editor.load_markdown_bindings("default", source);
    // Files start in control mode: these tests type.
    h.keys("<Esc>");
    h
}

/// The window's rows, a character for each column of the text: `S` where
/// it's selected, `F` a match highlighted, `G` what was replaced, `.` the
/// rest.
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
                    Style::Replaced(_) => 'G',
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
    // Empty at first: nothing searched for yet, the fields named dimly.
    assert_eq!(
        find_box(&h, 0).trim(),
        "Find                               Aa |ab| .* Sel  ↑   ↓"
    );
    assert!(
        find_box(&h, 1).starts_with(" Replace "),
        "{}",
        find_box(&h, 1)
    );
    assert_eq!(toggle_style(&h, 0, "Find"), Style::FindPlaceholder);
    let hint = h.screen().lines().last().unwrap_or("").to_string();
    assert!(
        hint.starts_with("Enter: next, ^R: prev, Esc: close, Alt+C: case"),
        "{hint}"
    );
    h.keys("fo");
    assert_eq!(
        find_box(&h, 0),
        " fo                         1 of 3  Aa |ab| .* Sel  ↑   ↓"
    );
    // The count on the text's own background, a column of the box before
    // and after it.
    assert_eq!(toggle_style(&h, 0, "1 of 3"), Style::FindCount);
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
            .starts_with("Enter: next, ^R: prev, Esc: close")
    );
}

#[test]
fn return_goes_on_round_past_the_end_and_back() {
    let mut h = open("one foo\ntwo foo\nfoo three\n");
    h.keys("^Ffoo");
    assert!(find_box(&h, 0).contains("1 of 3"));
    h.keys("<Enter>");
    assert!(find_box(&h, 0).contains("2 of 3"));
    assert_eq!(marks(&h, 3), ["....FFF", "....SSS", "FFF"]);
    h.keys("<F3><Enter>");
    assert!(find_box(&h, 0).contains("1 of 3"));
    // ^R back, and Return then goes back too.
    h.keys("^R");
    assert!(find_box(&h, 0).contains("3 of 3"));
    h.keys("<Enter>");
    assert!(find_box(&h, 0).contains("2 of 3"));
    // Esc closes it, the match still selected; F2 goes back from it, and
    // F3 on.
    h.keys("<Esc>");
    assert_eq!(h.screen().lines().next(), Some("one foo"));
    assert_eq!(marks(&h, 3), ["", "....SSS", ""]);
    h.keys("<F2>");
    assert_eq!(marks(&h, 3), ["....SSS", "", ""]);
    h.keys("<F3>");
    assert_eq!(marks(&h, 3), ["", "....SSS", ""]);
    h.keys("<F2>");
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
    assert!(find_box(&h, 0).trim().ends_with("Aa |ab| .* Sel  ↑   ↓"));
    h.keys("foo");
    assert!(find_box(&h, 0).contains("1 of 2"));
    assert_eq!(marks(&h, 4), ["", "SSS", "FFF", ""]);
    h.keys("<Enter><Enter>");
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
    // Both its rows: the replace row would hide it too.
    assert!(rows[0].starts_with(&" ".repeat(LEFT)));
    assert!(rows[1].starts_with(&" ".repeat(LEFT)));
    assert_eq!(rows[2], long);
    assert_eq!(rows[3], "foo");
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
    h.keys("^R^R");
    assert!(find_box(&h, 0).contains("4 of 4"));
    // F2 back, as ^R; Return the way it last went; F3 on, as ^F.
    h.keys("<F2>");
    assert!(find_box(&h, 0).contains("3 of 4"));
    h.keys("<Enter><F2>");
    assert!(find_box(&h, 0).contains("1 of 4"));
    h.keys("<F3>");
    assert!(find_box(&h, 0).contains("2 of 4"));
    h.keys("<F2>");
    assert!(find_box(&h, 0).contains("1 of 4"));
    h.keys("^F<Enter>");
    assert!(find_box(&h, 0).contains("3 of 4"));
    // At other questions ^F isn't bound: the bell, the cursor staying.
    h.keys("<Esc>^Gab<Left>^Fc");
    assert_eq!(h.screen().lines().last(), Some("Line number? acb"));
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
    // On the character after it, the others too.
    assert_eq!(marks(&h, 1), ["S.FF.F"]);
    h.keys("<Enter>");
    assert_eq!(marks(&h, 1), ["F.SF.F"]);
    // At the end of the line, a space.
    h.keys("<Enter><Enter>");
    assert_eq!(marks(&h, 1), ["F.FF.S"]);
    // Without .*, \ quotes the next key, as at other questions.
    h.keys("<A-x>^U\\\\\\\\");
    assert!(find_box(&h, 0).starts_with(" \\ "), "{}", find_box(&h, 0));
}

/// Esc leaves the match selected, the lines it looks in staying the scope,
/// even at once (until 2026-12-27 it gave them back selected).
#[test]
fn esc_leaves_the_match_selected_in_the_lines() {
    let mut h = open("foo\nfoo a\nfoo b\nfoo\n");
    h.keys("^Ffoo<Esc><C-Home>");
    // The last search finds one in them; Esc at once leaves it.
    h.keys("<Down><S-Down><S-Down>^F<Esc>");
    assert_eq!(marks(&h, 4), ["", "SSS", "", ""]);
    // Gone to one, it's that.
    h.keys("^F<Enter><Esc>");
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
    h.keys("<A-z>ws<Down><S-Down><S-Down>^Ffoo<Esc>");
    assert_eq!(scoped(&h), 2);
    h.keys("<A-z>wn");
    assert_eq!(scoped(&h), 2);
    h.keys("<A-z>wn<F3>");
    assert_eq!(scoped(&h), 2);
}

// ---- The replace row ---------------------------------------------------------

/// The screen column where `s` is in the box's row `row`.
fn box_col(h: &Harness, row: usize, s: &str) -> u16 {
    let b = find_box(h, row);
    (LEFT + b[..b.find(s).unwrap()].chars().count()) as u16
}

/// The style of the toggle `label` in the box's row `row`.
fn toggle_style(h: &Harness, row: usize, label: &str) -> Style {
    let spans = &h.editor.render().rows[row].spans;
    spans.iter().find(|s| s.text.contains(label)).unwrap().style
}

#[test]
fn the_replace_row_is_always_there_and_tab_goes_between() {
    let mut h = open("one cat\ntwo\n");
    h.keys("^F");
    assert!(
        find_box(&h, 1)
            .trim_end()
            .ends_with(" AB  Once   Next   All"),
        "{}",
        find_box(&h, 1)
    );
    // Keep case is on at first.
    assert_eq!(toggle_style(&h, 1, "AB"), Style::FindOn);
    // Typing goes in the find field first, then Tab to the other.
    h.keys("cat");
    assert_eq!(h.cursor(), (LEFT as u16 + 4, 0));
    h.keys("<Tab>dog");
    assert_eq!(h.cursor(), (LEFT as u16 + 4, 1));
    assert!(find_box(&h, 1).starts_with(" dog "));
    let hint = h.screen().lines().last().unwrap_or("").to_string();
    assert_eq!(
        hint,
        "Enter: replace one, Alt+N: next, Alt+Enter: replace all, Alt+P: keep case, Esc:$"
    );
    // Back, and what's found is still what was typed there.
    h.keys("<S-Tab>");
    assert_eq!(h.cursor(), (LEFT as u16 + 4, 0));
    assert!(find_box(&h, 0).starts_with(" cat ") && find_box(&h, 0).contains("1 of 1"));
    // A click in the replace field goes there.
    h.click(1, LEFT as u16 + 2);
    h.keys("x");
    assert!(find_box(&h, 1).starts_with(" dxog "), "{}", find_box(&h, 1));
    // What replaced last is there from the start next time.
    h.keys("<Esc>^F");
    assert!(find_box(&h, 1).starts_with(" dxog "), "{}", find_box(&h, 1));
}

#[test]
fn return_in_the_replace_field_replaces_one_and_goes_on() {
    let mut h = open("cat Cat\nno cat\nCAT\n");
    h.keys("^Fcat<Tab>dog<Enter>");
    assert_eq!(h.text(), "dog Cat\nno cat\nCAT\n");
    assert_eq!(h.message(), "Replaced 1 of 4.");
    // The next selected, the one replaced in green.
    assert_eq!(marks(&h, 3), ["GGG.SSS", "...FFF", "FFF"]);
    // Keeping case: a capital first letter, or all capitals.
    h.keys("<Enter><Enter><Enter>");
    assert_eq!(h.text(), "dog Dog\nno dog\nDOG\n");
    assert_eq!(h.message(), "Replaced 4 of 4. None left.");
    assert_eq!(marks(&h, 3), ["GGG.GGG", "...GGG", "GGG"]);
    // Gone on from the fields: ^Z and ^Y are the text's.
    h.keys("^Z");
    assert_eq!(h.text(), "dog Dog\nno dog\nCAT\n");
    // The others still green (until 2026-12-27 undo forgot them all).
    assert_eq!(marks(&h, 3), ["GGG.GGG", "...GGG", "SSS"]);
    assert_eq!(h.message(), "Replaced 3 of 4.");
    h.keys("^Y");
    assert_eq!(h.text(), "dog Dog\nno dog\nDOG\n");
    // Typed in a field, they're the field's again.
    h.keys("^Z^Zs^Z");
    assert_eq!(h.text(), "dog Dog\nno cat\nCAT\n");
    assert!(find_box(&h, 1).starts_with(" dog "), "{}", find_box(&h, 1));
}

#[test]
fn ctrl_r_goes_back_and_so_does_replacing() {
    let mut h = open("a1 a2 a3\n");
    h.keys("<End>^Ra<Tab>b<Enter>");
    assert_eq!(h.text(), "a1 a2 b3\n");
    assert_eq!(marks(&h, 1), ["F..S..G"]);
    h.keys("<Enter><Enter>");
    assert_eq!(h.text(), "b1 b2 b3\n");
    // In the box ^F turns it forward again.
    let mut h = open("a1 a2 a3\n");
    h.keys("<End>^Ra^F<Tab>b<Enter>");
    assert_eq!(h.text(), "b1 a2 a3\n");
}

#[test]
fn all_goes_to_the_end_first_when_there_are_some_before() {
    let mut h = open("a1 a2 a3\n");
    h.keys("<Right><Right><Right>^Fa<Tab>b");
    assert!(
        find_box(&h, 1).trim_end().ends_with(" Next   End"),
        "{}",
        find_box(&h, 1)
    );
    let hint = h.screen().lines().last().unwrap_or("").to_string();
    assert!(hint.contains("Alt+Enter: replace to the end"), "{hint}");
    h.keys("<A-Enter>");
    assert_eq!(h.text(), "a1 b2 b3\n");
    assert_eq!(h.message(), "Replaced 2 of 3.");
    // Then the rest.
    assert!(
        find_box(&h, 1).trim_end().ends_with(" Next   All"),
        "{}",
        find_box(&h, 1)
    );
    h.keys("<A-Enter>");
    assert_eq!(h.text(), "b1 b2 b3\n");
    assert_eq!(h.message(), "Replaced 3 of 3.");
    // Going back, from the beginning.
    let mut h = open("a1 a2 a3\n");
    h.keys("<Right><Right><Right><Right>^Ra<Tab>b");
    assert!(
        find_box(&h, 1).trim_end().ends_with(" Next   Beg"),
        "{}",
        find_box(&h, 1)
    );
    h.click(1, box_col(&h, 1, "Beg"));
    assert_eq!(h.text(), "b1 b2 a3\n");
    assert_eq!(h.message(), "Replaced 2 of 3.");
    h.click(1, box_col(&h, 1, "All"));
    assert_eq!(h.text(), "b1 b2 b3\n");
}

/// A character typed by its code, `\351`, that the replace ends is typed
/// before it, so ^Z undoes the replace, as after any other typing (the
/// user's, 2027-01-01: in a field starting with what replaced last, it
/// undid the `é`).
#[test]
fn a_replace_that_ends_a_code_is_undone_first() {
    for end in ["<Enter>", "Once"] {
        let mut h = open("test test\n");
        h.keys("^Ftest<Tab>tests<Enter>^Z<Esc>");
        assert_eq!(h.text(), "test test\n");
        // The `\` key, then the digits.
        h.keys("^F<Tab>\\\\351");
        match end {
            "Once" => h.click(1, box_col(&h, 1, "Once") + 1),
            _ => h.keys(end),
        }
        assert_eq!(h.text(), "é test\n", "{end}");
        h.keys("^Z");
        assert_eq!(h.text(), "test test\n", "{end}");
        assert!(find_box(&h, 1).contains('é'), "{end}: {}", find_box(&h, 1));
    }
}

#[test]
fn once_and_all_replace_one_and_every_one() {
    let mut h = open("foo foo foo\n");
    h.keys("^Ffoo<Tab>x");
    h.click(1, box_col(&h, 1, "Once") + 1);
    assert_eq!(h.text(), "x foo foo\n");
    assert!(find_box(&h, 0).contains("1 of 2"), "{}", find_box(&h, 0));
    assert_eq!(marks(&h, 1), ["G.SSS.FFF"]);
    h.click(1, box_col(&h, 1, "All"));
    assert_eq!(h.text(), "x x x\n");
    assert_eq!(h.message(), "Replaced 3 of 3.");
    assert!(find_box(&h, 0).contains("No results"));
    // Each is one change, and ^Z in the box undoes them now.
    h.keys("^Z");
    assert_eq!(h.text(), "x foo foo\n");
    h.keys("^Z");
    assert_eq!(h.text(), "foo foo foo\n");
    // Not Alt+Enter in the find field: nothing's replaced from there.
    h.keys("<S-Tab><A-Enter>");
    assert_eq!(h.text(), "foo foo foo\n");
    // Not what was done before it opened.
    let mut h = open("foo\n");
    h.keys("<End>!^Ffoo<Tab>x<Enter>");
    assert_eq!(h.text(), "x!\n");
    h.keys("^Z^Z");
    assert_eq!(h.text(), "foo!\n");
    assert!(
        h.message() == "No replacements left to undo.",
        "{}",
        h.message()
    );
    // Nor redoes what wasn't undone in it.
    h.keys("^Y");
    assert_eq!(h.text(), "x!\n");
    h.keys("^Y");
    assert_eq!(h.text(), "x!\n");
    assert_eq!(h.message(), "No replacements to redo.");
    h.keys("^Z<Esc>^Z");
    assert_eq!(h.text(), "foo\n");
}

#[test]
fn groups_and_keeping_case() {
    let mut h = open("key=value\nx=1\n");
    h.keys("^F<A-x>(\\\\w+)=(\\\\w+)<Tab>$2:${1}0<A-Enter>");
    assert_eq!(h.text(), "value:key0\n1:x0\n");
    // Empty matches: not the same one again and again.
    let mut h = open("ab cd\n");
    h.keys("^F<A-x>\\\\b<Tab>|<Enter><Enter><Enter><Enter>");
    assert_eq!(h.text(), "|ab| |cd|\n");
    h.keys("<A-Enter>");
    assert_eq!(h.text(), "||ab|| ||cd||\n");
    // Without .*, as typed.
    let mut h = open("a b\n");
    h.keys("^Fa<Tab>$1<A-Enter>");
    assert_eq!(h.text(), "$1 b\n");
    // Keep case, and Alt+P turning it off.
    let mut h = open("Foo foo FOO\n");
    h.keys("^Ffoo<Tab>bar<A-Enter>");
    assert_eq!(h.text(), "Bar bar BAR\n");
    let mut h = open("Foo foo FOO\n");
    h.keys("^Ffoo<Tab>bar<A-p>");
    assert_eq!(toggle_style(&h, 1, "AB"), Style::FindBox);
    h.keys("<A-Enter>");
    assert_eq!(h.text(), "bar bar bar\n");
}

#[test]
fn it_takes_as_few_rows_as_leave_no_text_under_it() {
    // The second line reaches under the replace row: one row above is
    // enough, as the first doesn't.
    let long = "this line is long enough to reach under the box, or so";
    let mut h = open(&format!("a\n{long}\n"));
    h.keys("^F");
    assert!(h.screen().lines().nth(1).unwrap().starts_with("a "));
    assert_eq!(h.screen().lines().nth(2), Some(long));
    // Neither does: none.
    let mut h = open("a\nb\n");
    h.keys("^F");
    assert!(h.screen().lines().nth(1).unwrap().starts_with("b "));
}

#[test]
fn a_macro_that_replaces_in_the_box_undoes_in_one_step() {
    let mut h = open("a a\na a\n");
    h.keys("<A-z>x[!^Fa<Tab>b<A-Enter><Esc><A-z>x]");
    assert_eq!(h.text(), "!b b\nb b\n");
    h.keys("^Z^Z");
    assert_eq!(h.text(), "a a\na a\n");
    h.keys("<F4>");
    assert_eq!(h.text(), "!b b\nb b\n");
    h.keys("^Z");
    assert_eq!(h.text(), "a a\na a\n");
}

#[test]
fn ctrl_backslash_has_esc_come_back_there() {
    let mut h = open("a1 a2 a3 a4\n");
    h.keys("^Fa<Tab>b<Enter>");
    // At a2 now: Esc is to come back here.
    h.keys("^\\");
    assert_eq!(h.message(), "Esc comes back here.");
    h.keys("<Enter><Enter><Esc>");
    assert_eq!(h.text(), "b1 b2 b3 a4\n");
    assert_eq!(h.cursor(), (3, 0));
    // Not selected: the marks show nothing selected.
    assert_eq!(marks(&h, 1), [""]);
    // Without it, Esc leaves the match selected.
    h.keys("^Fa<Esc>");
    assert_eq!(marks(&h, 1), [".........S"]);
}

#[test]
fn a_hint_too_long_for_the_screen_ends_in_a_dollar() {
    let mut h = open("one cat\n");
    h.keys("^Fc");
    let hint = h.screen().lines().last().unwrap_or("").to_string();
    assert!(
        hint.starts_with("Enter: next, ^R: prev, Esc: close, Alt+C: case, Alt+O: word"),
        "{hint}"
    );
    assert!(hint.ends_with('$') && hint.chars().count() == 80, "{hint}");
}

#[test]
fn alt_n_and_next_go_on_without_replacing() {
    let mut h = open("a1 a2 a3\n");
    h.keys("^Fa<Tab>b<A-n><Enter>");
    assert_eq!(h.text(), "a1 b2 a3\n");
    // The button, going back: from a1 round to a3.
    h.keys("^R");
    assert!(find_box(&h, 0).contains("1 of 2"), "{}", find_box(&h, 0));
    h.click(1, box_col(&h, 1, "Next") + 1);
    assert!(find_box(&h, 0).contains("2 of 2"), "{}", find_box(&h, 0));
    h.keys("<Enter>");
    assert_eq!(h.text(), "a1 b2 b3\n");
}

/// What's typed in a field, from the box's rows.
fn field(h: &Harness, row: usize) -> String {
    find_box(h, row)
        .split("  ")
        .next()
        .unwrap_or("")
        .trim()
        .to_string()
}

/// The fields take the text's keys: what they do is searched for as
/// you type; each field keeps its own undo; Shift selects in one and
/// typing replaces it; `^D` empties one; `^C` copies what's selected,
/// leaving the box open, or with nothing selected closes it.
#[test]
fn its_fields_take_the_text_s_keys() {
    let mut h = open("foo fob\nfob\n");
    h.keys("^Ffob");
    assert!(find_box(&h, 0).contains("1 of 2"), "{}", find_box(&h, 0));
    h.keys("<Backspace>");
    assert!(find_box(&h, 0).contains("1 of 3"), "{}", find_box(&h, 0));
    h.keys("<C-Backspace>");
    assert_eq!(field(&h, 0), "Find");
    h.keys("^Zb");
    assert_eq!(field(&h, 0), "fob");
    // The replace field, with an undo of its own.
    h.keys("<Tab>xyz<S-Home>q");
    assert_eq!(field(&h, 1), "q");
    h.keys("^Z");
    assert_eq!(field(&h, 1), "xyz");
    assert_eq!(field(&h, 0), "fob");
    h.keys("<S-Tab>^D");
    assert_eq!(field(&h, 0), "Find");
    h.keys("^Z^A^C");
    assert_eq!(h.editor.buffer_text("Save").as_deref(), Some("fob"));
    assert_eq!(field(&h, 0), "fob");
    // A click in the field ends what's selected there: typing goes in.
    h.keys("^A");
    h.click(0, (LEFT + 2) as u16);
    h.keys("x");
    assert_eq!(field(&h, 0), "fxob");
    h.keys("^C");
    assert_eq!(find_box(&h, 0).trim(), "");
}

/// After a replacement, `^Z` undoes it in the text, until a field is
/// edited again, with any of the text's keys.
#[test]
fn undo_is_the_text_s_until_a_field_is_edited() {
    let mut h = open("foo foo\n");
    h.keys("^Ffoo<Tab>bar<Enter>");
    assert_eq!(h.text(), "bar foo\n");
    h.keys("^Z");
    assert_eq!(h.text(), "foo foo\n");
    // Enter replaces the one brought back again.
    h.keys("<Enter><Backspace>");
    assert_eq!(h.text(), "bar foo\n");
    assert_eq!(field(&h, 1), "ba");
    h.keys("^Z");
    assert_eq!(field(&h, 1), "bar");
    assert_eq!(h.text(), "bar foo\n");
}

/// A drag in a field selects in it.
#[test]
fn a_drag_in_a_field_selects() {
    use zilch_core::MouseKind::{Drag, Press, Release};
    let mut h = open("foobar\n");
    h.keys("^Ffoobar");
    let at = |i: usize| (LEFT + 1 + i) as u16;
    h.mouse(Press, 0, at(1));
    h.mouse(Drag, 0, at(3));
    h.mouse(Release, 0, at(4));
    h.keys("X");
    assert_eq!(field(&h, 0), "fXar");
}

/// A `\` waiting for its key shows in the field, as on the message line.
#[test]
fn a_backslash_waiting_shows_in_a_field() {
    let mut h = open("a\n");
    h.keys(r"^Fa\\");
    assert_eq!(field(&h, 0), r"a\");
    h.keys("101");
    assert_eq!(field(&h, 0), r"a\101");
    h.keys("<Right>");
    assert_eq!(field(&h, 0), "aA");
}

/// With `.*` on, `\n`, `\t` and `\\` in what replaces are a line break, a
/// tab and a `\`, as VS Code has them; without it, `\n` types a line break
/// in either field.
#[test]
fn escapes_in_what_replaces() {
    let mut h = open("a,b\n");
    h.keys(r"^F<A-x>,<Tab>\\n\\t\\\\<A-Enter>");
    assert_eq!(h.text(), "a\n\t\\b\n");
    let mut h = open("a\nb\n");
    h.keys(r"^Fa\\nb<Tab>X<A-Enter>");
    assert_eq!(h.text(), "X\n");
}

/// New: `\@` while a macro is remembered takes a sample of what to find,
/// which the box finds but the macro leaves out; it asks each time it runs.
#[test]
fn a_macro_asks_what_to_find() {
    let mut h = Harness::empty(80, 10);
    let source = zilch_core::md_bindings::built_in("default").expect("default");
    h.editor.load_markdown_bindings("default", source);
    h.files
        .insert("a.txt".into(), b"foo one\nfoo two\nfoo three\n".to_vec());
    h.open("a.txt");
    h.keys("<Esc>");
    h.keys(r"<A-z>x[^F\\@two");
    assert!(h.rows()[0].contains(" two "), "{}", h.rows()[0]);
    h.keys("<Enter><Esc>X<A-z>x]");
    assert_eq!(h.text(), "foo one\nfoo X\nfoo three\n");
    h.keys("<F4>");
    assert!(h.rows()[0].contains(" Find "), "{}", h.rows()[0]);
    h.keys("thr<Enter>");
    assert_eq!(h.text(), "foo one\nfoo X\nfoo Xee\n");
}

/// A macro of `^F`, a word, Return and Esc, run again and again in a
/// selection of several lines, goes on to the next match each time: `^F`
/// starts from the match left selected, not the scope's start (which found
/// the same match every time).
#[test]
fn a_find_macro_goes_on_in_a_selection() {
    let mut h = Harness::new(60, 10, "x the\nthe a\nthe b\nthe c\nthe d\nthe\n");
    h.keys("xj<S-Down><S-Down><S-Down><S-Down>");
    h.keys("x[^Fthe^M<Esc>x]");
    let mut seen = vec![h.editor.cursor_position()];
    for _ in 0..3 {
        h.keys("<F4>");
        seen.push(h.editor.cursor_position());
    }
    // Round the selection's matches, and back to its first: never outside.
    assert_eq!(seen, [15, 21, 27, 9]);
}

/// Lines selected when the box opens stay the scope after it closes, by
/// Esc or a click inside them, whatever it found (the user's, 2026-12-27),
/// until the cursor leaves them. A click that closes it, where it took rows
/// above the text, is on the line it was over, though the text moves up.
#[test]
fn the_scope_stays_however_the_box_closes() {
    let text = "x the\nthe a\nthe b\nthe c\nthe d\nthe\n";
    let scope = |h: &Harness| -> Vec<usize> {
        let rows = h.editor.render().rows;
        (0..6)
            .filter(|&r| {
                rows[r]
                    .spans
                    .iter()
                    .any(|s| matches!(s.style, Style::SearchScope(_)))
            })
            .collect()
    };
    for width in [60, 120] {
        // "" opens with what was looked for last, found at once.
        for typed in ["", "the", "zzz", "the^M", "<Backspace>"] {
            for click in [false, true] {
                let mut h = Harness::new(width, 12, text);
                h.keys("^Fthe<Esc><C-Home>xj<S-Down><S-Down><S-Down><S-Down>");
                h.keys(&format!("^F{typed}"));
                if click {
                    let row = h.screen().lines().position(|l| l.starts_with("the c"));
                    h.click(row.unwrap() as u16, 2);
                    assert_eq!(h.editor.cursor_position(), 20, "{width} {typed}");
                } else {
                    h.keys("<Esc>");
                }
                assert_eq!(scope(&h), [1, 2, 3, 4], "{width} {typed} {click}");
                // Out of it, by a click or a key: gone.
                match click {
                    true => h.click(0, 1),
                    false => h.keys("<C-Home>"),
                }
                assert_eq!(scope(&h), [] as [usize; 0], "{width} {typed} {click}");
            }
        }
    }
}

/// In the lines it looks in, `^F` searches from the cursor, once they're
/// no longer just selected: a click in them, and the next match after it.
#[test]
fn in_the_scope_it_searches_from_the_cursor() {
    let mut h = Harness::new(120, 12, "x the\nthe a\nthe b\nthe c\nthe d\nthe\n");
    h.keys("xj<S-Down><S-Down><S-Down><S-Down>^Fthe<Esc>");
    // The first, from their start.
    assert_eq!(h.editor.cursor_position(), 9);
    // A click after "the b", then the next: "the c", in them.
    h.click(2, 4);
    h.keys("^Fthe<Esc>");
    assert_eq!(h.editor.cursor_position(), 21);
}

/// `F3` in lines just selected looks there, from their top, as `^F` does:
/// so a macro of `F3` finds the first, then the next each run, in them or
/// not (until 2026-12-27 it looked in the whole file, from the cursor).
#[test]
fn f3_looks_in_the_lines_selected() {
    let text = "the x the\nthe a\nthe b\nthe c\nthe d\nthe\n";
    let runs = |setup: &str| {
        let mut h = Harness::new(120, 12, text);
        h.keys("^Fthe<Esc><C-Home>");
        h.keys(setup);
        h.keys("x[<F3>x]");
        let mut seen = vec![h.editor.cursor_position()];
        for _ in 0..4 {
            h.keys("<F4>");
            seen.push(h.editor.cursor_position());
        }
        (seen, h.message())
    };
    // The cursor at the matches' ends; at the lines' end, no further.
    assert_eq!(
        runs("xj<S-Down><S-Down><S-Down><S-Down>"),
        (
            vec![13, 19, 25, 31, 31],
            "Can't find it in the selection.".to_string()
        )
    );
    assert_eq!(runs("").0, [3, 9, 13, 19, 25]);
}

/// `^Z` in the box goes back to the match it brings back, selected to
/// replace again, and `^Y` on to the next, as replacing it did; going back
/// too (until 2026-12-27 both went on from the cursor). The count and the
/// green follow them (they forgot every replacement, and kept counting).
#[test]
fn undo_in_the_box_goes_back_to_the_match() {
    let text: String = (1..=8).map(|i| format!("foo {i}\n")).collect();
    let state = |h: &Harness| {
        let lines: Vec<String> = h.text().lines().take(4).map(|l| l.to_string()).collect();
        (h.editor.cursor_position(), lines.join(","))
    };
    let green = |h: &Harness| -> Vec<usize> {
        let m = marks(h, 8);
        (0..8).filter(|&r| m[r].starts_with('G')).collect()
    };
    let mut h = Harness::new(100, 20, &text);
    h.keys("^Ffoo<Tab>bar<Enter><Enter><Enter>");
    assert_eq!(
        (h.message(), green(&h)),
        ("Replaced 3 of 8.".into(), vec![0, 1, 2])
    );
    // foo 3 again, selected: the cursor at its end.
    h.keys("^Z");
    assert_eq!(state(&h), (15, "bar 1,bar 2,foo 3,foo 4".into()));
    assert_eq!(
        (h.message(), green(&h)),
        ("Replaced 2 of 8.".into(), vec![0, 1])
    );
    h.keys("^Z");
    assert_eq!(state(&h).0, 9);
    h.keys("^Y");
    assert_eq!(state(&h).0, 15);
    assert_eq!(
        (h.message(), green(&h)),
        ("Replaced 2 of 8.".into(), vec![0, 1])
    );
    h.keys("<Enter>");
    assert_eq!(state(&h), (21, "bar 1,bar 2,bar 3,foo 4".into()));
    assert_eq!(
        (h.message(), green(&h)),
        ("Replaced 3 of 8.".into(), vec![0, 1, 2])
    );
    // All, undone at once, and redone.
    h.keys("<A-Enter>^Z");
    assert_eq!(
        (h.message(), green(&h)),
        (
            "Undid 5 replacements; this is the first. Replaced 3 of 8.".into(),
            vec![0, 1, 2]
        )
    );
    h.keys("^Y");
    assert_eq!(
        (h.message(), green(&h).len()),
        ("Replaced 8 of 8.".into(), 8)
    );
    // Back from the end: foo 8 and foo 7 replaced, at foo 6.
    let mut h = Harness::new(100, 20, &text);
    h.keys("<C-End>^Rfoo<Tab>bar<Enter><Enter>");
    assert_eq!(state(&h).0, 33);
    h.keys("^Z");
    assert_eq!(state(&h).0, 39);
    h.keys("^Y");
    assert_eq!(state(&h).0, 33);
}

/// The wheel scrolls while the box is open, the box staying: in its own
/// window the text only, up and down or sideways, the cursor staying on
/// the match out of sight; the next key then only brings it back, and the
/// key after does what it does (a key with the match in sight does it at
/// once). Another window scrolls as anywhere (the user's, 2026-12-27: the
/// wheel did nothing while a question was open).
#[test]
fn the_wheel_scrolls_while_the_box_is_open() {
    use zilch_core::MouseKind::{ScrollDown, ScrollRight};
    let text: String = (1..=60).map(|i| format!("foo {i}\n")).collect();
    let open_box = |h: &Harness| h.screen().lines().any(|l| l.contains(" of "));
    let mut h = Harness::new(100, 12, &text);
    h.keys("^Ffoo 1");
    for _ in 0..3 {
        h.mouse(ScrollDown, 5, 10);
    }
    assert!(h.rows()[0].starts_with("foo 10"), "{:?}", h.rows());
    assert!(open_box(&h));
    // The cursor still on foo 1's match.
    assert_eq!(h.editor.cursor_position(), 5);
    // Return brings it back, and only that.
    h.keys("<Enter>");
    assert_eq!(h.editor.cursor_position(), 5);
    assert!(h.rows()[0].starts_with("foo 1 "), "{:?}", h.rows());
    // Then it goes on from it: foo 10.
    h.keys("<Enter>");
    assert_eq!(h.editor.cursor_position(), 6 * 9 + 5);
    // So does Esc: the box closes at the second.
    for _ in 0..3 {
        h.mouse(ScrollDown, 5, 10);
    }
    h.keys("<Esc>");
    assert!(open_box(&h));
    assert!(h.rows().iter().any(|r| r.starts_with("foo 10")));
    h.keys("<Esc>");
    assert!(!open_box(&h));
    // With the match still in sight, a key does what it does at once.
    let mut h = Harness::new(100, 12, &text);
    h.keys("^Ffoo 5");
    h.mouse(ScrollDown, 5, 10);
    h.keys("<Enter>");
    assert_eq!(h.editor.cursor_position(), 6 * 9 + 7 * 40 + 5);
    // Sideways, where lines don't wrap.
    let wide: String = (0..20)
        .map(|i| format!("{}x{i}\n", "-".repeat(150)))
        .collect();
    let mut h = Harness::empty(60, 12);
    h.files.insert("a.rs".into(), wide.into_bytes());
    h.open("a.rs");
    h.keys("^F-x1");
    let at = h.editor.cursor_position();
    for _ in 0..4 {
        h.mouse(ScrollRight, 6, 10);
    }
    assert_eq!(h.editor.cursor_position(), at);
    h.keys("<Enter>");
    assert_eq!(h.editor.cursor_position(), at);
    h.keys("<Enter>");
    assert_ne!(h.editor.cursor_position(), at);
    // Another window scrolls, the box staying open in its own.
    let mut h = Harness::new(100, 30, &text);
    h.keys("<A-z>wh^Ffoo");
    let other = h.mode_line_rows()[0] + 3;
    assert_eq!(h.rows()[other], "foo 3");
    h.mouse(ScrollDown, other as u16, 10);
    assert_eq!(h.rows()[other], "foo 6");
    assert!(open_box(&h));
}

/// Where the box takes rows above the text, the text is highlighted still
/// (until 2026-12-27 it wasn't: the kinds began at the window's first row,
/// the box's).
#[test]
fn the_text_is_highlighted_below_the_box() {
    let line = "**bold** and a long line that reaches under the box on the right\n";
    let mut h = Harness::empty(80, 12);
    h.files.insert("a.md".into(), line.repeat(20).into_bytes());
    h.open("a.md");
    h.keys("^Fand");
    let rows = h.editor.render().rows;
    let first = rows
        .iter()
        .position(|r| r.spans.iter().any(|s| s.text.contains("bold")));
    let first = &rows[first.expect("a row of text")];
    assert!(
        first
            .spans
            .iter()
            .any(|s| matches!(s.style, Style::Kind(_))),
        "{:?}",
        first.spans
    );
    // And the box took rows of its own.
    assert!(!h.rows()[0].contains("bold"), "{:?}", h.rows());
}
