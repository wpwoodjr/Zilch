//! The menu of keys (new): what can follow a key that begins longer
//! sequences. Plan section 3.8.

mod harness;

use harness::Harness;
use zilch_core::MouseKind::{Move, Press, Release, ScrollDown, ScrollUp};
use zilch_core::menu::MenuPopUp;
use zilch_core::{Button, Mouse, Style, md_bindings};

const HINT: &str = " closes ─";

fn with(set: &str) -> Harness {
    let mut h = Harness::new(80, 24, "one\ntwo\nthree\n");
    h.editor
        .load_markdown_bindings(set, md_bindings::built_in(set).expect(set));
    assert!(h.editor.binding_warnings().is_empty());
    h.tick(1000);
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
fn it_pops_up_after_three_quarters_of_a_second() {
    // Alt+Z, or after the menu Alt+C opens, z, at once.
    for keys in ["<A-z>", "<A-c>z"] {
        let mut h = with("new");
        h.keys(keys);
        if keys == "<A-z>" {
            assert!(!is_up(&h));
            assert_eq!(h.editor.next_wakeup(), Some(1750));
            h.tick(1749);
            assert!(!is_up(&h));
            h.tick(1750);
        }
        assert!(is_up(&h), "{}", h.screen());
        assert_eq!(h.editor.next_wakeup(), None);
        assert!(h.screen().contains("─ Alt+Z:"));
        row_of(&h, "h  Split the window in two");
        // In full on the message line.
        assert_eq!(h.rows()[23], "Top of the window.");
        // The next key does what it does without the menu.
        h.keys("h");
        assert!(!is_up(&h));
        assert_eq!(windows(&h), 2);
    }
    // Typed in time, there's no menu, then or later.
    let mut h = with("new");
    h.keys("<A-z>");
    h.tick(1700);
    h.keys("h");
    h.tick(3000);
    assert!(!is_up(&h));
    assert_eq!(windows(&h), 2);
}

#[test]
fn an_entry_is_picked_with_the_arrows() {
    let mut h = with("new");
    h.keys("<A-z>");
    h.tick(2000);
    while !h.rows()[23].starts_with("Split the window") {
        h.keys("<Down>");
    }
    h.keys("<Right><Left>^M");
    assert_eq!(windows(&h), 2);
    assert!(!is_up(&h));
    assert_eq!(h.text(), "one\ntwo\nthree\n");
    // Round from the first to the last.
    h.keys("<A-z>");
    h.tick(3000);
    h.keys("<Up>");
    assert!(h.rows()[23].starts_with("Toggle the buffer between"));
    h.keys("<Home>");
    assert_eq!(h.rows()[23], "Top of the window.");
    // Esc closes it, quietly, and the keys typed are forgotten.
    let bells = h.bells;
    h.keys("^[h");
    assert!(!is_up(&h));
    assert_eq!((h.bells, h.text().as_str()), (bells, "hone\ntwo\nthree\n"));
    // A key that isn't in it is as it was.
    h.keys("<A-z>");
    h.tick(4000);
    h.keys("y");
    assert!(!is_up(&h));
    assert_eq!(h.message(), "Alt+Z y isn't bound to anything.");
}

/// A key that itself begins longer sequences opens their menu at once.
#[test]
fn menus_lead_to_menus() {
    let mut h = with("new");
    h.keys("<A-x>");
    h.tick(2000);
    // Macros that aren't there aren't listed.
    assert!(!h.screen().contains("Run macro"));
    row_of(&h, "r…");
    h.keys("[");
    assert!(!is_up(&h));
    h.keys("x<A-x>]<A-x>");
    h.tick(3000);
    h.keys("r");
    assert!(h.screen().contains("─ Alt+X r ─"), "{}", h.screen());
    h.keys("<Down>^M");
    h.keys("<A-x>");
    h.tick(4000);
    row_of(&h, "2    Run macro 2");
}

#[test]
fn the_mouse_picks_an_entry() {
    let mut h = with("new");
    h.keys("<A-z>");
    h.tick(2000);
    let row = row_of(&h, "Split the window in two");
    h.mouse(Move, row, 10);
    assert_eq!(h.rows()[23], "Split the window in two.");
    let selected = &h.editor.render().rows[row as usize].spans;
    assert!(selected.iter().any(|s| s.style == Style::MenuSelected));
    h.click(row, 10);
    assert!(!is_up(&h));
    assert_eq!(windows(&h), 2);
    // In the second column.
    h.keys("<A-z>");
    h.tick(3000);
    let row = row_of(&h, "Line numbers on or off");
    h.click(row, 60);
    assert!(h.rows()[0].starts_with("  1 one"), "{}", h.screen());
    // Elsewhere, it closes, and the cursor stays.
    h.keys("<A-z>");
    h.tick(4000);
    let cursor = h.editor.cursor_position();
    h.click(1, 2);
    assert!(!is_up(&h));
    assert_eq!(h.editor.cursor_position(), cursor);
}

/// A click on the `≡` near the end of a mode line opens the menu of everything
/// on Alt for that window, without a wait. The message line has none.
#[test]
fn a_click_opens_it() {
    let mut h = with("new");
    h.keys("<A-z>h<A-z>h");
    assert_eq!(windows(&h), 3);
    h.keys("x");
    let bar = bars(&h)[0];
    assert!(h.rows()[bar as usize].starts_with("test.txt"));
    let mark = menu_mark(&h, bar);
    // Beside it, a click is as it was.
    press(&mut h, Button::Left, bar, 3);
    h.mouse(Release, bar, 3);
    assert!(!is_up(&h));
    press(&mut h, Button::Left, bar, mark);
    h.mouse(Release, bar, mark);
    assert!(
        h.screen().contains("─ Alt+C: Alt with any of these keys ─"),
        "{}",
        h.screen()
    );
    // The groups first, by name.
    let first = row_of(&h, "│ z…          Windows, buffers, files");
    assert_eq!(row_of(&h, "│ x… Macros, shell"), first + 1);
    h.click(first, 5);
    assert!(h.screen().contains("─ Alt+Z: Windows, buffers, files ─"));
    let row = row_of(&h, "Delete all the other windows");
    h.click(row, 5);
    assert_eq!(windows(&h), 1);
    // The top window is the one left: its cursor was at the start.
    assert_eq!(h.editor.cursor_position(), 0);

    press(&mut h, Button::Left, 23, 5);
    h.mouse(Release, 23, 5);
    assert!(!is_up(&h));
}

/// A macro remembers the keys, however they were picked, and runs without
/// menus; keys given up with Esc aren't in it.
#[test]
fn macros_remember_what_was_picked() {
    let mut h = with("new");
    h.keys("<A-x>[<A-z>");
    h.tick(2000);
    h.keys("^[");
    h.keys("<A-z>");
    h.tick(3000);
    let row = row_of(&h, "Split the window in two");
    h.click(row, 5);
    h.keys("<A-x>]");
    assert_eq!(windows(&h), 2);
    h.keys("<A-x>m");
    assert_eq!(windows(&h), 3, "{}", h.message());
    assert!(!is_up(&h));
    h.tick(9000);
    assert!(!is_up(&h));
}

/// Only where the map says `menu=`: not in the original's keys, nor (yet)
/// in `default`, whose mode lines have no `≡`.
#[test]
fn only_maps_that_ask_for_it_have_it() {
    for set in ["og-zilch", "default"] {
        let mut h = with(set);
        assert!(h.rows()[22].starts_with("test.txt"), "{set}");
        h.keys("w");
        assert_eq!(h.editor.next_wakeup(), None);
        h.tick(9000);
        assert!(!is_up(&h), "{set}");
        h.keys("h");
        assert_eq!(windows(&h), 2, "{set}");
    }
}

/// In readonly mode, the keys bound only to say so aren't offered.
#[test]
fn readonly_mode_lists_what_works() {
    let mut h = with("new");
    h.keys("<A-x>v<A-c>");
    let screen = h.screen();
    assert!(
        screen.contains("─ Alt+C: Alt with any of these keys ─"),
        "{screen}"
    );
    row_of(&h, "z…   Windows, buffers, files");
    row_of(&h, "+    Next page");
    for gone in ["Backspace", "Delete", "Up", "leave readonly"] {
        assert!(!screen.contains(gone), "{gone}: {screen}");
    }
    // Typed, they still say it.
    h.keys("/");
    assert_eq!(
        h.message(),
        "test.txt is in readonly mode; Alt+X v leaves it."
    );
}

/// Its title says the keys are Alt's, so holding Alt with them works too.
#[test]
fn the_alt_key_s_menu_takes_keys_with_alt() {
    for keys in ["<A-c><Delete>", "<A-c><A-Delete>"] {
        let mut h = with("new");
        h.keys(keys);
        assert!(!is_up(&h), "{keys}");
        assert_eq!(h.text(), "\ntwo\nthree\n", "{keys}");
    }
    let mut h = with("new");
    h.keys("<A-c><A-Down>");
    assert_eq!(h.text(), "two\none\nthree\n");
    // A count goes on to the next command, and a macro has what was done.
    h.keys("<A-x>[<A-c><A-2>x<A-x>]");
    assert_eq!(h.text(), "two\nxxone\nthree\n");
    h.keys("<A-x>m");
    assert_eq!(h.text(), "two\nxxxxone\nthree\n");
    // Not in the other menus, nor for keys Alt does nothing with.
    h.keys("<A-c><A-y>");
    assert_eq!(h.message(), "Alt+C Alt+Y isn't bound to anything.");
}

/// `Ctrl+Alt+C` is to Ctrl what `Alt+C` is to Alt, and is in its menu.
#[test]
fn the_ctrl_key_has_a_menu_of_everything_on_ctrl() {
    const TITLE: &str = "─ Ctrl+Alt+C: Ctrl with any of these keys ─";
    let mut h = with("new");
    h.keys("<C-A-c>");
    assert!(h.screen().contains(TITLE), "{}", h.screen());
    let save = row_of(&h, "s            Write the current file");
    let left = row_of(&h, "Shift+Left   Select: back a word");
    assert!(save > 0 && left > 0);
    row_of(&h, "x            Cut the selection");
    // Plain or with Ctrl, typed or picked.
    h.keys("^[");
    for keys in [
        "<C-A-c>d",
        "<C-A-c>D",
        "<C-A-c>^D",
        "<A-c>^Cd",
        "<A-c><C-A-c>d",
    ] {
        h.keys(keys);
        assert!(!is_up(&h), "{keys}");
        assert_eq!(h.text(), "two\nthree\n", "{keys}");
        h.keys("<C-A-c>z");
        assert_eq!(h.text(), "one\ntwo\nthree\n", "{keys}");
    }
    h.keys("<C-A-c>");
    h.click(row_of(&h, "a            Select the whole"), 5);
    h.keys("<Delete>");
    assert_eq!(h.text(), "");
    h.keys("^Z<C-Home><C-A-c><S-Right><Delete>");
    assert!(!h.text().contains("one") && h.text().ends_with("two\nthree\n"));

    // From the menu of everything on Alt, and back.
    let mut h = with("new");
    h.keys("<A-c>");
    row_of(&h, "^C…         Ctrl keys: save, undo,");
    h.keys("^C");
    assert!(h.screen().contains(TITLE), "{}", h.screen());
    h.keys("<Left>");
    assert!(h.rows()[23].starts_with("Ctrl keys: save, undo, copy, find, exit"));
    h.keys("^M");
    assert!(h.screen().contains(TITLE), "{}", h.screen());
    h.keys("y^Z");
    assert!(!is_up(&h));
    h.keys("<C-A-c>e");
    assert_eq!(h.message(), "Ctrl+Alt+C e isn't bound to anything.");

    // A macro has it as typed.
    let mut h = with("new");
    h.keys("<A-x>[<C-A-c>d<A-x>]<A-x>m");
    assert_eq!(h.text(), "three\n");

    // In readonly mode, only what works there.
    let mut h = with("new");
    h.keys("<A-x>v<C-A-c>");
    let screen = h.screen();
    assert!(screen.contains("Write the current file"), "{screen}");
    for gone in ["Undo", "Cut the", "Delete the"] {
        assert!(!screen.contains(gone), "{gone}: {screen}");
    }

    // The other sets have none.
    let mut h = with("default");
    h.keys("<C-A-c>");
    assert!(!is_up(&h));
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
    let mut h = with("new");
    h.keys("<A-z>m");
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
        h.keys(&format!("<A-z>m{close}"));
        assert!(!up(&h), "{close}");
        assert_eq!(h.message(), "", "{close}");
        h.keys("z<Backspace>");
        assert_eq!(h.text(), "one\ntwo\nthree\n");
    }
    // With the arrows, round from the last to the first.
    h.keys("<A-z>m<Down>");
    assert_eq!(chosen(&h), "Rust");
    h.keys("<Down>^M");
    assert_eq!(h.message(), "Language is now Go.");

    // What's typed selects the first it begins, in either case.
    h.keys("<A-z>m");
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
    h.keys("<A-z>mcobol");
    assert_eq!(chosen(&h), "");
    h.keys("^M");
    assert!(!up(&h));
    assert_eq!(h.message(), "Unknown language: cobol");
    // Moving in the menu forgets what was typed.
    h.keys("<A-z>mcob<Home>");
    assert_eq!(chosen(&h), "Rust");
    assert_eq!(h.rows()[23], "Language [Python]?");
    h.keys("^G");
    assert!(!up(&h));
    assert_eq!(h.message(), "Aborted.");

    // The mouse: a click picks, and one elsewhere closes it.
    h.keys("<A-z>m");
    let row = row_of(&h, "│ Swift ");
    let col = h.rows()[row as usize]
        .chars()
        .position(|c| c == '│')
        .unwrap();
    h.click(row, col as u16 + 3);
    assert_eq!(h.message(), "Language is now Swift.");
    h.keys("<A-z>m");
    h.mouse(ScrollUp, 0, 60);
    assert_eq!(chosen(&h), "Python");
    h.click(20, 70);
    assert!(!up(&h));
    h.keys("x<Backspace>");
    assert_eq!(h.text(), "one\ntwo\nthree\n");

    // The others have the question, with no menu.
    for set in ["default", "og-zilch"] {
        let mut h = with(set);
        h.keys("wm");
        assert!(!up(&h) && !is_up(&h), "{set}");
        h.keys("go^M");
        assert_eq!(h.message(), "Language is now Go.", "{set}");
    }
}

/// A macro has the answer picked, in full, and playing it shows no menu; one
/// that stops at the question leaves the menu up.
#[test]
fn macros_answer_with_what_was_picked() {
    for pick in ["<Home>^M", "ru^M", "go<Home>^M", "rust^M"] {
        let mut h = with("new");
        h.keys(&format!("<A-x>[<A-z>m{pick}a<A-x>]"));
        assert_eq!(h.message(), "Keyboard macro defined.", "{pick}");
        h.keys("<A-z>mgo^M");
        assert_eq!(h.message(), "Language is now Go.");
        h.keys("<A-x>m");
        assert_eq!(h.text(), "aaone\ntwo\nthree\n", "{pick}");
        h.keys("<A-z>m");
        assert_eq!(h.rows()[23], "Language [Rust]?", "{pick}");
    }
    // Closed, it was never asked.
    let mut h = with("new");
    h.keys("<A-x>[a<A-z>mru^[b<A-x>]<A-x>m");
    assert_eq!(h.text(), "ababone\ntwo\nthree\n");

    let new = md_bindings::built_in("new").unwrap();
    let mine = "\n%mode edit\n| {{macro <F9> = <A-z>mgo<Return>}} | Go. |\n\
                | {{macro <F10> = <A-z>m}} | Ask. |\n";
    let mut h = with("new");
    h.editor
        .load_markdown_bindings("mine.md", &format!("{new}{mine}"));
    h.keys("<F9>");
    assert_eq!(h.message(), "Language is now Go.");
    h.keys("<F10>");
    assert!(h.screen().contains("┌─ Language "), "{}", h.screen());
    h.keys("^M");
    assert_eq!(h.message(), "Language is still Go.");
}

/// `--popup-menu-delay` and `--no-popup-menu`.
#[test]
fn the_command_line_says_when() {
    let mut h = with("new");
    h.editor.set_menu_pop_up(MenuPopUp::After(2000));
    h.keys("<A-z>");
    assert_eq!(h.editor.next_wakeup(), Some(3000));
    h.tick(2999);
    assert!(!is_up(&h));
    h.tick(3000);
    assert!(is_up(&h), "{}", h.screen());

    let mut h = with("new");
    h.editor.set_menu_pop_up(MenuPopUp::Never);
    h.keys("<A-z>");
    assert_eq!(h.editor.next_wakeup(), None);
    h.tick(60_000);
    assert!(!is_up(&h));
    h.keys("h");
    assert_eq!(windows(&h), 2);
    // Asked for, it opens, and leads to the others.
    h.keys("<A-c>");
    assert!(is_up(&h));
    h.keys("z");
    assert!(h.screen().contains("─ Alt+Z:"), "{}", h.screen());
    h.keys("<Esc>");
    let bar = bars(&h)[0];
    let mark = menu_mark(&h, bar);
    press(&mut h, Button::Left, bar, mark);
    assert!(is_up(&h), "{}", h.screen());

    // Neither gives menus to keys that have none.
    let mut h = with("og-zilch");
    h.editor.set_menu_pop_up(MenuPopUp::After(10));
    h.keys("w");
    assert_eq!(h.editor.next_wakeup(), None);
}

/// A screen too small for them all shows a part at a time.
#[test]
fn a_small_screen_scrolls_it() {
    let mut h = Harness::new(44, 10, "one\n");
    h.editor
        .load_markdown_bindings("new", md_bindings::built_in("new").unwrap());
    h.keys("<A-z>");
    h.tick(1000);
    assert!(h.rows()[0].contains("Alt+Z (1–7 of 24)"), "{}", h.screen());
    h.keys("<Right>");
    assert!(h.rows()[0].contains("(8–14 of 24)"), "{}", h.screen());
    row_of(&h, "Split the window in two");
    for row in 0..10 {
        h.mouse(Move, row, 43);
    }
    h.keys("<Home>");
    for _ in 0..7 {
        h.mouse(ScrollDown, 5, 5);
    }
    assert!(h.rows()[0].contains("(8–14 of 24)"), "{}", h.screen());
    // No room at all.
    h.editor.handle_resize(3, 2);
    h.screen();
    h.editor.handle_resize(1, 1);
    h.screen();
}

/// `Alt+C` alone: everything on Alt, with what `Alt+Z` leads to as one entry.
#[test]
fn the_alt_key_has_a_menu_of_everything_on_alt() {
    let mut h = with("new");
    // At once, without the wait the others have.
    h.keys("<A-c>");
    assert!(
        h.screen().contains("─ Alt+C: Alt with any of these keys ─"),
        "{}",
        h.screen()
    );
    // Keys with Shift as well as Alt, too.
    row_of(&h, "Down        Move the line");
    row_of(&h, "Shift+Down  Move the line");
    row_of(&h, "0–9         A repeat count");
    let row = row_of(&h, "z…          Windows, buffers, files");
    // The arrows are the menu's here, though Alt+Up and Alt+Down are bound:
    // those are picked.
    h.keys("<Down><Up>");
    assert!(is_up(&h));
    assert!(h.rows()[23].starts_with("Windows, buffers, files"));
    h.click(row, 5);
    assert!(h.screen().contains("─ Alt+Z:"), "{}", h.screen());
    h.keys("h");
    assert_eq!(windows(&h), 2);
    h.keys("<A-c>");
    h.click(row_of(&h, "Shift+Down  Move the line"), 5);
    assert_eq!(h.text(), "two\none\nthree\n");
    h.keys("<A-c><S-Down>");
    assert_eq!(h.text(), "two\nthree\none\n");
    assert!(!is_up(&h));
    h.keys("<A-c><S-Up>");
    assert_eq!(h.text(), "two\none\nthree\n");
    // Typed, it goes on as before.
    h.keys("<A-c>zh");
    assert!(!is_up(&h));
    assert_eq!(windows(&h), 3);
    // Alt with a key that begins a menu switches to that one.
    h.keys("<A-c>");
    h.tick(4000);
    h.keys("<A-z>");
    assert!(h.screen().contains("─ Alt+Z:"), "{}", h.screen());
}

/// The wheel moves the selection, and the pointer only does when it moves
/// onto another entry, so it doesn't undo the wheel by drifting.
#[test]
fn the_wheel_and_the_pointer_share_the_selection() {
    let mut h = with("new");
    h.keys("<A-z>");
    h.tick(2000);
    let row = row_of(&h, "h  Split the window in two");
    h.mouse(Move, row, 5);
    assert!(h.rows()[23].starts_with("Split the window"));
    for _ in 0..2 {
        h.mouse(ScrollDown, row, 5);
    }
    assert!(h.rows()[23].starts_with("Delete all the other"));
    // Along the same entry: the selection stays.
    h.mouse(Move, row, 6);
    h.mouse(Move, row, 20);
    assert!(h.rows()[23].starts_with("Delete all the other"));
    // Onto another, and back: it follows.
    h.mouse(Move, row - 1, 20);
    assert!(h.rows()[23].starts_with("List the buffers"));
    h.mouse(Move, row, 20);
    assert!(h.rows()[23].starts_with("Split the window"));
    // Scrolling elsewhere, then onto that entry, selects it.
    h.mouse(ScrollUp, row - 3, 5);
    h.mouse(Move, row - 3, 6);
    h.mouse(Move, row - 2, 6);
    assert!(h.rows()[23].starts_with("Visit a buffer"));
}

/// Left from the first column goes back a level, as if the last key hadn't
/// been typed, to the entry it came from.
#[test]
fn left_goes_back_a_level() {
    let mut h = with("new");
    h.keys("<A-c>");
    h.tick(2000);
    h.keys("z");
    assert!(h.screen().contains("─ Alt+Z:"), "{}", h.screen());
    // From the second column, to the first; then back.
    h.keys("<Down><Right><Left>");
    assert!(h.rows()[23].starts_with("Write all changed files"));
    h.keys("<Left>");
    assert!(
        h.screen().contains("─ Alt+C: Alt with any of these keys ─"),
        "{}",
        h.screen()
    );
    assert!(h.rows()[23].starts_with("Windows, buffers, files"));
    h.keys("^M");
    assert!(h.screen().contains("─ Alt+Z:"), "{}", h.screen());
    // There's nothing before that, so it closes, and the keys are
    // forgotten, quietly.
    let bells = h.bells;
    h.keys("<Left><Left>x");
    assert!(!is_up(&h));
    assert_eq!((h.bells, h.text().as_str()), (bells, "xone\ntwo\nthree\n"));
    h.keys("<A-z>");
    h.tick(3000);
    h.keys("<Left>");
    assert!(!is_up(&h));

    // A macro being remembered forgets the key too.
    h.keys("<A-x>[<A-x>");
    h.tick(4000);
    h.keys("r<Left>");
    assert!(h.screen().contains("─ Alt+X:"), "{}", h.screen());
    h.keys("<Left><Left><A-c>");
    h.tick(6000);
    h.keys("x<Left>z<Left>zh<A-x>]");
    assert_eq!(windows(&h), 2);
    h.keys("<A-x>m");
    assert_eq!(windows(&h), 3, "{}", h.message());
}

/// A key that begins a menu of its own switches to it, at once: `Alt+X`
/// from the `Alt+Z` menu, `Alt+C` from that.
#[test]
fn a_menu_key_switches_menus() {
    let mut h = with("new");
    h.keys("<A-z>");
    h.tick(2000);
    h.keys("<A-x>");
    assert!(h.screen().contains("─ Alt+X:"), "{}", h.screen());
    h.keys("<A-c>");
    assert!(
        h.screen().contains("─ Alt+C: Alt with any of these keys ─"),
        "{}",
        h.screen()
    );
    h.keys("z");
    assert!(h.screen().contains("─ Alt+Z:"), "{}", h.screen());
    // Keys that go on with it still do.
    h.keys("h");
    assert!(!is_up(&h));
    assert_eq!(windows(&h), 2);
    // A macro being remembered has only the keys of the menu switched to.
    h.keys("<A-x>[<A-z>");
    h.tick(4000);
    h.keys("<A-x>]");
    assert_eq!(h.message(), "Keyboard macro defined.");
    h.keys("<A-x>m");
    assert_eq!((windows(&h), h.bells), (2, 0));
    // Without a menu up, as before.
    h.keys("<A-z><A-x>");
    assert_eq!(h.message(), "Alt+Z Alt+X isn't bound to anything.");
}

/// It floats next to where you are: just below the bar clicked, or the
/// cursor's line, or else just above, from its column, and not over it.
#[test]
fn it_opens_next_to_where_you_are() {
    let text = "a line of text, and more\n".repeat(60);
    let open = |keys: &str, bar: usize| {
        let mut h = Harness::new(80, 40, &text);
        h.editor
            .load_markdown_bindings("new", md_bindings::built_in("new").unwrap());
        h.keys(keys);
        let row = bars(&h)[bar];
        let mark = menu_mark(&h, row);
        press(&mut h, Button::Left, row, mark - 1);
        let of = |s: &str| h.rows().iter().position(|r| r.contains(s)).unwrap() as u16;
        (
            of("─ Alt+C: Alt with any of these keys ─"),
            of(HINT),
            bars(&h),
            row,
        )
    };
    // Below the top window's bar; above the last one's, with no room below.
    let (top, _, bars, bar) = open("<A-z>h", 0);
    assert_eq!((top, bars.contains(&bar)), (bar + 1, true));
    let (_, bottom, bars, bar) = open("<A-z>h", 1);
    assert_eq!((bottom, bars.contains(&bar)), (bar - 1, true));

    // By a key: below the cursor's line, from its column.
    let mut h = Harness::new(80, 40, &text);
    h.editor
        .load_markdown_bindings("new", md_bindings::built_in("new").unwrap());
    h.keys("<Down><Down><Right><Right><Right>");
    let (col, row) = h.cursor();
    h.keys("<A-x>r");
    h.tick(5000);
    let top = row_of(&h, "─ Alt+X r ─");
    assert_eq!(top, row + 1);
    assert_eq!(h.rows()[top as usize].find('┌'), Some(col as usize));
    // At the end of the file, the cursor's at the bottom: above it.
    h.keys("^[<C-End>");
    let cursor = h.cursor().1;
    h.keys("<A-z>");
    h.tick(6000);
    assert_eq!(row_of(&h, HINT), cursor - 1, "{}", h.screen());
}

/// The columns are those that cut the least off the descriptions: one where
/// there's the height, more where there isn't.
#[test]
fn descriptions_are_whole_where_they_fit() {
    // The columns, and the descriptions cut short.
    let shown = |width: u16, height: u16, keys: &str| {
        let mut h = Harness::new(width, height, &"x\n".repeat(99));
        h.editor
            .load_markdown_bindings("new", md_bindings::built_in("new").unwrap());
        h.keys(keys);
        h.tick(5000);
        let rows = h.rows();
        let entries: Vec<_> = rows.iter().filter(|r| r.contains('│')).collect();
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
        let (rows, across, _) = shown(width, 50, "<A-z>");
        assert_eq!(rows, 24, "{width}: one column");
        assert!(across < 60, "{width}: {across}");
    }
    // Too short for one: two, whole if it's wide enough, else cut.
    let (rows, _, whole) = shown(120, 24, "<A-z>");
    assert_eq!(rows, 12);
    let (rows, _, cut) = shown(80, 24, "<A-z>");
    assert_eq!(rows, 12);
    assert!(cut > whole, "{cut} {whole}");
}

/// A macro that ends partway through a command opens the menu at once, and
/// the keys count as typed; one that finishes shows none. From a click, it's
/// for the window clicked on.
#[test]
fn macros_can_leave_it_open() {
    let new = md_bindings::built_in("new").unwrap();
    let mine = "\n%mode edit\n| {{macro <F9> = ab<A-z>}} | Type, then a menu. |\n\
                | {{macro <F10> = <A-x>}} | A menu. |\n\
                | {{macro <RightClick> = <A-z>h}} | Split it. |\n";
    let mut h = Harness::new(80, 24, "one\ntwo\nthree\n");
    h.editor
        .load_markdown_bindings("mine.md", &format!("{new}{mine}"));
    assert_eq!(h.editor.binding_warnings(), &[] as &[String]);
    h.keys("<F9>");
    assert!(h.screen().contains("─ Alt+Z:"), "{}", h.screen());
    h.keys("h");
    assert_eq!((windows(&h), h.text().as_str()), (2, "abone\ntwo\nthree\n"));
    // Finished: no menu, and the window clicked on is the one split.
    let before = bars(&h);
    assert_eq!(before, [11, 22]);
    press(&mut h, Button::Right, 2, 3);
    h.tick(5000);
    assert!(!is_up(&h));
    assert_eq!(bars(&h), [5, 11, 22]);
    // Remembering stops from a menu however it was opened, and keeps only
    // what came before.
    for by_key in [true, false] {
        h.keys("<A-x>[z");
        if by_key {
            h.keys("<F10>");
        } else {
            let bar = bars(&h)[0];
            let mark = menu_mark(&h, bar);
            press(&mut h, Button::Left, bar, mark);
            h.keys("x");
        }
        assert!(h.screen().contains("─ Alt+X:"), "{by_key}");
        h.keys("]");
        assert_eq!(h.message(), "Keyboard macro defined.", "{by_key}");
        let was = h.text();
        h.keys("<A-x>m");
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
         %define 8 both alt=^K ctrl=^K\n%define 9 plain ctrl=x\n",
    );
    let e = h.editor.binding_warnings().join("\n");
    for want in [
        "mine.md:1: %define: menu= needs a time in milliseconds, not soon",
        "mine.md:2: %menu needs keys and a name: %menu <A-x> Macros",
        "mine.md:3: unknown key <Nope> in %menu",
        "mine.md:5: %define: ^K can't stand for both Alt and Ctrl",
        "mine.md:6: %define: ctrl= needs a key such as ^K, not x",
    ] {
        assert!(e.contains(want), "{want}\nnot in\n{e}");
    }
    assert!(!e.contains("mine.md:4"), "{e}");
}
