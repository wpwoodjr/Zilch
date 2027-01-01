//! The menu of keys (new): what can follow a key that begins longer
//! sequences. Plan section 3.8.

mod harness;

use harness::Harness;
use zilch_core::MouseKind::{Drag, Move, Press, Release, ScrollDown, ScrollUp};
use zilch_core::keys::Mods;
use zilch_core::{Button, Mouse, Style, md_bindings};

const HINT: &str = " closes ─";

/// Three lines, in insert mode: these tests type.
fn typing() -> Harness {
    let mut h = Harness::new(80, 24, "one\ntwo\nthree\n");
    h.keys("<Esc>");
    h
}

/// The same with `default`'s maps not asking for menus.
fn without_menus() -> Harness {
    let mut h = Harness::new(80, 24, "one\ntwo\nthree\n");
    let set: String = harness::SET
        .lines()
        .map(|l| match l.strip_prefix("%define ") {
            Some(_) => l.replace(" menu", ""),
            None => l.to_string(),
        })
        .map(|l| l + "\n")
        .collect();
    h.editor.load_markdown_bindings("default", &set);
    assert!(h.editor.binding_warnings().is_empty());
    h
}

fn is_up(h: &Harness) -> bool {
    h.screen().contains(HINT)
}

/// The screen row of the entry for a command, by its description.
fn row_of(h: &Harness, text: &str) -> u16 {
    // However wide its column of keys is.
    let words = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let row = h
        .rows()
        .iter()
        .position(|r| words(r).contains(&words(text)));
    row.unwrap_or_else(|| panic!("no {text} in\n{}", h.screen())) as u16
}

fn windows(h: &Harness) -> usize {
    bars(h).len()
}

/// The column of the `≡` on a mode line.
fn menu_mark(h: &Harness, row: u16) -> u16 {
    let bar = &h.rows()[row as usize];
    bar.chars().position(|c| c == '≡').expect("a ≡") as u16
}

/// The screen rows of the mode lines.
fn bars(h: &Harness) -> Vec<u16> {
    h.mode_line_rows().into_iter().map(|i| i as u16).collect()
}

/// A press that may run a macro.
fn press(h: &mut Harness, button: Button, row: u16, col: u16) {
    h.mouse_event(Mouse {
        button,
        ..Mouse::left(Press, row, col)
    });
    h.finish_work();
}

#[test]
fn it_pops_up_at_once() {
    let mut h = typing();
    h.keys("<A-z>w");
    assert!(is_up(&h), "{}", h.screen());
    assert_eq!(h.editor.next_wakeup(), None);
    assert!(h.screen().contains("─ This window (Alt+Z w) ─"));
    row_of(&h, "h  Split the window in half");
    // In full on the message line.
    assert_eq!(
        h.rows()[23],
        "Split the window in half, one below the other."
    );
    // The next key does what it does without the menu.
    h.keys("h");
    assert!(!is_up(&h));
    assert_eq!(windows(&h), 2);
}

#[test]
fn an_entry_is_picked_with_the_arrows() {
    let mut h = typing();
    h.keys("<A-z>w");
    assert!(h.rows()[23].starts_with("Split the window"));
    // Right stays in a menu of one column, where Left would close it.
    h.keys("<Right><Home>^M");
    assert_eq!(windows(&h), 2);
    assert!(!is_up(&h));
    assert_eq!(h.text(), "one\ntwo\nthree\n");
    // Round from the first to the last.
    h.keys("<A-z>w");
    h.keys("<Up>");
    assert_eq!(
        h.rows()[23],
        "Where the cursor is: line, column, position, and the file's size."
    );
    h.keys("<Home>");
    assert!(h.rows()[23].starts_with("Split the window"));
    // Esc closes it, quietly, and the keys typed are forgotten.
    let bells = h.bells;
    h.keys("^[h");
    assert!(!is_up(&h));
    assert_eq!((h.bells, h.text().as_str()), (bells, "hone\ntwo\nthree\n"));
    // A key that isn't in it is as it was.
    h.keys("<A-z>w");
    h.keys("y");
    assert!(!is_up(&h));
    assert!(
        h.message().ends_with(" y isn't bound to anything."),
        "{}",
        h.message()
    );
}

/// A key that itself begins longer sequences opens their menu at once.
#[test]
fn menus_lead_to_menus() {
    let mut h = typing();
    h.keys("<A-z>x");
    assert!(
        h.screen().contains("─ Macros (Alt+Z x) ─"),
        "{}",
        h.screen()
    );
    // Macros 1 to 9 on one line, there or not, and renaming them (until
    // 2026-12-27 those that weren't there weren't listed, and renaming was
    // a menu of nine).
    row_of(&h, "1-9 Run macro 1 to 9");
    row_of(&h, "r1-9 Rename macro 0 to macro 1 to 9");
    h.keys("[");
    assert!(!is_up(&h));
    h.keys("x<A-z>x]<A-z>xr");
    // No menu after `r`: only a digit.
    assert!(!is_up(&h));
    assert_eq!(h.message(), "Rename macro 0 to which, 1 to 9?");
    h.keys("2");
    // Typed, it's run.
    h.keys("<A-z>x2");
    assert!(!is_up(&h));
    // Picked, its line asks which, as `r` does.
    h.keys("<A-z>x");
    let row = row_of(&h, "1-9 Run macro 1 to 9");
    h.click(row, 40);
    assert!(!is_up(&h));
    assert_eq!(h.message(), "Run which macro, 1 to 9?");
    let text = h.text();
    h.keys("2");
    assert_eq!(h.text(), format!("x{text}"));
    // The Editing menu's Delete leads to its own.
    h.keys("<A-z>ed");
    assert!(
        h.screen().contains("─ Delete (Alt+Z e d) ─"),
        "{}",
        h.screen()
    );
}

#[test]
fn the_mouse_picks_an_entry() {
    let mut h = typing();
    h.keys("<A-z>w");
    let row = row_of(&h, "Split the window in half");
    let col = h.rows()[row as usize].find("Split").unwrap() as u16;
    h.mouse(Move, row, col);
    assert!(h.rows()[23].starts_with("Split the window in half"));
    let selected = &h.editor.render().rows[row as usize].spans;
    assert!(selected.iter().any(|s| s.style == Style::MenuSelected));
    h.click(row, col);
    assert!(!is_up(&h));
    assert_eq!(windows(&h), 2);
    // Another entry, in Other.
    h.keys("<A-z>o");
    let row = row_of(&h, "Turn line numbers on");
    let col = h.rows()[row as usize].find("Turn").unwrap() as u16;
    h.click(row, col);
    assert!(h.rows()[0].starts_with("  1 one"), "{}", h.screen());
    // Elsewhere, it closes, and the click does what it does there (the
    // user's, 2026-12-31: it was lost): here, the cursor goes to it, past
    // the line numbers, to the end of the line: in the window below, as
    // the menu is by the cursor, over the top one.
    h.keys("<A-z>w");
    h.click(13, 75);
    assert!(!is_up(&h));
    assert_eq!(h.cursor(), (7, 13), "{}", h.screen());
}

/// A click on the `≡` near the end of a mode line opens the menu of everything
/// on Alt for that window, without a wait. The message line has none.
#[test]
fn a_click_opens_it() {
    let mut h = typing();
    h.keys("<A-z>wh<A-z>wh");
    assert_eq!(windows(&h), 3);
    h.keys("x");
    let bar = bars(&h)[0];
    assert!(
        h.rows()[bar as usize].contains(" test.txt "),
        "{}",
        h.screen()
    );
    let mark = menu_mark(&h, bar);
    // Beside it, a click is as it was.
    press(&mut h, Button::Left, bar, 3);
    h.mouse(Release, bar, 3);
    assert!(!is_up(&h));
    press(&mut h, Button::Left, bar, mark);
    h.mouse(Release, bar, mark);
    h.finish_work();
    // Its own menu, for that window: the top one, whose cursor was at the
    // start.
    assert!(h.screen().contains("─ Zilch (Alt+Z) ─"), "{}", h.screen());
    // Line numbers, from Other in it.
    h.keys("o");
    let row = row_of(&h, "Turn line numbers on");
    let line = &h.rows()[row as usize];
    let col = line[..line.find("Turn line numbers").unwrap()]
        .chars()
        .count();
    h.click(row, col as u16);
    assert!(!is_up(&h));
    assert_eq!(h.editor.cursor_position(), 0);
    assert!(h.cursor().1 < bar, "{}", h.screen());
    assert!(h.rows()[0].trim_start().starts_with("1 "), "{}", h.screen());

    press(&mut h, Button::Left, 23, 5);
    h.mouse(Release, 23, 5);
    assert!(!is_up(&h));
}

/// A macro remembers the keys, however they were picked, and runs without
/// menus; keys given up with Esc aren't in it.
#[test]
fn macros_remember_what_was_picked() {
    let mut h = typing();
    h.keys("<A-z>x[<A-z>w");
    h.keys("^[");
    h.keys("<A-z>w");
    let row = row_of(&h, "Split the window in half");
    let col = h.rows()[row as usize].find("Split").unwrap() as u16;
    h.click(row, col);
    h.keys("<A-z>x]");
    assert_eq!(windows(&h), 2);
    h.keys("<F4>");
    assert_eq!(windows(&h), 3, "{}", h.message());
    assert!(!is_up(&h));
    assert!(!is_up(&h));
}

/// Only where the map says `menu`.
#[test]
fn only_maps_that_ask_for_it_have_it() {
    let mut h = without_menus();
    h.keys("w");
    assert_eq!(h.editor.next_wakeup(), None);
    assert!(!is_up(&h));
    h.keys("h");
    assert_eq!(windows(&h), 2);
}

/// A question whose answers are known has a menu of them: the languages.
#[test]
fn languages_have_a_menu() {
    fn up(h: &Harness) -> bool {
        h.screen().contains("┌─ Language ")
    }
    // The answer the menu has selected.
    fn chosen(h: &Harness) -> String {
        let frame = h.editor.render();
        let spans = frame.rows.iter().flat_map(|r| &r.spans);
        let mut on = spans.filter(|s| s.style == Style::MenuSelected);
        on.next().map_or(String::new(), |s| s.text.trim().into())
    }
    let mut h = typing();
    h.keys("<A-z>bm");
    assert!(up(&h), "{}", h.screen());
    assert_eq!(chosen(&h), "Text");
    assert_eq!(h.rows()[23], "Language [Text]?");
    // The cursor's where the answer is typed.
    assert_eq!(h.cursor(), (17, 23));
    // Return alone keeps it, Esc and Left close it and say nothing.
    h.keys("^M");
    assert!(!up(&h));
    assert_eq!(h.message(), "Language is still Text.");
    for close in ["^[", "<Left>"] {
        h.keys(&format!("<A-z>bm{close}"));
        assert!(!up(&h), "{close}");
        assert_eq!(h.message(), "", "{close}");
        h.keys("z<Backspace>");
        assert_eq!(h.text(), "one\ntwo\nthree\n");
    }
    // With the arrows, round from the last to the first.
    h.keys("<A-z>bm<Down>");
    assert_eq!(chosen(&h), "Rust");
    h.keys("<Down>^M");
    assert_eq!(h.message(), "Language is now Go.");

    // What's typed selects the first it begins, in either case.
    h.keys("<A-z>bm");
    assert_eq!(chosen(&h), "Go");
    for (key, to) in [
        ("c", "C"),
        ("+", "C++"),
        ("<Backspace>", "C"),
        ("<Backspace>", "Go"),
    ] {
        h.keys(key);
        assert_eq!(chosen(&h), to, "{key}");
    }
    h.keys("PY");
    assert_eq!(h.rows()[23], "Language [Go]? PY");
    h.keys("^M");
    assert_eq!(h.message(), "Language is now Python.");
    // One it has none of is refused, as at any prompt.
    h.keys("<A-z>bmcobol");
    assert_eq!(chosen(&h), "");
    h.keys("^M");
    assert!(!up(&h));
    assert_eq!(h.message(), "Unknown language: cobol");
    // Moving in the menu forgets what was typed.
    h.keys("<A-z>bmcob<Home>");
    assert_eq!(chosen(&h), "Rust");
    assert_eq!(h.rows()[23], "Language [Python]?");
    // Esc closes it, and the question, quietly.
    h.keys("<Esc>");
    assert!(!up(&h));
    assert_eq!(h.message(), "");

    // The mouse: a click picks, and one elsewhere closes it.
    h.keys("<A-z>bm");
    let row = row_of(&h, "│ Swift ");
    let col = h.rows()[row as usize]
        .chars()
        .position(|c| c == '│')
        .unwrap();
    h.click(row, col as u16 + 3);
    assert_eq!(h.message(), "Language is now Swift.");
    h.keys("<A-z>bm");
    h.mouse(ScrollUp, 0, 60);
    assert_eq!(chosen(&h), "Python");
    h.click(20, 70);
    assert!(!up(&h));
    h.keys("x<Backspace>");
    assert_eq!(h.text(), "one\ntwo\nthree\n");

    // Maps that don't ask for menus have the question, with no menu.
    let mut h = without_menus();
    h.keys("bm");
    assert!(!up(&h) && !is_up(&h));
    h.keys("go^M");
    assert_eq!(h.message(), "Language is now Go.");
}

/// A macro has the answer picked, in full, and playing it shows no menu; one
/// that stops at the question leaves the menu up.
#[test]
fn macros_answer_with_what_was_picked() {
    for pick in ["<Home>^M", "ru^M", "go<Home>^M", "rust^M"] {
        let mut h = typing();
        h.keys(&format!("<A-z>x[<A-z>bm{pick}a<A-z>x]"));
        assert_eq!(h.message(), "Keyboard macro defined.", "{pick}");
        h.keys("<A-z>bmgo^M");
        assert_eq!(h.message(), "Language is now Go.");
        h.keys("<F4>");
        assert_eq!(h.text(), "aaone\ntwo\nthree\n", "{pick}");
        h.keys("<A-z>bm");
        assert_eq!(h.rows()[23], "Language [Rust]?", "{pick}");
    }
    // Closed, it was never asked.
    let mut h = typing();
    h.keys("<A-z>x[a<A-z>bmru^[b<A-z>x]<F4>");
    assert_eq!(h.text(), "ababone\ntwo\nthree\n");

    let new = md_bindings::built_in("default").unwrap();
    let mine = "\n%mode control insert\n| {{macro <F9> = <A-z>bmgo<Enter>}} | Go. |\n\
                | {{macro <F10> = <A-z>bm}} | Ask. |\n";
    let mut h = typing();
    h.editor
        .load_markdown_bindings("mine.md", &format!("{new}{mine}"));
    h.keys("<F9>");
    assert_eq!(h.message(), "Language is now Go.");
    h.keys("<F10>");
    assert!(h.screen().contains("┌─ Language "), "{}", h.screen());
    h.keys("^M");
    assert_eq!(h.message(), "Language is still Go.");
}

/// `--no-popup-menu`.
#[test]
fn the_command_line_says_whether() {
    let mut h = typing();
    h.editor.set_menus_pop_up(false);
    h.keys("<A-z>w");
    assert_eq!(h.editor.next_wakeup(), None);
    assert!(!is_up(&h));
    h.keys("h");
    assert_eq!(windows(&h), 2);
    h.keys("<A-z>e");
    assert_eq!(popped_up(&h), None);
    h.keys("dl");
    assert_eq!(h.text(), "two\nthree\n");
    // A click asks for it.
    let bar = bars(&h)[0];
    let mark = menu_mark(&h, bar);
    press(&mut h, Button::Left, bar, mark);
    assert!(is_up(&h), "{}", h.screen());

    // Keys that have no menus get none.
    let mut h = without_menus();
    h.keys("w");
    assert!(!is_up(&h));
}

/// A screen too small for them all shows a part at a time.
#[test]
fn a_small_screen_scrolls_it() {
    let mut h = Harness::new(64, 10, "one\n");
    // From the button's click: not over its button, the mode line, it
    // scrolls instead.
    press_button(&mut h, 0, '≡');
    h.keys("o");
    assert!(h.rows()[0].contains("(1–6 of 12)"), "{}", h.screen());
    h.keys("<End>");
    assert!(h.rows()[0].contains("(7–12 of 12)"), "{}", h.screen());
    row_of(&h, "Exit Zilch");
    // The page keys go by as much as shows.
    h.keys("<PageUp>");
    assert!(h.rows()[9].starts_with("The calculator"), "{}", h.screen());
    h.keys("<PageUp><PageUp>");
    assert!(h.rows()[9].starts_with("Original Zilch"), "{}", h.screen());
    h.keys("<PageDown>");
    assert!(h.rows()[9].starts_with("Redraw"), "{}", h.screen());
    for row in 0..10 {
        h.mouse(Move, row, 43);
    }
    h.keys("<Home>");
    for _ in 0..7 {
        h.mouse(ScrollDown, 5, 5);
    }
    assert!(h.rows()[0].contains("(7–12 of 12)"), "{}", h.screen());
    // No room at all.
    h.editor.handle_resize(3, 2);
    h.screen();
    h.editor.handle_resize(1, 1);
    h.screen();
}

/// The wheel moves the selection, and the pointer only does when it moves
/// onto another entry, so it doesn't undo the wheel by drifting.
#[test]
fn the_wheel_and_the_pointer_share_the_selection() {
    let mut h = typing();
    h.keys("<A-z>o");
    let row = row_of(&h, "c   The calculator");
    let left = h.rows()[row as usize].find('│').unwrap() as u16;
    let at = |n: u16| left + n;
    h.mouse(Move, row, at(3));
    assert!(h.rows()[23].starts_with("The calculator"));
    for _ in 0..2 {
        h.mouse(ScrollDown, row, at(3));
    }
    assert!(h.rows()[23].starts_with("The help screen"));
    // Along the same entry: the selection stays.
    h.mouse(Move, row, at(4));
    h.mouse(Move, row, at(20));
    assert!(h.rows()[23].starts_with("The help screen"));
    // Onto another, and back: it follows.
    h.mouse(Move, row - 1, at(20));
    assert!(h.rows()[23].starts_with("Turn true colour"));
    h.mouse(Move, row, at(20));
    assert!(h.rows()[23].starts_with("The calculator"));
    // Scrolling elsewhere, then onto that entry, selects it.
    h.mouse(ScrollUp, row - 2, at(3));
    h.mouse(Move, row - 2, at(4));
    h.mouse(Move, row - 1, at(4));
    assert!(h.rows()[23].starts_with("Turn true colour"));
}

/// Left from the first column goes back a level, as if the last key hadn't
/// been typed, to the entry it came from.
#[test]
fn left_goes_back_a_level() {
    let mut h = typing();
    let title = |h: &Harness| popped_up(h).map(|(t, _)| t);
    h.keys("<A-z>em");
    assert_eq!(title(&h).as_deref(), Some("Move (Alt+Z e m)"));
    h.keys("<Left>");
    assert_eq!(title(&h).as_deref(), Some("Editing (Alt+Z e)"));
    assert!(h.rows()[23].starts_with("Move"), "{}", h.screen());
    h.keys("^M");
    assert_eq!(title(&h).as_deref(), Some("Move (Alt+Z e m)"));
    // There's nothing before that, so it closes, and the keys are
    // forgotten, quietly.
    // Editing is in the Zilch menu (the user's, 2026-12-29).
    let bells = h.bells;
    h.keys("<Left><Left>");
    assert_eq!(title(&h).as_deref(), Some("Zilch (Alt+Z)"));
    h.keys("<Left>x");
    assert!(!is_up(&h));
    assert_eq!((h.bells, h.text().as_str()), (bells, "xone\ntwo\nthree\n"));

    // A macro being remembered forgets the key too.
    h.keys("<A-z>x[<A-z>e");
    h.keys("m<Left>");
    assert_eq!(title(&h).as_deref(), Some("Editing (Alt+Z e)"));
    h.keys("<Left>wh<A-z>x]");
    assert_eq!(windows(&h), 2);
    h.keys("<F4>");
    assert_eq!(windows(&h), 3, "{}", h.message());
}

/// Where a menu's top left corner is.
fn popped_up_place(h: &Harness) -> Option<(usize, usize)> {
    let rows: Vec<String> = h.screen().lines().map(String::from).collect();
    let top = rows.iter().position(|r| r.contains('┌'))?;
    Some((top, rows[top].chars().position(|c| c == '┌')?))
}

/// Left from a menu that another's entry opened goes back to that one, with
/// the entry selected (the user's, 2026-12-29): `Alt+Z w` and back.
#[test]
fn left_goes_back_to_the_menu_an_entry_opened_it_from() {
    let mut h = typing();
    let title = |h: &Harness| popped_up(h).map(|(t, _)| t);
    let selected = |h: &Harness| h.rows()[23].clone();
    for (key, menu) in [
        ('w', "This window (Alt+Z w)"),
        ('p', "This pane (Alt+Z p)"),
        ('b', "This file (Alt+Z b)"),
        ('e', "Editing (Alt+Z e)"),
        ('x', "Macros (Alt+Z x)"),
        ('o', "Other actions and settings (Alt+Z o)"),
    ] {
        h.keys(&format!("<A-z>{key}"));
        assert_eq!(title(&h).as_deref(), Some(menu));
        assert!(h.screen().contains("Left goes back"), "{}", h.screen());
        h.keys("<Left>");
        assert_eq!(title(&h).as_deref(), Some("Zilch (Alt+Z)"), "{key}");
        let name = menu.split(" (").next().unwrap();
        assert!(selected(&h).starts_with(name), "{key}: {}", selected(&h));
        // And on into it again, from there.
        h.keys("<Right>");
        assert_eq!(title(&h).as_deref(), Some(menu));
        h.keys("<Esc>");
        assert!(!is_up(&h));
    }
    // From the ≡, picked with the mouse: back by the button.
    press_button(&mut h, 0, '≡');
    let place = popped_up_place(&h);
    let row = row_of(&h, "w… This window");
    let col = h.rows()[row as usize].find("This window").unwrap() as u16;
    h.click(row, col);
    h.finish_work();
    assert_eq!(title(&h).as_deref(), Some("This window (Alt+Z w)"));
    h.keys("<Left>");
    assert_eq!(title(&h).as_deref(), Some("Zilch (Alt+Z)"));
    assert_eq!(popped_up_place(&h), place);
    h.keys("<Esc>");
    // Two levels: Move, Editing, Zilch, then out.
    h.keys("<A-z>em");
    assert_eq!(title(&h).as_deref(), Some("Move (Alt+Z e m)"));
    h.keys("<Left>");
    assert_eq!(title(&h).as_deref(), Some("Editing (Alt+Z e)"));
    h.keys("<Left>");
    assert_eq!(title(&h).as_deref(), Some("Zilch (Alt+Z)"));
    h.keys("<Left>");
    assert!(!is_up(&h));
    // Opened by control mode's letter, it has nothing to go back to.
    h.keys("<Esc>w<Left>");
    assert!(!is_up(&h));
    h.keys("<Esc>");
    // From the Zilch menu again, by its key.
    h.keys("<A-z>w<A-z>b");
    assert_eq!(title(&h).as_deref(), Some("This file (Alt+Z b)"));
    h.keys("<Left>");
    assert_eq!(title(&h).as_deref(), Some("Zilch (Alt+Z)"));
    h.keys("<Esc>");
    // A macro being remembered forgets the entry's key.
    h.keys("<A-z>x[<A-z>w<Left><Left>");
    assert!(!is_up(&h));
    h.keys("<A-z>wh<A-z>x]");
    let before = windows(&h);
    h.keys("<F4>");
    assert_eq!(windows(&h), before + 1, "{}", h.message());
}

/// A key that begins a menu of its own switches to it, at once: Zilch's
/// from the window's, and from the Editing menu.
#[test]
fn a_menu_key_switches_menus() {
    let mut h = typing();
    h.keys("<A-z>w");
    h.keys("<A-z>");
    assert!(h.screen().contains("─ Zilch (Alt+Z) ─"), "{}", h.screen());
    h.keys("e");
    assert!(
        h.screen().contains("─ Editing (Alt+Z e) ─"),
        "{}",
        h.screen()
    );
    h.keys("<A-z>w");
    assert!(
        h.screen().contains("─ This window (Alt+Z w) ─"),
        "{}",
        h.screen()
    );
    // Keys that go on with it still do.
    h.keys("h");
    assert!(!is_up(&h));
    assert_eq!(windows(&h), 2);
    // A macro being remembered has only the keys of the menu switched to.
    h.keys("<A-z>x[<A-z>w");
    h.keys("<A-z>x]");
    assert_eq!(h.message(), "Keyboard macro defined.");
    h.keys("<F4>");
    assert_eq!((windows(&h), h.bells), (2, 0));
    // Without a menu up, the same.
    h.keys("<Esc><A-z>w<A-z>");
    assert!(h.screen().contains("─ Zilch (Alt+Z) ─"), "{}", h.screen());
}

/// A menu of 24 commands, on F12, for how menus are laid out.
fn many() -> String {
    let rows = "| {{beginning_of_window <F12>t}} | |\n| {{write_all_modified_files <F12>a}} | |\n| {{write_named_file <F12>w}} | |\n| {{visit_file <F12>v}} | |\n| {{change_file <F12>c}} | |\n| {{change_buffer <F12>x}} | |\n| {{visit_buffer <F12>b}} | |\n| {{list_buffers <F12>l}} | |\n| {{split_window <F12>h}} | |\n| {{delete_window <F12>d}} | |\n| {{delete_other_windows <F12>o}} | |\n| {{previous_window <F12>p}} | |\n| {{next_window <F12>n}} | |\n| {{enlarge_window <F12>e}} | |\n| {{shrink_window <F12>s}} | |\n| {{fill_window <F12>f}} | |\n| {{equalize_windows <F12>q}} | |\n| {{set_minimum_pushed_size_of_window <F12>\\#}} | |\n| {{toggle_wrap <F12>u}} | |\n| {{toggle_line_numbers <F12>k}} | |\n| {{change_mappings <F12>m}} | |\n| {{read_named_file <F12>r}} | |\n| {{insert_named_file <F12>i}} | |\n| {{toggle_buffer_case <F12>\\^}} | |\n";
    format!("\n## Many\n\n%menu <F12> Many\n%mode control insert\n\n| | |\n|---|---|\n{rows}")
}

/// It floats next to where you are: just below the bar clicked, or the
/// cursor's line, or else just above, from its column, and not over it.
#[test]
fn it_opens_next_to_where_you_are() {
    let text = "a line of text, and more\n".repeat(60);
    let open = |keys: &str, bar: usize| {
        let mut h = Harness::new(80, 40, &text);
        h.keys(keys);
        let row = bars(&h)[bar];
        let mark = menu_mark(&h, row);
        press(&mut h, Button::Left, row, mark - 1);
        let of = |s: &str| h.rows().iter().position(|r| r.contains(s)).unwrap() as u16;
        (of("─ Zilch (Alt+Z) ─"), of(HINT), bars(&h), row)
    };
    // Below the top window's bar; above the last one's, with no room below.
    let (top, _, bars, bar) = open("<A-z>wh", 0);
    assert_eq!((top, bars.contains(&bar)), (bar + 1, true));
    let (_, bottom, bars, bar) = open("<A-z>wh", 1);
    assert_eq!((bottom, bars.contains(&bar)), (bar - 1, true));

    // By a key that's no button's: below the cursor's line, from its
    // column. (`default`'s menus are all the buttons' since 2026-12-29.)
    let mut h = Harness::new(80, 40, &text);
    let new = md_bindings::built_in("default").unwrap();
    h.editor
        .load_markdown_bindings("default", &format!("{new}{}", many()));
    h.keys("<Down><Down><Right><Right><Right>");
    let (col, row) = h.cursor();
    h.keys("<F12>");
    let top = row_of(&h, "─ Many (F12) ");
    assert_eq!(top, row + 1);
    assert_eq!(h.rows()[top as usize].find('┌'), Some(col as usize));
    // At the end of the file, the cursor's at the bottom: above it.
    h.keys("^[^[<C-End>");
    let cursor = h.cursor().1;
    h.keys("<F12>");
    assert_eq!(row_of(&h, HINT), cursor - 1, "{}", h.screen());
}

/// The columns are those that cut the least off the descriptions: one where
/// there's the height, more where there isn't.
#[test]
fn descriptions_are_whole_where_they_fit() {
    // The columns, and the descriptions cut short.
    let shown = |width: u16, height: u16, keys: &str| {
        let mut h = Harness::new(width, height, &"x\n".repeat(99));
        let new = md_bindings::built_in("default").unwrap();
        h.editor
            .load_markdown_bindings("default", &format!("{new}{}", many()));
        h.keys(keys);
        let rows = h.rows();
        // Not the mode line, with its `│` button.
        let entries: Vec<_> = rows
            .iter()
            .filter(|r| r.contains('│') && !r.contains('×'))
            .collect();
        let screen = h.screen();
        // All of them are there.
        assert!(!screen.contains("(1–"), "{screen}");
        let first = entries[0].trim_matches(|c| c != '│').chars().count();
        let cut = entries
            .iter()
            .map(|r| r.matches("… ").count())
            .sum::<usize>();
        (entries.len(), first, cut)
    };
    for width in [80, 100, 120, 160, 200] {
        let (rows, across, _) = shown(width, 50, "<F12>");
        assert_eq!(rows, 24, "{width}: one column");
        // With the entries' own keys at the end.
        assert!(across < 70, "{width}: {across}");
    }
    // Too short for one: two, whole if it's wide enough, else cut.
    let (rows, _, whole) = shown(120, 24, "<F12>");
    assert_eq!(rows, 12);
    let (rows, _, cut) = shown(80, 24, "<F12>");
    assert_eq!(rows, 12);
    assert!(cut > whole, "{cut} {whole}");
}

/// A macro that ends partway through a command opens the menu at once, and
/// the keys count as typed; one that finishes shows none. From a click, it's
/// for the window clicked on.
#[test]
fn macros_can_leave_it_open() {
    let new = md_bindings::built_in("default").unwrap();
    let mine = "\n%mode control insert\n| {{macro <F9> = ab<A-z>w}} | Type, then a menu. |\n\
                | {{macro <F10> = <A-z>x}} | A menu. |\n\
                | {{macro <RightClick> = <A-z>wh}} | Split it. |\n";
    let mut h = Harness::new(80, 24, "one\ntwo\nthree\n");
    h.editor
        .load_markdown_bindings("mine.md", &format!("{new}{mine}"));
    assert_eq!(h.editor.binding_warnings(), &[] as &[String]);
    // F9 types: in insert mode.
    h.keys("<Esc><F9>");
    assert!(
        h.screen().contains("─ This window (Alt+Z w) ─"),
        "{}",
        h.screen()
    );
    h.keys("h");
    assert_eq!((windows(&h), h.text().as_str()), (2, "abone\ntwo\nthree\n"));
    // Finished: no menu, and the window clicked on is the one split.
    let before = bars(&h);
    assert_eq!(before, [11, 22]);
    press(&mut h, Button::Right, 2, 3);
    assert!(!is_up(&h));
    assert_eq!(bars(&h), [5, 11, 22]);
    // Remembering stops from a menu however it was opened, and keeps only
    // what came before.
    for by_key in [true, false] {
        h.keys("<A-z>x[z");
        if by_key {
            h.keys("<F10>");
        } else {
            let bar = bars(&h)[0];
            let mark = menu_mark(&h, bar);
            press(&mut h, Button::Left, bar, mark);
            h.finish_work();
        }
        let title = if by_key {
            "─ Macros (Alt+Z x) ─"
        } else {
            "─ Zilch (Alt+Z) ─"
        };
        assert!(h.screen().contains(title), "{by_key}");
        // The Macros menu is in the Zilch menu.
        if !by_key {
            h.keys("x");
        }
        h.keys("]");
        assert_eq!(h.message(), "Keyboard macro defined.", "{by_key}");
        let was = h.text();
        h.keys("<F4>");
        assert_eq!(h.text().len(), was.len() + 1, "{by_key}");
        assert!(!is_up(&h));
    }
}

#[test]
fn its_lines_are_checked() {
    let mut h = Harness::new(40, 10, "");
    h.editor.load_markdown_bindings(
        "mine.md",
        "%define 7 mine menu=soon\n%menu <A-x>\n%menu <Nope> Nope\n%menu x Fine\n\
         %define 8 both alt=^K\n%define 9 plain ctrl=x\n",
    );
    let e = h.editor.binding_warnings().join("\n");
    for want in [
        "mine.md:1: %define: menu takes no time: menus open at once",
        "mine.md:2: %menu needs keys and a name: %menu <A-x> Macros",
        "mine.md:3: unknown key <Nope> in %menu",
        "mine.md:5: %define: alt= is no more: a menu, `%menu`, has the commands instead",
        "mine.md:6: %define: ctrl= is no more",
    ] {
        assert!(e.contains(want), "{want}\nnot in\n{e}");
    }
    assert!(!e.contains("mine.md:4"), "{e}");
}

// ---- The list of files at a question for one --------------------------------

/// A few files and a folder.
fn with_files() -> Harness {
    let mut h = Harness::new(80, 24, "one\n");
    for (name, text) in [
        ("notes.txt", "notes\n"),
        ("Makefile", "all:\n"),
        (".hidden", "hidden\n"),
        ("src/main.rs", "fn main() {}\n"),
        ("src/lib.rs", "// lib\n"),
    ] {
        h.files.insert(name.into(), text.as_bytes().to_vec());
    }
    h
}

fn prompt(h: &Harness) -> String {
    h.rows().last().cloned().unwrap_or_default()
}

/// The rows the list's entries are on, in order, by what they show.
fn listed(h: &Harness, names: &[&str]) -> Vec<Option<usize>> {
    let rows = h.rows();
    // With or without the cursor's mark.
    let is_on = |r: &str, name: &str| {
        let r = r.replace("│>", "│ ");
        r.contains(&format!("│ {name} "))
    };
    let on = |name: &str| rows.iter().position(|r| is_on(r, name));
    names.iter().map(|n| on(n)).collect()
}

/// The entry of the menu that's highlighted, or nothing.
fn highlighted(h: &Harness) -> String {
    let frame = h.editor.render();
    let spans = frame.rows.iter().flat_map(|r| &r.spans);
    let on = spans.filter(|s| s.style == Style::MenuSelected);
    let text: String = on.map(|s| s.text.as_str()).collect();
    text.trim_matches([' ', '>']).into()
}

/// New: a question for a file lists the folder typed at once, `../` then
/// folders first, without hidden files unless a `.` is typed; what's typed narrows
/// it, and Tab completes with the one selected, listing a folder.
#[test]
fn a_question_for_a_file_lists_them() {
    let mut h = with_files();
    h.keys("wv");
    assert!(h.screen().contains(" Tab selects "), "{}", h.screen());
    let rows = listed(
        &h,
        &[
            "./",
            "../",
            "src/",
            "Makefile",
            "notes.txt",
            "test.txt",
            ".hidden",
        ],
    );
    assert!(rows[..6].iter().all(Option::is_some), "{}", h.screen());
    assert!(rows.windows(2).take(5).all(|w| w[0] < w[1]), "{rows:?}");
    assert_eq!(rows[6], None);
    // Just above the question, the names under the answer.
    let screen = h.rows();
    let foot = screen.iter().position(|r| r.contains("Tab selects"));
    assert_eq!(foot, Some(screen.len() - 2), "{}", h.screen());
    let row = &screen[rows[0].unwrap()];
    let at = row.find("./").unwrap();
    assert_eq!(row[..at].chars().count(), "Visit file: ".len());
    h.keys(".");
    assert!(listed(&h, &[".hidden"])[0].is_some());
    h.keys("<Backspace>s");
    assert_eq!(listed(&h, &["src/", "notes.txt"])[1], None);
    h.keys("<Tab>");
    assert_eq!(prompt(&h), "Visit file: src/");
    assert!(h.screen().contains("Visit file: src/ "), "the title");
    assert!(
        listed(&h, &["lib.rs", "main.rs"])
            .iter()
            .all(Option::is_some)
    );
    h.keys("m<Tab>");
    assert_eq!(prompt(&h), "Visit file: src/main.rs,src/");
    h.keys("<Enter>");
    assert_eq!(h.text(), "fn main() {}\n");
    assert!(!h.screen().contains("─ Tab "));
    // What matches nothing lists nothing, and Tab rings the bell.
    h.keys("wv^Uzz<Tab>");
    assert_eq!(prompt(&h), "Visit file: zz");
    assert!(!h.screen().contains("─ Tab "));
    assert_eq!(h.bells, 1);
    h.keys("<Esc>");
}

/// Up and Down put the one they select in the prompt, the first leaving the
/// current file, highlighted to start with, the list staying as it is, and Enter answers with it.
#[test]
fn up_and_down_pick_a_file() {
    let mut h = with_files();
    h.keys("wv");
    assert_eq!(
        (prompt(&h).as_str(), highlighted(&h).as_str()),
        ("Visit file: ./", "test.txt")
    );
    h.keys("<Down><Down><Down><Down><Down>");
    assert_eq!(prompt(&h), "Visit file: notes.txt");
    assert!(
        listed(&h, &["src/", "Makefile"])
            .iter()
            .all(Option::is_some)
    );
    h.keys("<Up><Enter>");
    assert_eq!(h.text(), "all:\n");
}

/// Going through folders in the list doesn't list them, nor build a path
/// of them: each one picked goes after the folder listed. Tab lists the one
/// picked.
#[test]
fn picking_goes_past_folders() {
    let mut h = with_files();
    for name in [
        "crates/a.rs",
        "maps/m",
        "target/t",
        "testfiles/f",
        "plan.md",
    ] {
        h.files.insert(format!("../{name}"), b"plan\n".to_vec());
    }
    h.keys("wv../");
    assert!(listed(&h, &["crates/"])[0].is_some(), "{}", h.screen());
    // `./` is in the prompt already, so the first Down goes past it.
    h.keys("<Down><Down><Down>");
    assert_eq!(prompt(&h), "Visit file: ../maps/");
    assert!(
        listed(&h, &["crates/", "plan.md"])
            .iter()
            .all(Option::is_some)
    );
    h.keys("<Down><Down><Down>");
    assert_eq!(prompt(&h), "Visit file: ../plan.md");
    h.keys("<Up><Up><Up><Tab>");
    assert_eq!(prompt(&h), "Visit file: ../maps/");
    assert!(listed(&h, &["m"])[0].is_some(), "{}", h.screen());
    h.keys("<Esc>");
    h.keys("wv../<Down><Down><Down><Down><Down><Down><Enter>");
    assert_eq!(h.text(), "plan\n");
    // Enter on a folder lists it, as Tab does, the question staying.
    // The question starts in `../` now.
    h.keys("wv<Down><Down><Down><Down><Enter>");
    assert_eq!(prompt(&h), "Visit file: ../maps/");
    assert!(listed(&h, &["m"])[0].is_some(), "{}", h.screen());
    let bells = h.bells;
    h.keys("<Enter>");
    assert_eq!(prompt(&h), "Visit file: ../maps/");
    assert_eq!(h.bells, bells);
    assert!(listed(&h, &["m"])[0].is_some(), "{}", h.screen());
    h.keys("m<Enter>");
    assert_eq!(h.text(), "plan\n");
}

/// The list's title says which folder it is in full, however it's typed;
/// its end, if it's too long.
#[test]
fn the_list_of_files_says_where_it_is() {
    let mut h = with_files();
    h.files.insert("../up.md".into(), b"up\n".to_vec());
    h.editor.set_current_folder("/h/zilch/bindings");
    h.editor.set_home_folder("/h");
    h.keys("wv");
    let says = |h: &Harness, title: &str| {
        assert!(h.screen().contains(title), "{title}: {}", h.screen());
    };
    says(&h, "─ Visit file: ~/zilch/bindings/ ─");
    h.keys("src/");
    says(&h, "─ Visit file: ~/zilch/bindings/src/ ─");
    h.keys("^U");
    says(&h, "─ Visit file: ~/zilch/bindings/ ─");
    h.keys("../");
    says(&h, "─ Visit file: ~/zilch/ ─");
    h.keys("<Esc>");
    let long = "a-long-name/".repeat(8);
    h.editor.set_current_folder(&format!("/h/{long}last"));
    h.keys("wv");
    says(&h, "─ Visit file: …/");
    says(&h, "/last/ ─");
    h.keys("<Esc>");
}

/// `./` is the folder listed itself, and `../` goes up a folder, or back
/// out of the one listed, as `cd` does (`src/` then `../` is `./`);
/// there's no `../` at the top. The list starts on the current file, if
/// it's there, or else on `./`, which the first Down goes past.
#[test]
fn dot_dot_goes_up() {
    let mut h = with_files();
    h.files.insert("../up.md".into(), b"up\n".to_vec());
    h.keys("wv");
    assert_eq!(prompt(&h), "Visit file: ./");
    assert_eq!(highlighted(&h), "test.txt");
    h.keys("<Down>");
    assert_eq!(prompt(&h), "Visit file: ./");
    h.keys("<Down>");
    assert_eq!(prompt(&h), "Visit file: ../");
    h.keys("<Up>");
    assert_eq!(prompt(&h), "Visit file: ./");
    h.keys("<Down><Enter>");
    assert!(listed(&h, &["up.md"])[0].is_some(), "{}", h.screen());
    h.keys("<Down><Enter>");
    assert_eq!(prompt(&h), "Visit file: ../../");
    h.keys("<Esc>");
    h.keys("wv^Usrc/");
    assert!(
        listed(&h, &["./", "../", "main.rs"])
            .iter()
            .all(Option::is_some)
    );
    h.keys("<Down>");
    assert_eq!(prompt(&h), "Visit file: ./");
    h.keys("<Enter>");
    assert!(listed(&h, &["src/"])[0].is_some(), "{}", h.screen());
    h.keys("<Down><Down><Down><Down><Down>");
    assert_eq!(prompt(&h), "Visit file: notes.txt");
    h.keys("<Esc>");
    // A name typed after `./` is answered without it.
    h.keys("wvnotes.txt");
    assert_eq!(prompt(&h), "Visit file: ./notes.txt");
    h.keys("<Enter>");
    assert_eq!(h.text(), "notes\n");
    assert!(!h.screen().contains("./notes"), "{}", h.screen());
    h.keys("wv^U/");
    let at_top = listed(&h, &["./", "../"]);
    assert!(at_top[0].is_some() && at_top[1].is_none(), "{}", h.screen());
    h.keys("<Esc>");
    // Only while what's typed could be them.
    h.keys("wv.");
    assert!(
        listed(&h, &["./", "../", ".hidden"])
            .iter()
            .all(Option::is_some)
    );
    h.keys("<Backspace>n");
    assert_eq!(listed(&h, &["./", "../"]), [None, None]);
    h.keys("<Esc>");
}

/// A question for a file starts with the folder the last one was named in,
/// listed; emptied, it's the current folder. Sessions keep it, and a macro
/// remembers the folder it started with.
#[test]
fn the_question_starts_where_you_were() {
    let mut h = with_files();
    h.files.insert("../maps/m".into(), b"plan\n".to_vec());
    h.keys("wv../maps/m<Enter>");
    assert_eq!(h.text(), "plan\n");
    h.keys("wv");
    assert_eq!(prompt(&h), "Visit file: ../maps/");
    assert!(
        h.screen().contains("Visit file: ../maps/ "),
        "{}",
        h.screen()
    );
    assert!(listed(&h, &["./", "../", "m"]).iter().all(Option::is_some));
    h.keys("<Down><Down>");
    assert_eq!(prompt(&h), "Visit file: ../");
    h.keys("<Up>");
    assert_eq!(prompt(&h), "Visit file: ../maps/");
    h.keys("<Down><Down>");
    assert_eq!(prompt(&h), "Visit file: ../maps/m");
    h.keys("<Esc>");
    // Enter with the current file highlighted ends the question, as you're
    // in it already.
    let bells = h.bells;
    for keys in ["wv<Enter>", "wc<Enter>", "wvm<Backspace><Enter>"] {
        h.keys(keys);
        assert!(!h.screen().contains("─ Tab "), "{}", h.screen());
        assert_eq!((h.text(), h.bells), ("plan\n".to_string(), bells));
        assert_eq!(h.mode_line_rows().len(), 2, "{}", h.screen());
    }
    // Enter on the folder it started with otherwise lists it, as on any
    // other; with nothing there, the one listed is the current one.
    h.keys("wxnew<Enter>wv<Enter>");
    assert_eq!(prompt(&h), "Visit file: ../maps/");
    assert!(listed(&h, &["m"])[0].is_some(), "{}", h.screen());
    h.keys("^U<Enter>");
    assert_eq!(prompt(&h), "Visit file: ./");
    assert!(listed(&h, &["notes.txt"])[0].is_some(), "{}", h.screen());
    assert_eq!(marked(&h), ["./"]);
    h.keys("^Z");
    assert_eq!(prompt(&h), "Visit file:");
    // So the first Down goes past it.
    assert_eq!(at(&h), "./");
    assert_eq!(marked(&h), ["./"]);
    h.keys("<Down>");
    assert_eq!(
        (prompt(&h).as_str(), highlighted(&h).as_str()),
        ("Visit file: ../", "../")
    );
    h.keys("^Z");
    h.keys(",<Enter>");
    assert_eq!(prompt(&h), "Visit file: ./");
    assert_eq!(h.bells, bells);
    h.keys("<Esc>");
    // For a macro file, nothing means the default.
    h.keys("xg<Enter>");
    assert!(!h.screen().contains("─ Tab "), "{}", h.screen());
    h.keys("wv^U");
    assert_eq!(prompt(&h), "Visit file:");
    assert!(listed(&h, &["notes.txt"])[0].is_some(), "{}", h.screen());
    h.keys("<Esc>");

    let session = h.editor.session().unwrap();
    let mut n = with_files();
    n.editor.restore_session(&session, false);
    n.keys("wv");
    assert_eq!(prompt(&n), "Visit file: ../maps/");
    n.keys("<Esc>");

    h.keys("x[wvm<Enter>x]");
    assert_eq!(h.text(), "plan\n");
    h.keys("wv^Unotes.txt^M");
    assert_eq!(h.text(), "notes\n");
    // Named in the current folder: the next starts there.
    h.keys("wv");
    assert_eq!(prompt(&h), "Visit file: ./");
    h.keys("<Esc>");
    h.keys("<F4>");
    assert_eq!(h.text(), "plan\n");
}

/// Keys typed ahead wait for each folder to be listed, so Tab completes as
/// it would typed slowly.
#[test]
fn tab_completes_keys_typed_ahead() {
    let mut h = with_files();
    h.keys_ahead("wvs<Tab>m<Tab><Enter>");
    assert_eq!(h.text(), "fn main() {}\n");
}

/// A macro answers with what was in the prompt, however it got there: it
/// doesn't list folders or complete. With `\@` the user answers, with the
/// list.
#[test]
fn macros_answer_with_the_file_named() {
    let mut h = with_files();
    h.keys("x[wvs<Tab>m<Tab><Enter>x]");
    assert_eq!(h.text(), "fn main() {}\n");
    h.keys("wcnotes.txt^M");
    // Completing now would find another.
    h.files.insert("src/ma.rs".into(), b"// ma\n".to_vec());
    h.keys("<F4>");
    assert_eq!(h.text(), "fn main() {}\n");

    let mut h = with_files();
    h.keys("x[wv<Down><Down><Down><Down><Down><Enter>x]");
    assert_eq!(h.text(), "notes\n");
    h.keys("wcMakefile^M");
    // Down twice now would find another.
    h.files.insert("a.txt".into(), b"a\n".to_vec());
    h.keys("<F4>");
    assert_eq!(h.text(), "notes\n");

    let mut h = with_files();
    // While it's remembered, the user types a sample, with the list, and
    // the question goes on with it; the macro leaves it out.
    h.keys("x[wv\\\\@s<Tab>m<Tab>");
    assert!(h.screen().contains(" Tab selects "), "{}", h.screen());
    h.keys("^M^Mx]");
    assert_eq!(h.text(), "fn main() {}\n");
    h.keys("wcnotes.txt^M");
    h.keys("<F4>");
    assert!(h.screen().contains(" Tab selects "), "{}", h.screen());
    h.keys("s<Tab>l<Tab>^M");
    assert_eq!(h.text(), "// lib\n");
}

/// A click on a folder lists it; on a file, answers with it. The pointer
/// only shows where it is; the wheel picks.
#[test]
fn the_mouse_picks_a_file() {
    let mut h = with_files();
    h.keys("wv");
    let click = |h: &mut Harness, name: &str| {
        let row = listed(h, &[name])[0].expect(name);
        let col = h.rows()[row].find(name).unwrap();
        let col = h.rows()[row][..col].chars().count() as u16;
        press(h, Button::Left, row as u16, col);
        h.mouse(Release, row as u16, col);
    };
    let row = listed(&h, &["notes.txt"])[0].unwrap() as u16;
    h.mouse(Move, row, 14);
    assert_eq!(prompt(&h), "Visit file: ./");
    h.mouse(ScrollDown, row, 14);
    assert_eq!(prompt(&h), "Visit file: test.txt");
    h.mouse(ScrollUp, row, 14);
    assert_eq!(prompt(&h), "Visit file: notes.txt");
    click(&mut h, "src/");
    assert_eq!(prompt(&h), "Visit file: src/");
    click(&mut h, "lib.rs");
    assert_eq!(h.text(), "// lib\n");
}

/// Tab without a list types a tab, as the original's did; with a menu of
/// answers, it completes with the one selected.
#[test]
fn tab_completes_answers_too() {
    let mut h = with_files();
    h.keys("^Ga<Tab>");
    // Shown as control characters are at the prompt.
    assert!(prompt(&h).ends_with("a^I"), "{}", prompt(&h));
    h.keys("<Esc>");
    let mut h = typing();
    h.keys("<A-z>bmru<Tab>");
    assert!(prompt(&h).ends_with("? Rust"), "{}", prompt(&h));
    h.keys("<Enter>");
    assert_eq!(h.message(), "Language is now Rust.");
}

/// A list of files is one column, as tall as there's room for, and says
/// which part of it shows when it scrolls.
#[test]
fn a_long_list_of_files_is_one_column() {
    let mut h = Harness::new(160, 30, "one\n");
    for i in 0..40 {
        h.files.insert(format!("file-{i:02}.md"), b"x\n".to_vec());
    }
    h.keys("wv");
    // Scrolled to the current file, the last of them.
    assert!(h.screen().contains(" (28–43 of 43) "), "{}", h.screen());
    h.keys("<Down>");
    let rows = h.rows();
    let top = rows.iter().position(|r| r.contains("┌─")).unwrap();
    assert_eq!(top, 0, "{}", h.screen());
    assert!(
        rows[top].contains("Visit file: ./ (1–27 of 43)"),
        "{}",
        h.screen()
    );
    assert!(rows[1..28].iter().all(|r| r.matches('│').count() == 2));
    assert!(
        !rows
            .iter()
            .any(|r| r.contains("file-0") && r.contains("file-3"))
    );
    h.keys("<Esc>");
}

/// What Zilch puts in the question is in full, as the list's title has it:
/// the folder it starts with, and names picked. The files are still named
/// as shortly as they can be, from the folder Zilch started in.
#[test]
fn folders_and_picks_are_in_full() {
    let mut h = with_files();
    h.editor.set_current_folder("/h/zilch/bindings");
    h.editor.set_home_folder("/h");
    h.files.insert("../maps/m".into(), b"plan\n".to_vec());
    h.files.insert("~/asteroids/a".into(), b"x\n".to_vec());
    h.keys("wv");
    assert_eq!(prompt(&h), "Visit file: ~/zilch/bindings/");
    let first = listed(&h, &["./", "../", "src/"]);
    assert!(first.iter().all(Option::is_some), "{}", h.screen());
    assert_eq!(highlighted(&h), "test.txt");
    h.keys("<Down><Down>");
    assert_eq!(prompt(&h), "Visit file: ~/zilch/");
    h.keys("<Down>");
    assert_eq!(prompt(&h), "Visit file: ~/zilch/bindings/src/");
    h.keys("^Zno<Tab>");
    assert_eq!(
        prompt(&h),
        "Visit file: ~/zilch/bindings/notes.txt,~/zilch/bindings/"
    );
    h.keys("<Enter>");
    assert_eq!(h.text(), "notes\n");
    let path = |h: &Harness| format!("{:?}", h.editor.session().unwrap());
    assert!(path(&h).contains("\"notes.txt\""), "{}", path(&h));
    assert!(!path(&h).contains("~/zilch"), "{}", path(&h));
    // Cleared, the folder comes back with the first character typed, the
    // two undone together; `/`, `~` and `..` are as ever.
    h.keys("wv^Uno");
    assert_eq!(prompt(&h), "Visit file: ~/zilch/bindings/no");
    assert!(listed(&h, &["notes.txt"])[0].is_some(), "{}", h.screen());
    h.keys("^Z");
    assert_eq!(prompt(&h), "Visit file:");
    h.keys("^Y");
    assert_eq!(prompt(&h), "Visit file: ~/zilch/bindings/no");
    h.keys("^U/e");
    assert_eq!(prompt(&h), "Visit file: /e");
    h.keys("^U~/a");
    assert_eq!(prompt(&h), "Visit file: ~/a");
    h.keys("^U../maps/m<Enter>");
    assert_eq!(h.text(), "plan\n");
    // What's typed may be short; completed, it's in full.
    h.keys("wv../ma<Tab>");
    assert_eq!(prompt(&h), "Visit file: ~/zilch/maps/");
    h.keys("m<Enter>wv");
    assert_eq!(h.text(), "plan\n");
    assert_eq!(prompt(&h), "Visit file: ~/zilch/maps/");
    h.keys("^U~/asteroids/a<Enter>wv");
    assert_eq!(prompt(&h), "Visit file: ~/asteroids/");
    h.keys("<Esc>");
    // A macro has the short name, so it does the same in another folder.
    h.keys("x[wv^U../bindings/no<Tab><Enter>x]");
    assert_eq!(h.text(), "notes\n");
    h.keys("wc~/asteroids/a<Enter>");
    h.editor.set_current_folder("/h/elsewhere");
    h.keys("<F4>");
    assert_eq!(h.text(), "notes\n");

    // Outside the home folder, from the top.
    let mut h = with_files();
    h.editor.set_current_folder("/srv/x");
    h.editor.set_home_folder("/h");
    h.keys("wv");
    assert_eq!(prompt(&h), "Visit file: /srv/x/");
    h.keys("no<Tab><Enter>");
    assert_eq!(h.text(), "notes\n");
    assert!(path(&h).contains("\"notes.txt\""), "{}", path(&h));
}

/// As in Emacs, a name starts over at a separator typed right after one,
/// or at `~/` right after one: what was before it goes, so the folder the
/// question started with needn't be cleared first. A macro's answer starts
/// over the same way.
#[test]
fn a_name_starts_over() {
    let mut h = with_files();
    h.files.insert("/etc/hosts".into(), b"hosts\n".to_vec());
    h.files.insert("../maps/m".into(), b"plan\n".to_vec());
    h.keys("wv../maps/m<Enter>");
    h.keys("wv");
    assert_eq!(prompt(&h), "Visit file: ../maps/");
    h.keys("/");
    assert_eq!(prompt(&h), "Visit file: /");
    h.keys("etc/hosts<Enter>");
    assert_eq!(h.text(), "hosts\n");
    h.keys("wv~/");
    assert_eq!(prompt(&h), "Visit file: ~/");
    h.keys("<Esc>");
    // Typed in the middle, too, the cursor staying after it.
    h.keys("wvsrc/x<Left>/");
    assert_eq!(prompt(&h), "Visit file: /x");
    h.keys("<Esc>");

    h.keys("wv^U../maps/m<Enter>");
    h.keys("x[wv/etc/hosts<Enter>x]");
    assert_eq!(h.text(), "hosts\n");
    h.keys("wv^Unotes.txt<Enter>");
    h.keys("<F4>");
    assert_eq!(h.text(), "hosts\n");
}

/// A file named another way, from `~`, in full or with `..`, is the same
/// buffer, not a second one.
#[test]
fn one_file_is_one_buffer_however_named() {
    let mut h = with_files();
    h.editor.set_current_folder("/h/zilch/bindings");
    h.editor.set_home_folder("/h");
    h.keys("wv^Unotes.txt<Enter>");
    h.keys("`x<Esc>");
    for name in [
        "~/zilch/bindings/notes.txt",
        "/h/zilch/bindings/notes.txt",
        "../../zilch/./bindings/notes.txt",
    ] {
        h.keys("wv^Umakefile<Enter>");
        h.keys(&format!("wv^U{name}<Enter>"));
        assert_eq!(h.text(), "xnotes\n", "{name}");
    }
}

/// New: `^Z` at a prompt takes back the last change to the answer, and
/// `^Y` or Ctrl+Shift+Z puts it back. Characters typed in a row are one
/// change; a deletion, a pick from the list and a name starting over are
/// each one of their own, so a `/` typed by mistake comes straight back.
#[test]
fn a_prompt_has_undo() {
    let mut h = with_files();
    h.files.insert("../maps/m".into(), b"plan\n".to_vec());
    h.keys("wv../maps/m<Enter>");
    h.keys("wv/");
    assert_eq!(prompt(&h), "Visit file: /");
    h.keys("^Z");
    assert_eq!(prompt(&h), "Visit file: ../maps/");
    assert!(listed(&h, &["m"])[0].is_some(), "{}", h.screen());
    h.keys("^Y");
    assert_eq!(prompt(&h), "Visit file: /");
    h.keys("^Z");
    h.keys("abc<Backspace>d");
    assert_eq!(prompt(&h), "Visit file: ../maps/abd");
    let steps = [
        "Visit file: ../maps/ab",
        "Visit file: ../maps/abc",
        "Visit file: ../maps/",
    ];
    for step in steps {
        h.keys("^Z");
        assert_eq!(prompt(&h), step);
    }
    // What the question started with isn't a change.
    let bells = h.bells;
    h.keys("^Z");
    assert_eq!(prompt(&h), "Visit file: ../maps/");
    assert_eq!(h.bells, bells + 1);
    h.keys("^Y<C-S-z>");
    assert_eq!(prompt(&h), "Visit file: ../maps/ab");
    h.keys("<Esc>");
    // A pick from the list is a change.
    h.keys("wv<Down><Down>");
    assert_eq!(prompt(&h), "Visit file: ../");
    h.keys("^Z");
    assert_eq!(prompt(&h), "Visit file: ../maps/");
    h.keys("m<Enter>");
    assert_eq!(h.text(), "plan\n");
    // A macro answers with what undoing left.
    h.keys("x[wv/^Zm<Enter>x]");
    assert_eq!(h.text(), "plan\n");
    h.keys("wv^Unotes.txt<Enter><F4>");
    assert_eq!(h.text(), "plan\n");
}

/// Going through the list is one step for `^Z`, back to what was there
/// before, and never lists the folders gone past; `^Y` selects the pick
/// again in its list. A folder that was listed is a step.
#[test]
fn undo_does_not_list_folders_gone_past() {
    let mut h = with_files();
    for name in ["crates/in-crates", "maps/in-maps", "plan.md"] {
        h.files.insert(format!("../{name}"), b"x\n".to_vec());
    }
    // The list is of `../`, not of a folder in it.
    let outside = |h: &Harness| {
        let on = listed(h, &["crates/", "maps/", "in-crates", "in-maps"]);
        assert!(on[0].is_some() && on[1].is_some(), "{}", h.screen());
        assert!(on[2].is_none() && on[3].is_none(), "{}", h.screen());
    };
    h.keys("wv../<Down><Down><Down>");
    assert_eq!(prompt(&h), "Visit file: ../maps/");
    h.keys("^Z");
    let typed = prompt(&h);
    assert!(typed.ends_with("../"), "{typed}");
    outside(&h);
    h.keys("^Y");
    assert_eq!(prompt(&h), "Visit file: ../maps/");
    assert_eq!(highlighted(&h), "maps/");
    outside(&h);
    // On from there, and back to it: the pick, in its list.
    h.keys("^U");
    assert!(listed(&h, &["notes.txt"])[0].is_some(), "{}", h.screen());
    h.keys("^Z");
    assert_eq!(prompt(&h), "Visit file: ../maps/");
    assert_eq!(highlighted(&h), "maps/");
    outside(&h);
    // Listed with Tab, it's a step: back to it, then to before the list.
    h.keys("<Tab><Down><Down>");
    assert_eq!(prompt(&h), "Visit file: ../maps/in-maps");
    h.keys("^Z");
    assert_eq!(prompt(&h), "Visit file: ../maps/");
    assert!(listed(&h, &["in-maps"])[0].is_some(), "{}", h.screen());
    h.keys("^Z");
    assert_eq!(prompt(&h), typed);
    outside(&h);
    h.keys("<Esc>");
}

/// `~/` after a separator starts a name over, but `~` alone doesn't, as a
/// file's name can begin with it. With just `~`, the list offers `~/`, and
/// Return or Tab lists it.
#[test]
fn tilde_is_home_before_a_separator() {
    let mut h = with_files();
    for name in ["../maps/m", "../maps/~lock", "~/in-home", "~/~lock"] {
        h.files
            .insert(name.into(), format!("{name}\n").into_bytes());
    }
    h.keys("wv../maps/m<Enter>wv~");
    assert_eq!(prompt(&h), "Visit file: ../maps/~");
    assert!(listed(&h, &["~lock"])[0].is_some(), "{}", h.screen());
    h.keys("/");
    assert_eq!(prompt(&h), "Visit file: ~/");
    assert!(listed(&h, &["in-home"])[0].is_some(), "{}", h.screen());
    h.keys("^Z");
    assert_eq!(prompt(&h), "Visit file: ../maps/~");
    h.keys("lock<Enter>");
    assert_eq!(h.text(), "../maps/~lock\n");
    h.keys("wv~/~lock<Enter>");
    assert_eq!(h.text(), "~/~lock\n");
    h.keys("wv^U~");
    assert!(listed(&h, &["~/"])[0].is_some(), "{}", h.screen());
    h.keys("<Enter>");
    assert_eq!(prompt(&h), "Visit file: ~/");
    h.keys("in<Tab><Enter>");
    assert_eq!(h.text(), "~/in-home\n");
    // In a macro too.
    h.keys("x[wv~/~lock<Enter>x]");
    h.keys("wv^U../maps/m<Enter><F4>");
    assert_eq!(h.text(), "~/~lock\n");
}

/// `wv` and `wc` take wildcards in a file's name, as the original's did
/// (`BUFFER.RAT:65-98`): the list is the files they match, and Return opens
/// them all, the first here and each other on a page of its own.
#[test]
fn wildcards_open_every_file_they_match() {
    let mut h = with_files();
    for name in ["src/a.rs", "src/b.txt", "src/deep/c.rs", "src/.d.rs"] {
        h.files
            .insert(name.into(), format!("{name}\n").into_bytes());
    }
    h.keys("wvsrc/*.rs");
    let on = listed(
        &h,
        &["a.rs", "lib.rs", "main.rs", "b.txt", "deep/", "./", ".d.rs"],
    );
    assert!(on[..3].iter().all(Option::is_some), "{}", h.screen());
    assert!(on[3..].iter().all(Option::is_none), "{}", h.screen());
    assert!(h.screen().contains("src/ (3 files) "), "{}", h.screen());
    assert!(h.screen().contains(" Enter opens all "), "{}", h.screen());
    // All of them highlighted, as Return opens them all.
    let lit = highlighted(&h);
    assert!(
        ["a.rs", "lib.rs", "main.rs"]
            .iter()
            .all(|n| lit.contains(n)),
        "{lit}"
    );
    // Ctrl+click takes one out, naming the others; undo brings it back.
    ctrl_click(&mut h, "lib.rs");
    assert_eq!(prompt(&h), "Visit file: src/a.rs,src/main.rs,src/");
    assert_eq!(marked(&h), ["a.rs", "main.rs"]);
    h.keys("^Z");
    assert_eq!(prompt(&h), "Visit file: ./src/*.rs");
    assert!(h.screen().contains(" Enter opens all "), "{}", h.screen());
    h.keys("<Enter>");
    assert_eq!(h.text(), "src/a.rs\n");
    assert_eq!(h.mode_line_rows().len(), 2, "{}", h.screen());
    assert!(h.message().starts_with("Opened 3 files"), "{}", h.message());
    // The others, read when their pages are shown.
    h.keys("<A-+>");
    assert_eq!(h.text(), "// lib\n");
    assert_eq!(h.mode_line_rows().len(), 1, "{}", h.screen());
    h.keys("<A-+>");
    assert_eq!(h.text(), "fn main() {}\n");
    h.keys("<A--><A-->");
    assert_eq!(h.text(), "src/a.rs\n");

    // In this window; with one match, only it; a pick is only that one.
    let mut h = with_files();
    h.keys("wcM*");
    assert!(h.screen().contains(" Enter opens it "), "{}", h.screen());
    h.keys("<Enter>");
    assert_eq!(h.text(), "all:\n");
    assert_eq!(h.mode_line_rows().len(), 1);
    h.keys("wc^U*.txt<Down>");
    assert_eq!(highlighted(&h).matches(".txt").count(), 1, "{}", h.screen());
    h.keys("<Enter>");
    assert_eq!(h.text(), "notes\n");
    let here = h.message().to_string();
    assert!(!here.contains("Opened"), "{here}");
}

/// What wildcards can't do says so, and a file's own name isn't a pattern.
#[test]
fn wildcards_that_open_nothing() {
    let mut h = with_files();
    h.files.insert("a[1].txt".into(), b"brackets\n".to_vec());
    h.files.insert("a1.txt".into(), b"one\n".to_vec());
    let before = h.text();
    h.keys("wv*.zip<Enter>");
    assert_eq!(h.message(), "No files match *.zip.");
    assert_eq!(h.text(), before);
    assert_eq!(h.mode_line_rows().len(), 1, "{}", h.screen());
    h.keys("wva[1].txt<Enter>");
    assert_eq!(h.text(), "brackets\n");
    h.keys("wc^Ua[0-9].txt<Enter>");
    assert_eq!(h.text(), "one\n");
    // Where only one file will do, they're only characters.
    h.keys("fi^U*.txt");
    assert!(!h.screen().contains("Enter opens"), "{}", h.screen());
    h.keys("<Esc>");
}

/// A macro opens what matches when it runs; from the buffer list, the pages
/// are of the windows behind it.
#[test]
fn wildcards_in_macros_and_views() {
    let mut h = with_files();
    h.keys("x[wcsrc/*.rs<Enter>x]");
    assert_eq!(h.text(), "// lib\n");
    let mut h = with_files();
    h.keys("x[wc^Usrc/l*<Enter>x]");
    h.files.insert("src/la.rs".into(), b"la\n".to_vec());
    h.keys("<F4>");
    assert_eq!(h.text(), "la\n");
    h.keys("<A-+>");
    assert_eq!(h.text(), "// lib\n");

    let mut h = with_files();
    h.keys("^Pwv^Usrc/*<Enter>");
    assert_eq!(h.text(), "// lib\n");
    assert_eq!(h.mode_line_rows().len(), 2, "{}", h.screen());
    h.keys("<A-+>");
    assert_eq!(h.text(), "fn main() {}\n");
    h.keys("<A-->");
    assert_eq!(h.mode_line_rows().len(), 2, "{}", h.screen());
}

/// Case counts in the list of files, as Return opens what's typed, but not
/// on Windows, whose names ignore it.
#[test]
fn case_counts_but_not_on_windows() {
    let mut h = with_files();
    h.keys("wvm");
    assert!(listed(&h, &["Makefile"])[0].is_none(), "{}", h.screen());
    h.keys("^UM");
    assert!(listed(&h, &["Makefile"])[0].is_some(), "{}", h.screen());
    h.keys("<Esc>");
    h.editor.set_current_folder("C:\\me");
    h.keys("wv^Um");
    assert_eq!(prompt(&h), "Visit file: C:/me/m");
    assert!(listed(&h, &["Makefile"])[0].is_some(), "{}", h.screen());
    // A drive starts over.
    h.keys("^UD:/x");
    assert_eq!(prompt(&h), "Visit file: D:/x");
    h.keys("^Um");
    h.keys("<Tab><Enter>");
    assert_eq!(h.text(), "all:\n");
}

/// New: `wb` and `wx` list the buffers as `wv` does files: what's typed
/// narrows them, Tab completes, Up and Down pick, moving off the
/// current one. A name that's none of them is still a new buffer.
#[test]
fn a_question_for_a_buffer_lists_them() {
    let mut h = with_files();
    h.files.insert("Notes".into(), b"capital\n".to_vec());
    h.keys("wcnotes.txt<Enter>wcMakefile<Enter>wcNotes<Enter>wb");
    let all = ["Makefile", "Notes", "notes.txt", "test.txt"];
    let on = listed(&h, &all);
    assert!(on.iter().all(Option::is_some), "{}", h.screen());
    assert!(on.is_sorted(), "{}", h.screen());
    assert_eq!(prompt(&h), "Visit buffer:");
    // `Notes` is the current one.
    for (key, next) in [("<Down>", "notes.txt"), ("<Up>", "Makefile")] {
        h.keys(key);
        assert_eq!(prompt(&h), format!("Visit buffer: {next}"));
        h.keys("^Z");
        assert_eq!(prompt(&h), "Visit buffer:");
    }
    h.keys("n");
    let on = listed(&h, &all);
    assert!(on[2].is_some() && on[1].is_none(), "{}", h.screen());
    h.keys("<Tab>");
    assert_eq!(prompt(&h), "Visit buffer: notes.txt,");
    h.keys("<Enter>");
    assert_eq!(h.text(), "notes\n");
    assert_eq!(h.mode_line_rows().len(), 2, "{}", h.screen());
    // In this window.
    h.keys("wx<Up><Enter>");
    assert_eq!(h.text(), "capital\n");
    assert_eq!(h.mode_line_rows().len(), 2, "{}", h.screen());
    // Return with none named leaves you in the one you're in.
    h.keys("wx<Enter>");
    assert_eq!(h.text(), "capital\n");
    assert!(!h.screen().contains("─ Tab "), "{}", h.screen());
    // A buffer's name isn't a path: `/` and `~` are only characters.
    h.keys("wxa/../b/<Enter>");
    assert_eq!(h.text(), "");
    h.keys("wx~<Enter>wxa<Tab>");
    assert_eq!(prompt(&h), "Change to buffer: a/../b/,");
    h.keys("<Enter>");
    h.keys("wx~<Enter>wxtest.txt<Enter>");
    assert_eq!(h.text(), "one\n");
}

/// New: `wb` and `wx` take several names, as `wv` and `wc` do: after a comma
/// on the same page, after a space on a new one, in quotes if they have
/// either; the list is for the last. A buffer's whole name needs no quotes.
#[test]
fn several_buffers_at_once() {
    let start = || {
        let mut h = with_files();
        h.keys("wcnotes.txt<Enter>wcMakefile<Enter>wx");
        h.paste("\"my notes\"");
        h.keys("<Enter>wctest.txt<Enter>");
        assert_eq!(h.text(), "one\n");
        h
    };
    let mut h = start();
    h.keys("wbno<Tab>");
    assert_eq!(prompt(&h), "Visit buffer: notes.txt,");
    let all = ["Makefile", "my notes", "notes.txt", "test.txt"];
    assert!(listed(&h, &all).iter().all(Option::is_some));
    h.keys("my<Tab>");
    assert_eq!(prompt(&h), "Visit buffer: notes.txt,\"my notes\",");
    // The list stays on the one just named, and Down and Up leave it.
    assert_eq!(at(&h), "my notes");
    h.keys("<Down>");
    let named = "Visit buffer: notes.txt,\"my notes\",";
    assert_eq!(prompt(&h), format!("{named}notes.txt"));
    h.keys("^Z<Up>");
    assert_eq!(prompt(&h), format!("{named}Makefile"));
    h.keys("^ZMa<Tab><Enter>");
    assert_eq!(names(&h), ["test.txt", "notes.txt", "my notes", "Makefile"]);
    assert_eq!(h.text(), "notes\n");
    assert_eq!(h.message(), "Opened 3 buffers.");
    // Spaces: each on a new page, this one staying. A trailing separator is
    // nothing.
    let mut h = start();
    h.keys("wxnotes.txt Makefile,new ,<Enter>");
    assert_eq!(names(&h), ["notes.txt"]);
    assert!(
        h.message().starts_with("Opened 3 buffers, 2 on new pages;"),
        "{}",
        h.message()
    );
    h.keys("<A-+>");
    assert_eq!(names(&h), ["Makefile", "new"]);
    // The whole answer is a buffer's name.
    let mut h = start();
    h.keys("wxmy notes<Enter>");
    assert_eq!(names(&h), ["my notes"]);
    assert_eq!(h.message(), "");
    h.keys("wx,<Enter>");
    assert_eq!(names(&h), ["my notes"]);
}

/// A pick from the list of buffers is in the macro by name.
#[test]
fn a_buffer_picked_is_remembered_by_name() {
    let mut h = with_files();
    h.keys("wcnotes.txt<Enter>x[wx<Down><Enter>x]");
    assert_eq!(h.text(), "one\n");
    h.keys("wcMakefile<Enter><F4>");
    assert_eq!(h.text(), "one\n");
}

/// The names on the mode lines, from the top, without their mode's letter.
fn names(h: &Harness) -> Vec<String> {
    let rows = h.rows();
    let bars = h.mode_line_rows().into_iter();
    let name = |r: &str| {
        let r = r.split_once("> ").map_or(r, |(_, r)| r);
        r.split("  ").next().unwrap_or_default().to_string()
    };
    bars.map(|r| name(&rows[r])).collect()
}

/// `wv` and `wc` take several names. Those separated by commas: windows of the same
/// height, in the room of the current one, the first file's current. Each
/// wildcard match after the first has its own page.
#[test]
fn several_files_share_the_page() {
    let mut h = with_files();
    h.keys("wv^U");
    h.paste("notes.txt, src/lib.rs ,Makefile");
    h.keys("<Enter>");
    assert_eq!(names(&h), ["test.txt", "notes.txt", "lib.rs", "Makefile"]);
    assert_eq!(h.mode_line_rows(), [5, 11, 17, 22]);
    assert_eq!(h.text(), "notes\n");
    assert_eq!(h.message(), "Opened 3 files.");
    // In place of the current one, the others staying as they are.
    let mut h = with_files();
    h.keys("whwc^UMakefile,src/*.rs,<Backspace><Backspace><Backspace><Backspace>notes.txt<Enter>");
    assert_eq!(h.text(), "all:\n");
    assert_eq!(h.mode_line_rows()[0], 11, "{}", h.screen());
    let mut h = with_files();
    h.keys("wc^U");
    h.paste("Makefile,src/*.rs,notes.txt");
    h.keys("<Enter>");
    assert_eq!(names(&h), ["Makefile", "lib.rs", "notes.txt"]);
    let message = h.message();
    assert!(
        message.starts_with("Opened 4 files, 1 on new pages;"),
        "{message}"
    );
    h.keys("<A-+>");
    assert_eq!(names(&h), ["main.rs"]);
    h.keys("<A-->");
    assert_eq!(h.text(), "all:\n");
    // Those there's no room for go on a new page, which they share.
    let mut h = with_files();
    h.keys("wv^Ua,b,c,d,e,f<Enter>");
    assert_eq!(names(&h), ["test.txt", "a", "b", "c"]);
    // Reading them adds to the message, as they're new.
    let message = h.message();
    assert!(
        message.starts_with("Opened 6 files, 3 on new pages;"),
        "{message}"
    );
    assert!(message.ends_with(" New: a, b, c"), "{message}");
    h.keys("<A-+>");
    assert_eq!(names(&h), ["d", "e", "f"]);
    h.keys("<A-->wo");
    // An empty name is none, nor is a folder; one problem doesn't stop the
    // rest.
    h.keys("wc,notes.txt,,*.zip,no/x*,<Enter>");
    assert_eq!(h.text(), "notes\n");
    let message = h.message();
    assert!(message.starts_with("No files match *.zip. "), "{message}");
    assert_eq!(names(&h), ["notes.txt"]);
    h.keys("wc^U,, <Enter>");
    assert_eq!(names(&h), ["notes.txt"]);
}

/// Spaces alone start a page, as on the command line.
#[test]
fn spaces_start_pages() {
    let mut h = with_files();
    h.keys("wve f x y<Enter>");
    assert_eq!(names(&h), ["test.txt", "e"]);
    let message = h.message();
    assert!(
        message.starts_with("Opened 4 files, 3 on new pages;"),
        "{message}"
    );
    for name in ["f", "x", "y"] {
        h.keys("<A-+>");
        assert_eq!(names(&h), [name]);
    }
    // Commas and spaces; each other match is on a page after its name's.
    let mut h = with_files();
    h.keys("wc");
    h.paste("a,b no*.txt , c  src/*,d ");
    h.keys("<Enter>");
    for page in [
        &["a", "b"][..],
        &["notes.txt", "c"],
        &["lib.rs", "d"],
        &["main.rs"],
    ] {
        assert_eq!(names(&h), page);
        h.keys("<A-+>");
    }
    // Nothing on the first page: the next is this one.
    let mut h = with_files();
    h.keys("wc*.zip notes.txt b<Enter>");
    assert_eq!(names(&h), ["notes.txt"]);
    assert!(h.message().starts_with("No files match *.zip. Opened 2"));
}

/// Each name starts in the folder of the one before, as the first does in
/// the last used; with nothing after it, it's no name.
#[test]
fn the_next_name_starts_in_the_same_folder() {
    let mut h = with_files();
    h.keys("wvsr<Tab>l<Tab> ");
    assert_eq!(prompt(&h), "Visit file: src/lib.rs src/");
    assert!(listed(&h, &["main.rs"])[0].is_some(), "{}", h.screen());
    // Another separator takes its place.
    h.keys(",");
    assert_eq!(prompt(&h), "Visit file: src/lib.rs,src/");
    h.keys(" ");
    assert_eq!(prompt(&h), "Visit file: src/lib.rs src/");
    h.keys("<Up>");
    assert_eq!(prompt(&h), "Visit file: src/lib.rs ./");
    h.keys("^Usrc/lib.rs");
    assert_eq!(prompt(&h), "Visit file: src/lib.rs");
    // Undoing, or deleting it, leaves the separator.
    h.keys(",^Z");
    assert_eq!(prompt(&h), "Visit file: src/lib.rs,");
    h.keys("^Y^U");
    h.keys("src/lib.rs,<Backspace><Backspace><Backspace><Backspace>");
    assert_eq!(prompt(&h), "Visit file: src/lib.rs,");
    h.keys("M<Tab> ");
    assert_eq!(prompt(&h), "Visit file: src/lib.rs,Makefile ./");
    // `/` and `~/` start over.
    h.keys("~/a,");
    assert_eq!(prompt(&h), "Visit file: src/lib.rs,Makefile ~/a,~/");
    h.keys("/etc/x ");
    assert_eq!(
        prompt(&h),
        "Visit file: src/lib.rs,Makefile ~/a,/etc/x /etc/"
    );
    h.keys("^Usrc/lib.rs,m<Tab> <Enter>");
    assert_eq!(names(&h), ["test.txt", "lib.rs", "main.rs"]);
    assert_eq!(h.message(), "Opened 2 files.");
    // A folder with a space is in quotes, left open for the rest.
    let mut h = with_files();
    h.files.insert("my dir/a b.txt".into(), b"ab\n".to_vec());
    h.files.insert("my dir/c".into(), b"c\n".to_vec());
    h.keys("wvm<Tab>a<Tab>,");
    assert_eq!(prompt(&h), "Visit file: \"my dir/a b.txt\",\"my dir/");
    h.keys("c<Tab><Enter>");
    assert_eq!(names(&h), ["test.txt", "a b.txt", "c"]);
    h.keys("wv");
    assert_eq!(prompt(&h), "Visit file: \"my dir/");
    h.keys("<Enter>");
    assert!(!h.screen().contains("─ Tab "), "{}", h.screen());
    assert_eq!(names(&h).len(), 3);
    // Where only one file will do, a space is only a character.
    h.keys("bi^Usrc/x y,");
    assert_eq!(prompt(&h), "Insert file: src/x y,");
    h.keys("<Esc>");
}

/// The list, Tab, Up and Down are for the last name, the
/// names before it staying.
#[test]
fn the_list_is_for_the_last_name() {
    let mut h = with_files();
    h.files.insert("Smith, John.txt".into(), b"john\n".to_vec());
    h.keys("wvno<Tab>");
    assert_eq!(prompt(&h), "Visit file: notes.txt,./");
    let on = listed(&h, &["./", "Makefile", "src/", "notes.txt"]);
    assert!(on.iter().all(Option::is_some), "{}", h.screen());
    // It starts on the one just named, which Up and Down leave, and Tab
    // takes out again.
    assert_eq!(at(&h), "notes.txt");
    h.keys("<Tab>");
    assert_eq!(prompt(&h), "Visit file: ./");
    h.keys("^Z<Down>");
    assert_eq!(prompt(&h), "Visit file: notes.txt,\"Smith, John.txt\"");
    h.keys("^Z<Up>");
    assert_eq!(prompt(&h), "Visit file: notes.txt,Makefile");
    // In another folder, on `./`, as ever.
    h.keys("^Zsrc/");
    assert_eq!(at(&h), "./");
    h.keys("<Backspace><Backspace><Backspace><Backspace>");
    assert_eq!(prompt(&h), "Visit file: notes.txt,./");
    h.keys("sr<Tab>");
    assert_eq!(prompt(&h), "Visit file: notes.txt,src/");
    assert!(listed(&h, &["lib.rs"])[0].is_some(), "{}", h.screen());
    h.keys("<Down><Down>");
    let picked = prompt(&h);
    h.keys("^Z^Y");
    assert_eq!(prompt(&h), picked);
    h.keys("^Zl<Tab><Backspace><Backspace><Backspace><Backspace>M<Tab>");
    assert_eq!(prompt(&h), "Visit file: notes.txt,src/lib.rs,Makefile,./");
    // A folder picked is listed by Return; a name starts over by itself.
    h.keys("<Backspace><Backspace>src/..//");
    assert_eq!(
        prompt(&h),
        "Visit file: notes.txt,src/lib.rs,Makefile,/",
        "{}",
        h.screen()
    );
    h.keys("<Backspace>sr<Down><Enter>l");
    assert!(listed(&h, &["lib.rs"])[0].is_some(), "{}", h.screen());
    assert!(listed(&h, &["main.rs"])[0].is_none(), "{}", h.screen());
    h.keys("^U*.txt,src/*");
    assert!(h.screen().contains("src/ (2 files) "), "{}", h.screen());
    h.keys("<Enter>");
    assert_eq!(names(&h), ["test.txt", "notes.txt", "lib.rs"]);
}

/// A name with a comma or a space is quoted when picked; in a macro or a
/// paste without quotes, it's the file of that name if there is one.
#[test]
fn quotes_keep_a_comma_in_a_name() {
    let mut h = with_files();
    h.files.insert("Smith, John.txt".into(), b"john\n".to_vec());
    h.files.insert("a,b/c d.txt".into(), b"deep\n".to_vec());
    h.files.insert("'tis.txt".into(), b"tis\n".to_vec());
    h.keys("wcSm<Tab>");
    assert_eq!(prompt(&h), "Change to file: \"Smith, John.txt\",./");
    h.keys("<Enter>");
    assert_eq!(h.text(), "john\n");
    h.keys("wca<Tab>");
    assert_eq!(prompt(&h), "Change to file: \"a,b/");
    h.keys("c<Tab>");
    assert_eq!(prompt(&h), "Change to file: \"a,b/c d.txt\",\"a,b/");
    h.keys("<Backspace><Backspace><Backspace><Backspace><Backspace>no<Tab><Enter>");
    assert_eq!(names(&h), ["c d.txt", "notes.txt"]);
    h.keys("wo");
    for (typed, text) in [
        ("Smith, John.txt", "john\n"),
        ("\"a,b/c d.txt", "deep\n"),
        ("'tis.txt", "tis\n"),
        ("a,b/c d.txt", "deep\n"),
        ("\"notes.txt\"", "notes\n"),
        ("./'Smith, John.txt'", "john\n"),
    ] {
        h.keys("wc^U");
        h.paste(typed);
        h.keys("<Enter>");
        assert_eq!(h.text(), text, "{typed} {}", h.message());
        assert_eq!(names(&h).len(), 1, "{typed}");
    }
    // New files.
    h.keys("wc^U\"x, y.txt\"<Enter>");
    assert_eq!(names(&h), ["x, y.txt"]);
    h.keys("wc^U[id].tsx<Enter>");
    assert_eq!(names(&h), ["[id].tsx"]);
    // Where only one file will do, a comma is only a character.
    h.keys("bi^Ux,no<Tab>");
    assert_eq!(prompt(&h), "Insert file: x,no");
    h.keys("<Esc>");
}

/// In a macro, and from the buffer list.
#[test]
fn several_files_in_macros_and_views() {
    let mut h = with_files();
    h.keys("x[wc^UM<Tab>,no<Tab><Enter>x]wo");
    h.keys("wc^Usrc/lib.rs<Enter><F4>");
    assert_eq!(names(&h), ["Makefile", "notes.txt"]);
    let mut h = with_files();
    h.keys("^Pwv^UMakefile,notes.txt<Enter>");
    assert_eq!(names(&h).len(), 3, "{}", h.screen());
    assert_eq!(h.text(), "all:\n");
}

/// A click with Ctrl on an entry of the list.
fn ctrl_click(h: &mut Harness, name: &str) {
    let rows = h.rows();
    let on = |r: &String| {
        [" ", ">"]
            .iter()
            .any(|m| r.contains(&format!("│{m}{name} ")))
    };
    let row = rows.iter().position(on).expect(name) as u16;
    let col = rows[row as usize]
        .chars()
        .position(|c| c == '│')
        .expect("a list");
    h.mouse_event(Mouse {
        mods: Mods(Mods::CTRL),
        ..Mouse::left(Press, row, col as u16 + 3)
    });
    h.finish_work();
}

/// The entries of the list that are marked.
fn marked(h: &Harness) -> Vec<String> {
    let frame = h.editor.render();
    let lit = frame.rows.iter().flat_map(|r| &r.spans);
    let lit = lit.filter(|s| s.style == Style::MenuSelected);
    lit.map(|s| s.text.trim_matches([' ', '>']).to_string())
        .collect()
}

/// The entry the list's cursor, its `>`, is on.
fn at(h: &Harness) -> String {
    let rows = h.rows();
    let at = rows.iter().find_map(|r| r.split_once("│>"));
    at.map(|(_, r)| r.split('│').next().unwrap_or("").trim().to_string())
        .unwrap_or_default()
}

#[test]
fn ctrl_click_names_several() {
    let mut h = with_files();
    h.editor.set_current_folder("/h/zilch");
    h.editor.set_home_folder("/h");
    h.files.insert("a b".into(), b"ab\n".to_vec());
    h.keys("wv");
    ctrl_click(&mut h, "notes.txt");
    assert_eq!(prompt(&h), "Visit file: ~/zilch/notes.txt,~/zilch/");
    assert_eq!(marked(&h), ["notes.txt"]);
    assert_eq!(highlighted(&h), "notes.txt");
    ctrl_click(&mut h, "a b");
    let both = "Visit file: ~/zilch/notes.txt,\"~/zilch/a b\",~/zilch/";
    assert_eq!(prompt(&h), both);
    assert_eq!(marked(&h), ["a b", "notes.txt"]);
    // Again takes it out, and each is a step for undo.
    ctrl_click(&mut h, "notes.txt");
    assert_eq!(prompt(&h), "Visit file: \"~/zilch/a b\",~/zilch/");
    assert_eq!(marked(&h), ["a b"]);
    h.keys("^Z");
    assert_eq!(prompt(&h), both);
    assert_eq!(marked(&h), ["a b", "notes.txt"]);
    h.keys("^Z^Z");
    assert_eq!(prompt(&h), "Visit file: ~/zilch/");
    // Only the current file, Return staying in it.
    assert_eq!(marked(&h), ["test.txt"]);
    h.keys("^Y^Y<Enter>");
    assert_eq!(names(&h), ["test.txt", "notes.txt", "a b"]);

    // A folder's only listed, and a click opens them all.
    let mut h = with_files();
    h.keys("wc");
    ctrl_click(&mut h, "Makefile");
    ctrl_click(&mut h, "src/");
    assert_eq!(prompt(&h), "Change to file: Makefile,src/");
    ctrl_click(&mut h, "lib.rs");
    assert_eq!(prompt(&h), "Change to file: Makefile,src/lib.rs,src/");
    let row = listed(&h, &["main.rs"])[0].expect("listed") as u16;
    h.click(row, 20);
    h.finish_work();
    assert_eq!(names(&h), ["Makefile", "lib.rs", "main.rs"]);

    // Buffers, and in a macro.
    let mut h = with_files();
    h.keys("wcnotes.txt<Enter>wcMakefile<Enter>x[wb");
    ctrl_click(&mut h, "notes.txt");
    ctrl_click(&mut h, "test.txt");
    assert_eq!(prompt(&h), "Visit buffer: notes.txt,test.txt,");
    assert_eq!(marked(&h), ["notes.txt", "test.txt"]);
    h.keys("<Enter>x]");
    assert_eq!(names(&h), ["Makefile", "notes.txt", "test.txt"]);
    h.keys("wowcMakefile<Enter><F4>");
    assert_eq!(names(&h), ["Makefile", "notes.txt", "test.txt"]);

    // A space typed takes the place of the comma, and a comma of a space.
    h.keys("wowb");
    ctrl_click(&mut h, "notes.txt");
    h.keys(" ");
    assert_eq!(prompt(&h), "Visit buffer: notes.txt");
    ctrl_click(&mut h, "test.txt");
    assert_eq!(prompt(&h), "Visit buffer: notes.txt test.txt,");
    h.keys(" ,");
    assert_eq!(prompt(&h), "Visit buffer: notes.txt test.txt,");
    h.keys("<Esc>wbno<Tab>, ");
    assert_eq!(prompt(&h), "Visit buffer: notes.txt");
    h.keys("^Z");
    assert_eq!(prompt(&h), "Visit buffer: notes.txt,");
    h.keys("<Esc>wc");
    ctrl_click(&mut h, "src/");
    ctrl_click(&mut h, "lib.rs");
    h.keys(" ");
    assert_eq!(prompt(&h), "Change to file: src/lib.rs src/");
    assert_eq!(marked(&h), ["lib.rs"]);
    h.keys(",");
    assert_eq!(prompt(&h), "Change to file: src/lib.rs,src/");
    h.keys("^Z");
    assert_eq!(prompt(&h), "Change to file: src/lib.rs src/");
    h.keys("m<Tab>, ");
    assert_eq!(prompt(&h), "Change to file: src/lib.rs src/main.rs src/");
    h.keys("<Esc>");

    // Where only one will do, it's a click.
    h.keys("bi");
    ctrl_click(&mut h, "notes.txt");
    assert!(h.text().starts_with("notes\n"), "{}", h.text());
}

/// `default`'s keys, with two files.
fn new_set(name: &str) -> Harness {
    let mut h = Harness::empty(100, 40);
    for (f, text) in [("a.md", "# A\n"), ("b.txt", "bee\n"), ("c.txt", "see\n")] {
        h.files.insert(f.into(), text.as_bytes().to_vec());
    }
    h.open(name);
    // It starts in control mode: these tests type.
    h.keys("<Esc>");
    h
}

/// Where a mode line's button is, the last if there are several.
fn button(h: &Harness, bar: usize, c: char) -> (u16, u16) {
    let row = h.mode_line_rows()[bar];
    let cells: Vec<char> = h.rows()[row].chars().collect();
    let col = cells.iter().rposition(|&x| x == c).unwrap();
    (row as u16, col as u16)
}

fn press_button(h: &mut Harness, bar: usize, c: char) {
    let (row, col) = button(h, bar, c);
    h.click(row, col);
    // The ≡ types a key.
    h.finish_work();
}

/// What the menu lists: its title, and the keys.
fn popped_up(h: &Harness) -> Option<(String, String)> {
    // The screen as it is: `rows()` trims a mode line's start, which a menu
    // over it would be read through.
    let rows: Vec<String> = h.screen().lines().map(String::from).collect();
    let top = rows.iter().position(|r| r.contains('┌'))?;
    let title = rows[top].split(['┌', '┐']).nth(1)?;
    let left = rows[top].chars().position(|c| c == '┌')?;
    let below = rows[top + 1..].iter().take_while(|r| !r.contains('└'));
    let keys = below.filter_map(|r| r.chars().nth(left + 2)).collect();
    Some((title.trim_matches(['─', ' ']).to_string(), keys))
}

#[test]
fn the_split_buttons_have_menus() {
    let mut h = new_set("a.md");
    press_button(&mut h, 0, '—');
    assert_eq!(
        popped_up(&h),
        Some(("This window (Alt+Z w)".into(), "hvbcxnpesftq#$%".into()))
    );
    h.keys("vb.txt^M");
    assert_eq!((h.text(), windows(&h)), ("bee\n".into(), 2));
    // Beside, for the window whose button it is.
    press_button(&mut h, 1, '│');
    assert_eq!(
        popped_up(&h),
        Some(("This pane (Alt+Z p)".into(), "hvbcxnpesfq#".into()))
    );
    h.keys("vc.txt^M");
    let second = h.mode_line_rows()[0] + 1;
    assert!(h.rows()[second].contains("bee") && h.rows()[second].contains("see"));
    press_button(&mut h, 0, '│');
    assert_eq!(popped_up(&h).unwrap().1, "hvbcxnpesfq#");
    h.keys("<Esc>");
    // A second click on the button splits, however much later.
    let mut h = new_set("b.txt");
    let at = button(&h, 0, '│');
    h.click(at.0, at.1);
    h.click(at.0, at.1);
    assert_eq!(
        (popped_up(&h), h.rows()[0].matches("bee").count()),
        (None, 2)
    );
    let at = button(&h, 0, '—');
    h.click(at.0, at.1);
    h.click(at.0, at.1);
    assert_eq!((popped_up(&h), windows(&h)), (None, 2));
    // One elsewhere closes the menu.
    press_button(&mut h, 0, '—');
    h.click(2, 2);
    assert_eq!((popped_up(&h), windows(&h)), (None, 2));
}

#[test]
fn a_click_on_the_name_opens_its_menu() {
    let mut h = new_set("a.md");
    let bar = |h: &Harness| h.mode_line_rows()[0] as u16;
    // After the R and the *.
    h.click(bar(&h), 9);
    assert_eq!(
        popped_up(&h),
        Some(("This file (Alt+Z b)".into(), "lsapdmwkoi^rv".into()))
    );
    h.keys("<Esc><A-z>wcb.txt^M");
    // Room for its menu clear of the mode lines.
    h.editor.handle_resize(100, 60);
    assert_eq!((h.text(), windows(&h)), ("bee\n".into(), 1));
    // One click on another window's name goes to it, with its menu.
    h.keys("^Oc.txt^M");
    assert_eq!(h.text(), "see\n");
    let row = bar(&h);
    h.click(row, 9);
    assert_eq!(h.text(), "bee\n");
    assert!(popped_up(&h).is_some());
    // From there, on yet another's.
    let last = *h.mode_line_rows().last().unwrap() as u16;
    h.click(last, 9);
    assert_eq!(h.text(), "see\n");
    assert!(popped_up(&h).is_some());
    h.keys("<Esc>");
    h.click(row, 9);
    assert!(popped_up(&h).is_some());
    // A second click lists the buffers, however soon, and nothing drags.
    h.click(row, 9);
    assert!(h.screen().contains("Buffer list"), "{}", h.screen());
    h.keys("q");
    assert_eq!((popped_up(&h), bar(&h)), (None, row));
    h.mouse(Press, row, 9);
    assert!(popped_up(&h).is_some());
    h.mouse(Drag, row + 3, 60);
    h.mouse(Release, row + 3, 60);
    assert_eq!(bar(&h), row);
    h.keys("<Esc>");
    // From the buffer list, whose own name isn't a button.
    h.keys("^P");
    h.keys("^O^Ub.txt^M<A-z>wn");
    assert!(h.text().starts_with("MR"), "{}", h.screen());
    let named = |&r: &usize| h.rows()[r].contains("b.txt");
    let row = h.mode_line_rows().into_iter().find(named).unwrap() as u16;
    h.click(row, 9);
    assert_eq!(h.text(), "bee\n");
    assert!(popped_up(&h).is_some());
}

/// A menu opens on what a second click on its button does: the name's on
/// the buffer list, the splits' on splitting; the ≡ menu, whose second
/// click does nothing, with nothing selected.
#[test]
fn menus_start_on_what_a_second_click_does() {
    let mut h = new_set("a.md");
    let selected = |h: &Harness| {
        let rows = h.editor.render().rows;
        let mut spans = rows.iter().flat_map(|r| &r.spans);
        let lit = spans.find(|s| s.style == Style::MenuSelected);
        lit.map(|s| s.text.trim().chars().next().unwrap())
    };
    let row = h.mode_line_rows()[0] as u16;
    let cursor = h.cursor();
    for (key, first) in [("<Down>", 'w'), ("<Up>", 'o'), ("<End>", 'o')] {
        press_button(&mut h, 0, '≡');
        assert!(popped_up(&h).is_some());
        assert_eq!(
            (selected(&h), h.cursor(), h.message()),
            (None, cursor, String::new())
        );
        h.keys(key);
        assert_eq!(selected(&h), Some(first), "{key}");
        h.keys("<Esc>");
    }
    // Return with none selected closes it.
    press_button(&mut h, 0, '≡');
    h.keys("^M");
    assert_eq!((popped_up(&h), h.text()), (None, "# A\n".into()));
    // The name's, on the buffer list; the wheel and Down go on from there.
    h.click(row, 9);
    assert_eq!(selected(&h), Some('l'));
    h.mouse(ScrollDown, row - 2, 12);
    assert_eq!(selected(&h), Some('s'));
    h.keys("<Down>");
    assert_eq!(selected(&h), Some('a'));
    h.keys("^M");
    assert!(h.screen().contains("Write to file"), "{}", h.screen());
    h.keys("<Esc>");
    h.click(row, 9);
    h.keys("^M");
    assert!(h.screen().contains("Buffer list"), "{}", h.screen());
    h.keys("q");
    press_button(&mut h, 0, '—');
    assert_eq!(selected(&h), Some('h'));
}

/// The window's buttons are for its current pane, not the one they're over,
/// and a macro can use their menus.
#[test]
fn button_menus_are_for_the_current_pane() {
    let mut h = new_set("a.md");
    press_button(&mut h, 0, '│');
    h.keys("vb.txt^M");
    h.keys("<A-z>pp");
    assert_eq!(h.text(), "# A\n");
    press_button(&mut h, 0, '≡');
    h.keys("<Esc>");
    assert_eq!(h.text(), "# A\n");
    h.keys("<A-z>x[");
    press_button(&mut h, 0, '—');
    h.keys("vc.txt^M<A-z>x]");
    assert_eq!((h.text(), windows(&h)), ("see\n".into(), 2));
    h.keys("<F4>");
    h.finish_work();
    assert_eq!(
        (h.text(), windows(&h)),
        ("see\n".into(), 3),
        "{}",
        h.message()
    );
}

/// Where another file can go: in a preview's place, but not the help's or
/// the buffer list's, whose names have no menu.
#[test]
fn which_names_have_menus() {
    let mut h = new_set("a.md");
    h.keys("<A-z>bp");
    let name = |h: &Harness, name: &str| {
        let row = *h.mode_line_rows().last().unwrap();
        let line = h.rows()[row].clone();
        let col = line[..line.find(name).unwrap()].chars().count();
        (row as u16, col as u16)
    };
    let (row, col) = name(&h, "Preview");
    h.click(row, col);
    assert_eq!(
        popped_up(&h),
        Some(("This buffer (Alt+Z b)".into(), "lspdk".into()))
    );
    h.keys("<Esc><A-z>pcb.txt^M");
    assert!(!h.screen().contains("Preview"), "{}", h.screen());
    assert_eq!((h.text(), windows(&h)), ("bee\n".into(), 1));
    h.keys("^P");
    let (row, col) = name(&h, "Buffer list");
    h.click(row, col);
    assert_eq!(popped_up(&h), None, "{}", h.screen());
    // The next key is the list's: q closes it.
    h.keys("q");
    assert_eq!(h.text(), "bee\n");
}

/// With a menu up, one click on something else with a menu opens that, for
/// its window; on what has none it only closes this one.
#[test]
fn a_click_goes_from_menu_to_menu() {
    let mut h = new_set("a.md");
    // Room for the ≡ menu clear of the mode lines.
    h.editor.handle_resize(100, 70);
    h.keys("^Ob.txt^M");
    let title = |h: &Harness| popped_up(h).map(|m| m.0);
    press_button(&mut h, 1, '—');
    assert_eq!(title(&h).as_deref(), Some("This window (Alt+Z w)"));
    press_button(&mut h, 1, '│');
    assert_eq!(title(&h).as_deref(), Some("This pane (Alt+Z p)"));
    press_button(&mut h, 0, '—');
    assert_eq!(title(&h).as_deref(), Some("This window (Alt+Z w)"));
    assert_eq!(h.text(), "# A\n");
    press_button(&mut h, 0, '≡');
    assert_eq!(
        title(&h).as_deref(),
        Some("Zilch (Alt+Z)"),
        "{}",
        h.screen()
    );
    // The same again closes it: a second click on ≡ does nothing.
    press_button(&mut h, 0, '≡');
    assert_eq!(title(&h), None, "{}", h.screen());
    // One that has no menu closes it, and isn't pressed.
    press_button(&mut h, 0, '—');
    press_button(&mut h, 1, '×');
    assert_eq!((title(&h), windows(&h)), (None, 2));
}

/// A click on the `*` saves its own pane's file; the name's menu has Save
/// and Save as, and the `≡` Save all.
#[test]
fn the_star_saves() {
    let mut h = new_set("a.md");
    h.keys("^Ob.txt^M<Esc>z");
    h.files.insert("a.md".into(), Vec::new());
    let row = h.mode_line_rows()[0] as u16;
    h.click(row, 5);
    assert_eq!(popped_up(&h), None);
    assert_eq!(h.files["a.md"], b"# A\n");
    assert!(!h.files.contains_key("b.txt") || h.files["b.txt"] == b"bee\n");
    h.keys("<A-z>b");
    for entry in ["Save this file", "Save this file as…"] {
        assert!(h.screen().contains(entry), "{}", h.screen());
    }
    h.keys("a");
    assert!(h.screen().contains("Write"), "{}", h.screen());
    h.keys("<Esc><A-z>om");
    assert_eq!(h.files["b.txt"], b"zbee\n");
}

/// For a buffer with no file: Save this buffer, and no Save as.
#[test]
fn the_name_of_a_buffer_with_no_file() {
    let mut h = new_set("a.md");
    h.keys("<A-z>wbnotes^Mz<A-z>b");
    let (title, keys) = popped_up(&h).unwrap();
    assert_eq!(title, "This buffer (Alt+Z b)");
    assert!(keys.starts_with("lsdmw"), "{keys}");
    assert!(h.screen().contains("Save this buffer"), "{}", h.screen());
    assert!(!h.screen().contains("Save this file"));
    // Compare with another file or buffer, but not with its own, nor git's.
    h.keys("d");
    assert_eq!(
        popped_up(&h).unwrap(),
        ("Diff (Alt+Z b d)".into(), "fb".into())
    );
}

/// The name menu's preview entry opens one, from the file or a preview:
/// another each time, as `q` closes one (the user's, 2026-12-30: it said
/// whether it opened one or closed it).
#[test]
fn the_name_menu_says_open_or_close() {
    let mut h = new_set("a.md");
    let says = |h: &Harness| {
        let rows = h.rows();
        let p = rows.iter().find(|r| r.contains("│ p "));
        p.map(|r| {
            r.split("│ p ")
                .nth(1)
                .unwrap()
                .split('│')
                .next()
                .unwrap()
                .trim()
                .to_string()
        })
    };
    let click_name = |h: &mut Harness, name: &str| {
        let row = h.mode_line_rows()[0];
        let line = h.screen().lines().nth(row).unwrap().to_string();
        let col = line[..line.find(name).unwrap()].chars().count();
        h.click(row as u16, col as u16);
    };
    click_name(&mut h, "a.md");
    assert_eq!(says(&h).as_deref(), Some("Open a preview"));
    h.keys("p");
    h.finish_work();
    assert!(h.rows()[h.mode_line_rows()[0]].contains("Preview"));
    // The file's, beside its preview, and the preview's.
    click_name(&mut h, "a.md");
    assert_eq!(says(&h).as_deref(), Some("Open a preview"));
    h.keys("<Esc>");
    click_name(&mut h, "Preview");
    assert_eq!(says(&h).as_deref(), Some("Open a preview"));
    h.keys("p");
    h.finish_work();
    assert_eq!(h.rows()[1].matches('═').count(), 2, "{}", h.screen());
}

/// `%click` keys open the menus of the current pane's buttons, beside them,
/// with the key in the title, after the wait for a menu (at once from
/// another menu); again, they do what a second click does.
#[test]
fn keys_open_the_buttons_menus() {
    let mut h = new_set("a.md");
    let title = |h: &Harness| popped_up(h).map(|(t, _)| t);
    for (key, name) in [
        ("<A-z>", "Zilch (Alt+Z)"),
        ("<A-z>w", "This window (Alt+Z w)"),
        ("<A-z>p", "This pane (Alt+Z p)"),
        ("<A-z>b", "This file (Alt+Z b)"),
    ] {
        h.keys(key);
        assert_eq!(title(&h).as_deref(), Some(name));
        h.keys("<Esc>");
        assert_eq!(title(&h), None);
    }
    // A click's menu has the key in its title too.
    let row = h.mode_line_rows()[0];
    let line = h.screen().lines().nth(row).unwrap().to_string();
    let name = line[..line.find("a.md").unwrap()].chars().count();
    h.click(row as u16, name as u16);
    assert_eq!(title(&h).as_deref(), Some("This file (Alt+Z b)"));
    h.keys("<Esc>");
    // By the cursor, not the button, from its column, below its line (the
    // user's, 2027-01-01: they were by the buttons, the name near the
    // left and the ≡ near the right).
    let corner = |h: &Harness| {
        (h.rows().iter().enumerate())
            .find_map(|(row, r)| r.chars().position(|c| c == '┌').map(|col| (row, col)))
    };
    h.keys("<Down><Right><Right>");
    let (col, row) = h.cursor();
    h.keys("<A-z>b");
    let file = corner(&h);
    assert_eq!(
        file,
        Some((row as usize + 1, col as usize)),
        "{}",
        h.screen()
    );
    h.keys("<Esc><A-z>");
    assert_eq!(corner(&h), file, "{}", h.screen());
    // Another's letter goes to its menu, at once.
    h.keys("w");
    assert_eq!(title(&h).as_deref(), Some("This window (Alt+Z w)"));
    h.keys("<Esc>");
    // Saving from the name's menu; splitting the pane, and the name's
    // first entry lists the buffers.
    h.keys("<C-Home>x<A-z>bs");
    assert_eq!(h.files["a.md"], b"x# A\n");
    h.keys("<A-z>ph");
    assert_eq!(h.rows()[0].matches("x# A").count(), 2);
    h.keys("<A-z>bl");
    assert_eq!(title(&h), None);
    assert!(h.screen().contains("Buffer list"), "{}", h.screen());
    h.keys("q");
    assert_eq!(h.text(), "x# A\n");
    // In a macro, as typed.
    h.keys("<A-z>x[<A-z>wcb.txt^M<A-z>x]");
    assert_eq!(h.text(), "bee\n");
    h.keys("<A-z>wca.md^M");
    assert_eq!(h.text(), "x# A\n");
    h.keys("<F4>");
    h.finish_work();
    assert_eq!((h.text(), title(&h)), ("bee\n".into(), None));
}

/// The `—` and `│` menus close the window or the pane, when they can.
#[test]
fn the_split_menus_close_too() {
    let mut h = new_set("a.md");
    let keys = |h: &Harness| popped_up(h).map(|(_, k)| k);
    // The only window on the only page, with one pane: neither.
    h.keys("<A-z>w");
    assert_eq!(keys(&h).as_deref(), Some("hvbcxnpesftq#$%"));
    h.keys("<Esc><A-z>p");
    assert_eq!(keys(&h).as_deref(), Some("hvbcxnpesfq#"));
    // Two panes: this one closes.
    h.keys("<Esc><A-z>ph");
    assert_eq!(h.rows()[0].matches("# A").count(), 2);
    h.keys("<A-z>p");
    assert_eq!(keys(&h).as_deref(), Some("hvbcxnpesfq#od"));
    h.keys("d");
    assert_eq!(h.rows()[0].matches("# A").count(), 1);
    // Two windows, one with two panes: the window closes, panes and all.
    h.keys("<A-z>ph<A-z>wvb.txt^M<A-z>wp");
    assert_eq!((windows(&h), h.text()), (2, "# A\n".into()));
    h.keys("<A-z>w");
    assert_eq!(keys(&h).as_deref(), Some("hvbcxnpesftq#od$%"));
    h.keys("d");
    assert_eq!((windows(&h), h.text()), (1, "bee\n".into()));
    assert!(!h.screen().contains("# A"), "{}", h.screen());
}

/// Revert reads the file again, as saved, keeping the cursor's line; undo
/// takes it back. In readonly mode too, and not for a buffer with no file.
#[test]
fn revert_reads_the_file_again() {
    use zilch_core::Style;
    let mut h = new_set("b.txt");
    h.files
        .insert("b.txt".into(), b"one\ntwo\nthree\nfour\n".to_vec());
    h.keys("<A-z>bv");
    assert_eq!(h.text(), "one\ntwo\nthree\nfour\n");
    let modified = |h: &Harness| {
        let row = h.mode_line_rows()[0];
        let frame = h.editor.render();
        let star = frame.rows[row]
            .spans
            .iter()
            .find(|s| s.text == " * ")
            .cloned();
        star.unwrap().style == Style::ModeLineButton
    };
    assert!(!modified(&h));
    h.keys("<Down><Down>xy");
    assert!(modified(&h));
    assert_eq!(h.cursor().1, 2);
    // Its menu ends with it; what's about every file is in the Zilch menu.
    h.keys("<A-z>b");
    assert!(popped_up(&h).unwrap().1.ends_with("rv"));
    h.keys("v");
    assert_eq!(h.text(), "one\ntwo\nthree\nfour\n");
    assert_eq!(h.cursor(), (0, 2));
    assert!(!modified(&h));
    assert!(h.message().starts_with("Reverted"), "{}", h.message());
    // Undo has the changes back.
    h.keys("^Z");
    assert_eq!(h.text(), "one\ntwo\nxythree\nfour\n");
    assert!(modified(&h));
    // Redo reverts again, the cursor on the same line.
    h.keys("<Up><Up><C-S-z>");
    assert_eq!(
        (h.text(), h.cursor()),
        ("one\ntwo\nthree\nfour\n".into(), (0, 2))
    );
    assert!(!modified(&h));
    h.keys("^Z");
    // In readonly mode, from a file changed outside Zilch.
    h.keys("<A-z>bv<A-z>br");
    h.files.insert("b.txt".into(), b"new\n".to_vec());
    h.keys("<A-z>bv");
    assert_eq!(h.text(), "new\n");
    assert!(!modified(&h));
    // A buffer with no file has none.
    h.keys("<A-z>br<A-z>wbnotes^M<A-z>b");
    assert!(!popped_up(&h).unwrap().1.contains('v'));
    h.keys("<Esc>");
}

/// The window and pane menus: the window's size kept, and the others
/// closed.
#[test]
fn the_window_and_pane_menus() {
    let mut h = new_set("b.txt");
    h.files
        .insert("b.txt".into(), harness::numbered_lines(40).into_bytes());
    h.keys("<A-z>bv");
    let keys = |h: &Harness| popped_up(h).map(|(_, k)| k);
    h.keys("<A-z>w");
    assert_eq!(keys(&h).as_deref(), Some("hvbcxnpesftq#$%"));
    h.keys("<Esc><A-z>p");
    assert_eq!(keys(&h).as_deref(), Some("hvbcxnpesfq#"));
    // Three panes, the middle one left.
    h.keys("<Esc><A-z>ph<A-z>ph");
    let dividers = |h: &Harness| h.rows()[0].matches('│').count();
    assert_eq!(dividers(&h), 2);
    h.keys("<A-z>wp<A-z>p");
    assert_eq!(keys(&h).as_deref(), Some("hvbcxnpesfq#od"));
    h.keys("o");
    assert_eq!(dividers(&h), 0);
    // Other windows.
    h.keys("<A-z>wh<A-z>w");
    assert!(keys(&h).unwrap().contains('o'));
    h.keys("o");
    assert_eq!(h.mode_line_rows().len(), 1);
}

/// The file menu's `k` is a menu of its own, of the buffer's marks and its
/// remembered place, its title with the keys that open it; the Zilch menu
/// has the calculator on `c`, line numbers on `n`.
#[test]
fn the_marks_menu() {
    let mut h = new_set("b.txt");
    h.files
        .insert("b.txt".into(), b"one\ntwo\nthree\n".to_vec());
    h.keys("<A-z>bv<A-z>");
    // The menus, then the rest; exit on `q`.
    assert_eq!(popped_up(&h).unwrap().1, "wpbexo");
    h.keys("<Esc><A-z>bk");
    assert_eq!(
        popped_up(&h),
        Some(("Marks (Alt+Z b k)".into(), "rbs12mw^".into()))
    );
    h.keys("r<Down><Down><A-z>bkb");
    assert_eq!(h.cursor(), (0, 0));
    h.keys("<Down><A-z>bks");
    assert_eq!(h.cursor(), (0, 0));
    h.keys("<A-z>bkb");
    assert_eq!(h.cursor(), (0, 1));
    // Marks, then the text between them selected, for ^X.
    h.keys("<A-z>bkm");
    assert_eq!(h.message(), "Both marks must be set!");
    h.keys("<Right><A-z>bk1<Down><A-z>bk2<A-z>bkm^X");
    assert_eq!(h.message(), "Cut 4 characters.");
    assert_eq!(h.text(), "one\nthree\n");
}

/// `Alt+Z x` (`x` in control mode) is the macros' menu, with what does
/// the same thing every time, for a macro to use; macros 1 to 9 on one
/// line, run and renamed. The Zilch menu hasn't it.
#[test]
fn the_macros_menu() {
    let mut h = new_set("b.txt");
    h.files
        .insert("b.txt".into(), b"one\ntwo\nthree\n".to_vec());
    h.keys("<A-z>bv<A-z>");
    // In the Zilch menu, on `x` (the user's, 2026-12-29), as from its key.
    let keys = popped_up(&h).unwrap().1;
    assert_eq!(keys, "wpbexo");
    h.keys("x");
    assert_eq!(popped_up(&h).unwrap().0, "Macros (Alt+Z x)");
    h.keys("<Esc><A-z>x");
    assert_eq!(
        popped_up(&h),
        Some(("Macros (Alt+Z x)".into(), "[]01rwghjkesc".into()))
    );
    // Renaming has no menu of its own.
    h.keys("r");
    assert_eq!(popped_up(&h), None);
    // Remember a key, rename it macro 2, and run it from the menu.
    h.keys("<Esc><A-z>x[<A-z>xj<A-z>x]<A-z>xr2");
    h.keys("<A-z>x");
    assert_eq!(popped_up(&h).unwrap().1, "[]01rwghjkesc");
    h.keys("2");
    assert_eq!(h.cursor(), (0, 2));
}

/// The file menu's `r` makes the file readonly, or writable, as `R` does;
/// not where it can't be.
#[test]
fn the_file_menu_switches_readonly() {
    let mut h = new_set("b.txt");
    h.keys("<A-z>b");
    assert!(h.screen().contains("Make this file readonly"));
    h.keys("r<A-z>b");
    assert!(h.screen().contains("Make this file writable"));
    h.keys("r<A-z>b");
    assert!(h.screen().contains("Make this file readonly"));
}

/// A button's menu shows, at the end of an entry, a key that does the same
/// without the menu; not a click, nor a key that opens a menu.
#[test]
fn button_menus_show_keys() {
    let mut h = new_set("b.txt");
    let entry = |h: &Harness, text: &str| {
        let rows: Vec<String> = h.screen().lines().map(String::from).collect();
        let row = rows.iter().find(|r| r.contains(text)).unwrap().clone();
        let inside = row.split('│').nth(1).unwrap().trim().to_string();
        inside.split_whitespace().last().unwrap().to_string()
    };
    h.keys("<A-z>x");
    assert_eq!(entry(&h, "Run the remembered keys"), "F4");
    assert_eq!(entry(&h, "Start remembering keys"), "keys");
    h.keys("<Esc><A-z>b");
    assert_eq!(entry(&h, "Save this file"), "^S");
    h.keys("<Esc><A-z>w");
    assert_eq!(entry(&h, "Visit a file in a new window"), "^O");
    // In the Editing menu, which a key opens: not that key's own.
    h.keys("<Esc><A-z>e");
    assert_eq!(entry(&h, "Undo"), "^Z");
    h.keys("f");
    assert_eq!(entry(&h, "Search again"), "F3");
}

/// Alt+Shift+N and P go to the next and previous window, E and S enlarge
/// and shrink it; plain Alt+N and the others stay free.
#[test]
fn alt_shift_keys_for_windows() {
    let mut h = new_set("b.txt");
    h.keys("<A-z>wh");
    assert_eq!(windows(&h), 2);
    let first = h.mode_line_rows();
    h.keys("<A-z>wn");
    h.keys("<A-z>we");
    assert_ne!(h.mode_line_rows(), first);
    h.keys("<A-z>ws");
    assert_eq!(h.mode_line_rows(), first);
    h.keys("<A-z>wp<A-z>we");
    assert_ne!(h.mode_line_rows(), first);
    h.keys("<A-v>");
    assert_eq!(h.message(), "Alt+V isn't bound to anything.");
}

/// `Alt+Z w` from beside a pane that isn't the one the window's `—` is
/// over: by that pane's own `│`, where `Alt+Z p` opens; from the one it's
/// over, by the `—`.
#[test]
fn the_window_menu_opens_under_the_current_pane() {
    let mut h = Harness::new(140, 30, &"text line\n".repeat(30));
    h.keys("<A-z>ph");
    let left_of = |h: &Harness, title: &str| {
        let row = row_of(h, title) as usize;
        let at = h.rows()[row].find('┌').unwrap();
        h.rows()[row][..at].chars().count()
    };
    // In the right pane.
    h.keys("<A-z>w");
    let right = left_of(&h, "─ This window (Alt+Z w) ─");
    assert!(right > 70, "{}", h.screen());
    // In the left one.
    h.keys("<Esc><A-z>pn");
    assert_eq!(h.cursor(), (0, 0));
    h.keys("<A-z>p");
    let pane = left_of(&h, "─ This pane (Alt+Z p) ─");
    h.keys("<Esc><A-z>w");
    assert_eq!(left_of(&h, "─ This window (Alt+Z w) ─"), pane);
    assert!(pane < 70, "{}", h.screen());
}

/// `Alt+Z e`: the Editing menu, of what's done to the text and in it,
/// each entry with its own key; in readonly mode, only what works there.
#[test]
fn the_editing_menu() {
    let mut h = typing();
    h.keys("<A-z>e");
    assert_eq!(
        popped_up(&h),
        Some(("Editing (Alt+Z e)".into(), "urcaxvdlmf".into()))
    );
    row_of(&h, "Undo                            ^Z");
    // Nothing's selected, so Return does nothing; Right goes into a menu
    // the entry leads to, and otherwise to the next column, if there is one.
    h.keys("^M");
    assert_eq!(h.text(), "one\ntwo\nthree\n");
    assert_eq!(popped_up(&h), None);
    h.keys("<A-z>e<Down><Right>");
    assert!(h.rows()[23].starts_with("Undo"), "{}", h.screen());
    // The page keys go to its end and its top, as it all shows.
    h.keys("<PageDown>");
    assert!(h.rows()[23].starts_with("Find"), "{}", h.screen());
    h.keys("<PageUp>");
    assert!(h.rows()[23].starts_with("Undo"), "{}", h.screen());
    h.keys("<Up><Right>");
    assert_eq!(popped_up(&h).unwrap().0, "Find (Alt+Z e f)");
    h.keys("<Esc>");
    // Alt+Z goes to the Zilch menu, and pressed again, closes it.
    h.keys("<A-z>e<A-z>");
    assert_eq!(popped_up(&h).unwrap().0, "Zilch (Alt+Z)");
    h.keys("<A-z>");
    assert_eq!(popped_up(&h), None);
    h.keys("<A-z>em");
    assert_eq!(popped_up(&h).unwrap().0, "Move (Alt+Z e m)");
    row_of(&h, "Back a word (shift selects) Ctrl+Left");
    h.keys("<Left>");
    assert_eq!(popped_up(&h).unwrap().0, "Editing (Alt+Z e)");
    h.keys("dl");
    assert_eq!(h.text(), "two\nthree\n");
    h.keys("<A-z>eu");
    assert_eq!(h.text(), "one\ntwo\nthree\n");
    h.keys("<A-z>br<A-z>e");
    assert_eq!(popped_up(&h).unwrap().1, "camf");
}

/// The file's menu opens with the buffer list selected, as a second click
/// on the name lists them.
#[test]
fn the_file_s_menu_starts_on_the_buffer_list() {
    let mut h = typing();
    h.keys("<A-z>b");
    assert!(
        h.rows()[23].starts_with("List the buffers"),
        "{}",
        h.screen()
    );
    h.keys("^M");
    assert!(h.screen().contains("Buffer list"), "{}", h.screen());
}

/// In a menu of two columns, Right goes across to the next, and stays in
/// the last; Left comes back.
#[test]
fn right_goes_across_the_columns() {
    let mut h = Harness::new(80, 24, &"x\n".repeat(99));
    let new = md_bindings::built_in("default").unwrap();
    h.editor
        .load_markdown_bindings("default", &format!("{new}{}", many()));
    h.keys("<F12><Down>");
    assert!(
        h.rows()[23].starts_with("Top of the window"),
        "{}",
        h.screen()
    );
    h.keys("<Right>");
    assert!(
        h.rows()[23].starts_with("Go to the window below"),
        "{}",
        h.screen()
    );
    h.keys("<Right>");
    assert!(
        h.rows()[23].starts_with("Go to the window below"),
        "{}",
        h.screen()
    );
    h.keys("<Left>");
    assert!(
        h.rows()[23].starts_with("Top of the window"),
        "{}",
        h.screen()
    );
}

/// Where several can be named, Tab selects the file the `>` is on, or
/// unselects it, as Ctrl+click does, the `>` staying there for Up and Down
/// to go on from.
#[test]
fn tab_selects_a_file() {
    let mut h = with_files();
    h.editor.set_current_folder("/h/zilch");
    h.editor.set_home_folder("/h");
    h.keys("wv");
    assert!(h.screen().contains(" Tab selects "));
    assert_eq!(at(&h), "test.txt");
    h.keys("<Up>");
    h.keys("<Tab>");
    assert_eq!(at(&h), "notes.txt");
    assert_eq!(marked(&h), ["notes.txt"]);
    // Undoing takes the move back with it, in one step.
    h.keys("^Z");
    assert_eq!(prompt(&h), "Visit file: ~/zilch/");
    h.keys("^Y");
    assert_eq!(prompt(&h), "Visit file: ~/zilch/notes.txt,~/zilch/");
    h.keys("<Up>");
    h.keys("<Tab>");
    assert_eq!(at(&h), "Makefile");
    assert_eq!(marked(&h), ["Makefile", "notes.txt"]);
    assert_eq!(
        prompt(&h),
        "Visit file: ~/zilch/notes.txt,~/zilch/Makefile,~/zilch/"
    );
    // Again takes it out.
    h.keys("<Tab>");
    assert_eq!(at(&h), "Makefile");
    assert_eq!(marked(&h), ["notes.txt"]);
    assert_eq!(prompt(&h), "Visit file: ~/zilch/notes.txt,~/zilch/");
    // A folder it goes into, as ever.
    h.keys("<Up>");
    h.keys("<Tab>");
    assert_eq!(prompt(&h), "Visit file: ~/zilch/notes.txt,~/zilch/src/");
    assert!(listed(&h, &["lib.rs"])[0].is_some(), "{}", h.screen());
    // Typed ahead of the list, a file's selected all the same.
    h.keys("ma<Tab>li<Tab><Enter>");
    assert_eq!(names(&h), ["test.txt", "notes.txt", "main.rs", "lib.rs"]);

    // Out of what wildcards match.
    let mut h = with_files();
    h.keys("wvsrc/*.rs");
    h.keys("<Tab>");
    assert_eq!(prompt(&h), "Visit file: src/main.rs,src/");
    assert_eq!(at(&h), "lib.rs");

    // Where only one can be named, it completes.
    let mut h = with_files();
    h.keys("bo");
    assert!(h.screen().contains(" Tab completes "), "{}", h.screen());
    h.keys("no<Tab>");
    assert!(prompt(&h).ends_with(" notes.txt"), "{}", prompt(&h));
}

/// `wc` and `wx` are on the window and pane menus, but not in the buffer
/// list or help, whose windows are only theirs.
#[test]
fn the_list_and_help_show_nothing_else_here() {
    let mut h = new_set("a.md");
    let keys = |h: &Harness| popped_up(h).map(|(_, k)| k);
    for show in ["^P", "<F1>"] {
        h.keys(show);
        for menu in ["<A-z>w", "<A-z>p"] {
            h.keys(menu);
            let keys = keys(&h).unwrap();
            assert!(
                keys.starts_with("hvbnp") && !keys.contains(['c', 'x']),
                "{show}: {keys}"
            );
            h.keys("<Esc>");
        }
        h.keys("q");
        assert_eq!(h.text(), "# A\n", "{show}");
    }
}

/// New: the Zilch menu leads to the Editing menu; and the message line has
/// every key for the entry picked, where there's more than one.
#[test]
fn the_zilch_menu_leads_to_editing_and_names_every_key() {
    let mut h = Harness::empty(80, 30);
    let source = zilch_core::md_bindings::built_in("default").unwrap();
    h.editor.load_markdown_bindings("default", source);
    h.files.insert("a.txt".into(), b"one\ntwo\n".to_vec());
    h.open("a.txt");
    h.keys("<A-z>");
    let entry = h
        .rows()
        .into_iter()
        .find(|r| r.contains("Editing"))
        .unwrap();
    assert!(entry.contains("e…  Editing"), "{entry}");
    // Nothing selected, as a second click on ≡ does nothing.
    assert_eq!(h.rows().last().unwrap(), "");
    // The other menus first (the user's, 2026-12-29).
    h.keys("<Down><Down><Down><Down>");
    assert_eq!(h.rows().last().unwrap(), "Editing");
    // Right goes into it, as into a menu of its own.
    h.keys("<Right>");
    assert!(h.screen().contains("Editing (Alt+Z e)"), "{}", h.screen());
    h.keys("<Esc>");
    h.keys("<A-z>e");
    assert!(h.screen().contains("Editing (Alt+Z e)"), "{}", h.screen());
    // As many keys as fit at the right; all of them on the message line.
    // The pages are in the Move menu (the user's, 2026-12-29).
    h.keys("<Esc><A-z>em");
    let next = h
        .rows()
        .into_iter()
        .find(|r| r.contains("To the next page"))
        .unwrap();
    assert!(next.ends_with("Alt++, Alt+Page Up │"), "{next}");
    while !h.rows().last().unwrap().starts_with("To the next page") {
        h.keys("<Down>");
    }
    assert_eq!(
        h.rows().last().unwrap(),
        "To the next page (+, Alt++ or Alt+Page Up)."
    );
    h.keys("<Down>");
    assert_eq!(
        h.rows().last().unwrap(),
        "To the previous page (-, Alt+- or Alt+Page Down)."
    );
    // The Alt keys first, as they arrive everywhere tried (the user's,
    // 2026-12-29).
    let top = h
        .rows()
        .into_iter()
        .find(|r| r.contains("To the top of the file"))
        .unwrap();
    assert!(
        top.ends_with("Alt+H │") || top.ends_with("Alt+H, Ctrl+Home │"),
        "{top}"
    );
    // Its moves select with Shift, which the line says, the capital not
    // a line of its own (the user's, 2026-12-30: a Select menu's).
    let ends = h
        .rows()
        .into_iter()
        .find(|r| r.contains("Begin/End of line (shift selects)"))
        .unwrap();
    assert!(ends.contains("m  Begin/End"), "{ends}");
    assert!(!h.screen().contains("│ M "), "{}", h.screen());
}

/// A Shift+click on a move in a menu selects, as Shift with its key does;
/// on another entry, it's a click.
#[test]
fn a_shift_click_on_a_move_selects() {
    let mut h = typing();
    h.keys("<A-z>em");
    // On the entry, past the menu's edge.
    let at = |h: &Harness| {
        let row = row_of(h, "To the end of the file (shift selects)");
        let col = h.rows()[row as usize].chars().position(|c| c == '│');
        (row, col.expect("a menu") as u16 + 3)
    };
    let (row, col) = at(&h);
    h.mouse_event(Mouse {
        mods: Mods(Mods::SHIFT),
        ..Mouse::left(Press, row, col)
    });
    h.finish_work();
    h.keys("^C");
    assert_eq!(h.clipboard.as_deref(), Some("one\ntwo\nthree\n"));
    h.keys("<C-Home><A-z>em");
    let (row, col) = at(&h);
    h.mouse(Press, row, col);
    assert_eq!(h.editor.cursor_position(), 14);
    // Nothing selected: ^C copies the line.
    h.keys("<Up>^C");
    assert_eq!(h.clipboard.as_deref(), Some("three\n"));
    // Select all is the Editing menu's a.
    h.keys("<A-z>ea^C");
    assert_eq!(h.clipboard.as_deref(), Some("one\ntwo\nthree\n"));
}

/// New: a key that opens a menu in the text cancels a question, as Esc
/// does, closing the find box, and opens its menu; other keys the text
/// has, but the question hasn't, still ring the bell.
#[test]
fn a_menu_key_cancels_a_question() {
    for (ask, key, title) in [
        ("^Ffoo", "<A-z>", "┌─ Zilch (Alt+Z)"),
        ("^G", "<A-z>w", "┌─ This window (Alt+Z w)"),
        // The list of files goes, for the menu.
        ("^O", "<A-z>w", "┌─ This window (Alt+Z w)"),
        ("^O", "<A-z>b", "┌─ This file (Alt+Z b)"),
    ] {
        let mut h = Harness::empty(80, 12);
        let source = zilch_core::md_bindings::built_in("default").expect("default");
        h.editor.load_markdown_bindings("default", source);
        h.files.insert("a.txt".into(), b"foo one\n".to_vec());
        h.open("a.txt");
        h.keys(ask);
        if ask != "^O" {
            h.keys("<F4>");
            assert_eq!(h.bells, 1, "{ask}");
        }
        let bells = h.bells;
        h.keys(key);
        assert_eq!(h.bells, bells, "{ask} {key}");
        assert!(h.screen().contains(title), "{ask} {key}\n{}", h.screen());
        assert!(!h.screen().contains("Tab selects"), "{ask} {key}");
        assert!(!h.rows()[0].contains("Aa |ab|"), "{ask} {key}");
        h.keys("<Esc>");
        assert!(!h.screen().contains("┌─"), "{ask} {key}");
        assert!(!h.rows().last().unwrap().contains('?'), "{ask} {key}");
    }
}

/// `Alt+Z` is the Zilch menu, the `≡`'s, with the other menus first, by
/// control mode's letters for them; `Alt+Shift+Z` and `Alt+X` open it too,
/// to try (the user's, 2026-12-29). `Ctrl+Alt+Z` doesn't.
#[test]
fn the_zilch_menu_has_the_menus_first() {
    let mut h = new_set("b.txt");
    for key in ["<A-z>", "<A-Z>", "<A-x>"] {
        h.keys(key);
        let zilch = Some(("Zilch (Alt+Z)".into(), "wpbexo".into()));
        assert_eq!(popped_up(&h), zilch, "{key}: {}", h.screen());
        // The six lead to menus (o, Other, with the rest).
        assert_eq!(h.screen().matches('…').count(), 6, "{}", h.screen());
        h.keys("<Esc>");
    }
    h.keys("<C-A-z>");
    assert_eq!(popped_up(&h), None, "{}", h.screen());
    // `Alt+Z w n` goes to the next window, in insert mode and in control.
    h.keys("<A-z>wh");
    assert_eq!(windows(&h), 2);
    let here = h.cursor();
    h.keys("<A-z>wn");
    assert_ne!(h.cursor(), here, "{}", h.screen());
    h.keys("<Esc><A-z>wn");
    assert_eq!(h.cursor(), here, "{}", h.screen());
    // The others: the file's, Zilch's, and Editing's own of them.
    h.keys("<A-z>b");
    assert_eq!(popped_up(&h).unwrap().0, "This file (Alt+Z b)");
    h.keys("<Esc><A-z>ed");
    assert_eq!(popped_up(&h).unwrap().0, "Delete (Alt+Z e d)");
    h.keys("<Esc>");
    // In the find box, Alt+X switches regular expressions; Alt+Z closes it
    // for the menu, as the other menus' keys do.
    h.keys("^Ffoo<A-x>");
    assert_eq!(popped_up(&h), None, "{}", h.screen());
    assert!(h.screen().contains("foo"), "{}", h.screen());
    h.keys("<A-z>");
    assert_eq!(popped_up(&h).unwrap().0, "Zilch (Alt+Z)");
}

/// New: a toggle's entry says which way it goes, "Turn ... on" or "off";
/// `Alt+Z o h` turns the insert line's highlight off and on (the user's,
/// 2026-12-31).
#[test]
fn a_toggle_says_which_way_it_goes() {
    let mut h = Harness::new(100, 30, "one\ntwo\n");
    h.keys("<A-z>o");
    let on = "Turn line numbers on, in every window";
    assert!(h.screen().contains(on), "{}", h.screen());
    assert!(h.screen().contains("Turn the insert line's highlight off"));
    h.keys("n<A-z>o");
    assert!(
        h.screen()
            .contains("Turn line numbers off, in every window")
    );
    h.keys("<Esc>");
    // In insert mode, the cursor's line is shaded, until turned off.
    let banded = |h: &Harness| {
        h.editor
            .render()
            .rows
            .iter()
            .filter(|r| r.band.is_some())
            .count()
    };
    h.keys("`");
    assert_eq!(banded(&h), 1);
    h.keys("<A-z>oh");
    assert_eq!(banded(&h), 0);
    assert_eq!(h.message(), "The insert line isn't highlighted.");
    h.keys("<A-z>o");
    assert!(h.screen().contains("Turn the insert line's highlight on"));
    // Not in control mode.
    h.keys("h<Esc>");
    assert_eq!(banded(&h), 0);
}
