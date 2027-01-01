//! Insert mode (map 1) and the `default` bindings, which are to be the next
//! default: typing goes in the text, commands are on Ctrl, Alt and the rest.

mod harness;

use harness::{Harness, numbered_lines};
use zilch_core::{CursorShape, Style};

fn open(path: &str, text: &str) -> Harness {
    let mut h = Harness::empty(60, 12);
    let source = zilch_core::md_bindings::built_in("default").expect("default");
    h.editor.load_markdown_bindings("default", source);
    assert_eq!(h.editor.binding_warnings(), [] as [&str; 0]);
    h.files.insert(path.into(), text.as_bytes().to_vec());
    h.open(path);
    // Files start in control mode: these tests type.
    h.keys("<Esc>");
    h
}

fn selected(h: &Harness) -> String {
    let frame = h.editor.render();
    let spans = frame.rows.iter().flat_map(|r| &r.spans);
    spans
        .filter(|s| s.style == Style::Selected)
        .map(|s| s.text.as_str())
        .collect()
}

#[test]
fn insert_mode_types_everything() {
    let mut h = open("a.txt", "one\ntwo\n");
    assert_eq!(h.editor.cursor_shape(), CursorShape::BlinkingBar);
    // A backslash starts a template, so two type one.
    h.keys("wv 5\\\\\\\\/`~é^M");
    assert_eq!(h.text(), "wv 5\\/`~é\none\ntwo\n");
    // Its letter is I, and the rest of the line stays where it is.
    assert_eq!(letter(&h), " I ");
    h.keys("X");
    assert_eq!(h.rows()[1].trim_end(), "Xone");
    // A run of typing, from the Return that began it, is one undo step.
    h.keys("^Z^Z");
    assert_eq!(h.text(), "one\ntwo\n");
    h.keys("^Y");
    assert_eq!(h.text(), "wv 5\\/`~éone\ntwo\n");
}

/// The mode's letter, first on the mode line.
fn letter(h: &Harness) -> String {
    let row = h.mode_line_rows()[0];
    h.editor.render().rows[row].spans[0].text.clone()
}

/// Esc in control mode ends a selection first, as in insert mode, then goes
/// to insert mode (the user's, 2026-12-27); Space still types over one.
#[test]
fn esc_in_control_mode_ends_the_selection_first() {
    let mut h = open("a.txt", "abc\n");
    h.keys("<Esc><S-Right><S-Right><Esc>");
    assert_eq!(letter(&h), " C ");
    h.keys("^X");
    assert_eq!(h.text(), "", "nothing selected: ^X cuts the line");
    h.keys("^Z<Esc>");
    assert_eq!(letter(&h), " I ");
    h.keys("<Esc><C-Home><S-Right><S-Right><Space>");
    assert_eq!((letter(&h).as_str(), h.text().as_str()), (" I ", " c\n"));
    h.keys("<Esc>y");
    assert_eq!(h.message(), "Control mode: Esc to type.");
    // The Macros menu's c goes to control mode keeping it.
    h.keys("i<S-Left><A-z>xc");
    assert_eq!((letter(&h).as_str(), h.text().as_str()), (" C ", " c\n"));
    h.keys("^X");
    assert_eq!(h.text(), "c\n");
    // From control mode it stays there: a macro's way there from anywhere.
    h.keys("<S-Right><A-z>xc");
    assert_eq!(letter(&h), " C ");
    assert_eq!(h.message(), "");
    h.keys("^X");
    assert_eq!(h.text(), "\n");
    // From readonly mode, whichever mode it came from, keeping it too.
    for from in ["", "i"] {
        h.keys(&format!("`ab<Esc><C-Home>{from}<S-Right><A-z>br"));
        assert_eq!(letter(&h), " R ", "{from}");
        h.keys("<A-z>xc");
        assert_eq!(letter(&h), " C ", "{from}");
        h.keys("^X");
        assert_eq!(h.text().trim_end(), "b", "{from}");
        h.keys("^X");
        h.keys("<A-z>xc<A-z>xc");
        assert_eq!(letter(&h), " C ", "{from}");
    }
}

/// The original's single keys for what has no menu letter, in control mode
/// and readonly mode: pages, the remembered place, help, checkpoints; w%
/// says where the cursor is. The ends of the line are Alt+M, in insert mode
/// too: `m` went (the user's, 2026-12-29).
#[test]
fn the_original_s_single_keys() {
    let mut h = open("a.txt", "one two\nthree\n");
    let page = |h: &mut Harness| {
        h.keys("w%");
        let m = h.message();
        m[m.find("Page: ").unwrap() + 6..]
            .split(' ')
            .next()
            .unwrap()
            .to_string()
    };
    h.keys("<Esc>");
    for readonly in ["", "br"] {
        h.keys(&format!("<C-Home>{readonly}m"));
        assert_eq!(h.cursor(), (0, 0), "{readonly}");
        h.keys("<A-m>");
        assert_eq!(h.cursor(), (7, 0), "{readonly}");
        h.keys("<A-m>");
        assert_eq!(h.cursor(), (0, 0), "{readonly}");
        // Remember here, go elsewhere, swap, and back.
        h.keys("=<Down>*");
        assert_eq!(h.cursor(), (0, 0), "{readonly}");
        h.keys("^");
        assert_eq!(h.cursor(), (0, 1), "{readonly}");
        h.keys("w%");
        assert!(h.message().starts_with("Mod: N"), "{}", h.message());
        h.keys("!");
        h.keys("#1^M");
        assert_eq!(page(&mut h), "1", "{readonly}");
        h.keys("-");
        assert_eq!(page(&mut h), "0", "{readonly}");
        h.keys("+");
        assert_eq!(page(&mut h), "1", "{readonly}");
        h.keys("-?");
        assert!(h.screen().contains("Help"), "{readonly}");
        h.keys("q");
        if !readonly.is_empty() {
            h.keys("br");
        }
    }
    h.keys("`<C-Home><A-m>");
    assert_eq!(h.cursor(), (7, 0));
    h.keys("x");
    assert_eq!(h.text(), "one twox\nthree\n");
}

/// The original's ^F, deleting the spaces and tabs around the cursor
/// (`KEY1.BND:351`): ^\, and the Delete menu's w; from
/// control mode, into insert mode, as there; readonly mode says no.
#[test]
fn white_space_is_deleted_around_the_cursor() {
    let mut h = open("a.txt", "a  \t b\n");
    h.keys("<Right><Right>^\\");
    assert_eq!((h.text().as_str(), letter(&h).as_str()), ("ab\n", " I "));
    h.keys("^Z<Esc><Right><Right>edw");
    assert_eq!((h.text().as_str(), letter(&h).as_str()), ("ab\n", " I "));
    h.keys("^Z<Esc>br^\\");
    assert_eq!(h.text(), "a  \t b\n");
    assert!(h.message().contains("readonly"), "{}", h.message());
}

/// Help and the buffer list take each other's place (the user's,
/// 2026-12-27): ^P or bl from help, F1 or ? from the list; closing either
/// goes back to the windows they were opened from.
#[test]
fn help_and_the_buffer_list_switch() {
    let mut h = open("a.txt", "one\n");
    h.keys("<Esc>wh");
    let before = h.mode_line_rows();
    assert_eq!(before.len(), 2);
    let title = |h: &Harness| h.rows()[h.mode_line_rows()[0]].clone();
    for (help, list) in [("<F1>", "^P"), ("?", "bl")] {
        h.keys(help);
        assert!(title(&h).contains("Help"), "{}", title(&h));
        h.keys(list);
        assert!(title(&h).contains("Buffer list"), "{}", title(&h));
        assert_eq!(h.mode_line_rows().len(), 1);
        h.keys(help);
        assert!(title(&h).contains("Help"), "{}", title(&h));
        h.keys("q");
        assert_eq!(h.mode_line_rows(), before, "{help}");
        assert_eq!(h.text(), "one\n");
    }
}

/// New (the user's, 2026-12-26): files and buffers start in control mode,
/// `C`, where the keys are insert mode's but don't type: letters open the
/// menus, or say how to type.
#[test]
fn files_start_in_control_mode() {
    let start = || {
        let mut h = Harness::empty(60, 12);
        let source = zilch_core::md_bindings::built_in("default").expect("default");
        h.editor.load_markdown_bindings("default", source);
        h.files.insert("a.txt".into(), b"one two\n".to_vec());
        h.open("a.txt");
        h
    };
    let mut h = start();
    assert_eq!(letter(&h), " C ");
    assert_eq!(h.editor.cursor_shape(), CursorShape::Default);
    for key in ["y", "Y", "m", "M", "}", "<Tab>"] {
        h.keys(key);
        assert_eq!(h.message(), "Control mode: Esc to type.", "{key}");
        assert_eq!(h.text(), "one two\n", "{key}");
    }
    // Digits are a repeat count.
    h.keys("2<Right>");
    assert_eq!(h.cursor(), (2, 0));
    h.keys("<Home>");
    // Moving and deleting as in insert mode.
    h.keys("<End><C-Backspace>");
    assert_eq!((h.text(), letter(&h)), ("one \n".into(), " C ".into()));
    h.keys("^Z");
    // Esc, ` and Insert go to insert mode, and Esc comes back; `i` doesn't
    // (the user's, 2026-12-28).
    h.keys("i");
    assert_eq!((h.text(), letter(&h)), ("one two\n".into(), " C ".into()));
    for key in ["<Esc>", "`", "<Insert>"] {
        h.keys(key);
        assert_eq!(letter(&h), " I ", "{key}");
        assert_eq!(h.editor.cursor_shape(), CursorShape::BlinkingBar);
        h.keys("<Esc>");
        assert_eq!(letter(&h), " C ", "{key}");
    }
    // Space, Enter, Backspace and Delete do what they do, into insert mode.
    for (key, text) in [
        ("<Space>", "one  two\n"),
        ("<Enter>", "one\n two\n"),
        ("<Backspace>", "on two\n"),
        ("<Delete>", "onetwo\n"),
    ] {
        let mut h = start();
        h.keys("<Right><Right><Right>");
        h.keys(key);
        assert_eq!((h.text(), letter(&h)), (text.into(), " I ".into()), "{key}");
    }
    // Esc in insert mode ends a selection first.
    let mut h = start();
    h.keys("<Esc><S-Right><Esc>");
    assert_eq!((selected(&h), letter(&h)), ("".into(), " I ".into()));
    h.keys("<Esc>");
    assert_eq!(letter(&h), " C ");
    // q and Q exit, as ^Q does.
    for key in ["q", "Q"] {
        let mut h = start();
        h.keys(key);
        assert!(h.exited, "{key}: {}", h.screen());
    }
}

/// New: the menus on letters, in control and readonly modes, as on the
/// `Ctrl+Alt` keys; `m` the Macros menu.
#[test]
fn letters_open_the_menus() {
    let mut h = Harness::empty(80, 24);
    let source = zilch_core::md_bindings::built_in("default").expect("default");
    h.editor.load_markdown_bindings("default", source);
    h.files.insert("a.txt".into(), b"one\n".to_vec());
    h.open("a.txt");
    for readonly in [false, true] {
        for (key, title) in [
            ("w", "This window (Alt+Z w)"),
            ("p", "This pane (Alt+Z p)"),
            ("b", "This file (Alt+Z b)"),
            ("e", "Editing (Alt+Z e)"),
            ("z", "Zilch (Alt+Z)"),
            ("x", "Macros (Alt+Z x)"),
        ] {
            h.keys(key);
            assert!(
                h.screen().contains(title),
                "{key} {readonly}\n{}",
                h.screen()
            );
            h.keys("<Esc>");
            assert!(!h.screen().contains(title), "{key} {readonly}");
        }
        h.keys("<A-z>br");
    }
    // Esc in readonly mode stays there.
    h.keys("<A-z>br<Esc>");
    assert_eq!(letter(&h), " R ");
    // In insert mode they type.
    h.keys("<A-z>br<Esc>wpbezm");
    assert_eq!(h.text(), "wpbezmone\n");
}

/// New: a count before a menu's letter is for what's picked from it, as
/// before the menu's `Ctrl+Alt` key.
#[test]
fn a_count_before_a_menu_letter_is_for_its_pick() {
    let mut h = Harness::new(60, 20, &harness::numbered_lines(20));
    h.keys("10xj");
    assert_eq!(h.cursor(), (0, 10));
    h.keys("3<A-z>xk");
    assert_eq!(h.cursor(), (0, 7));
}

/// New: a click on the mode's letter: `C` to readonly mode, `R` back to
/// control mode, `I` to control mode.
#[test]
fn the_mode_s_letter_is_a_button() {
    let mut h = Harness::empty(60, 12);
    let source = zilch_core::md_bindings::built_in("default").expect("default");
    h.editor.load_markdown_bindings("default", source);
    h.files.insert("a.txt".into(), b"one\n".to_vec());
    h.open("a.txt");
    let row = h.mode_line_rows()[0] as u16;
    // C to readonly and back; I to readonly and back.
    for (keys, after) in [("", " R "), ("", " C "), ("<Esc>", " R "), ("", " I ")] {
        h.keys(keys);
        h.click(row, 1);
        assert_eq!(letter(&h), after, "{keys}");
    }
}

/// New (the user's, 2026-12-27): leaving readonly mode goes back to the
/// mode the file came from, control or insert; a file that started
/// readonly goes to the mode files start in, the bindings' first unless
/// `--initial-edit-mode` says another, which new files start in too.
#[test]
fn readonly_goes_back_where_it_came_from() {
    let start = |initial: Option<&str>, readonly: bool| {
        let mut h = Harness::empty(60, 12);
        h.editor.set_readonly_files(readonly);
        if let Some(mode) = initial {
            h.editor.set_initial_edit_mode(mode).unwrap();
        }
        h.files.insert("a.txt".into(), b"one\n".to_vec());
        h.open("a.txt");
        h
    };
    let mut h = start(None, false);
    for (keys, after) in [
        ("br", " R "),
        ("br", " C "),
        ("`<A-z>br", " R "),
        ("br", " I "),
    ] {
        h.keys(keys);
        assert_eq!(letter(&h), after, "{keys}");
    }
    // Started readonly: to the first mode, or the one asked for.
    for (initial, after) in [(None, " C "), (Some("insert"), " I ")] {
        let mut h = start(initial, true);
        assert_eq!(letter(&h), " R ", "{initial:?}");
        h.keys("br");
        assert_eq!(letter(&h), after, "{initial:?}");
    }
    // Files and new buffers start in it.
    let mut h = start(Some("insert"), false);
    assert_eq!(letter(&h), " I ");
    h.keys("x<A-z>wbnotes^M");
    assert_eq!((letter(&h), h.text()), (" I ".into(), String::new()));
    // Only one of the bindings' maps a buffer can be in.
    for name in ["typing", "prompt", "overstrike", "change"] {
        let said = h.editor.set_initial_edit_mode(name).unwrap_err();
        let they = "they have control, insert, readonly, view";
        assert_eq!(said, format!("the bindings have no mode {name}: {they}"));
    }
    // readonly leaves no way out.
    let mut h = start(Some("readonly"), false);
    assert_eq!(letter(&h), " R ");
    h.keys("br");
    assert_eq!(letter(&h), " R ");
}

#[test]
fn keys_other_editors_have() {
    let mut h = open("a.txt", "one two\nthree\n");
    h.keys("<C-S-Right>");
    assert_eq!(selected(&h), "one");
    h.keys("^C<Esc>");
    assert_eq!(selected(&h), "");
    h.keys("<End>^V");
    assert_eq!(h.text(), "one twoone\nthree\n");
    h.keys("^A");
    assert_eq!(selected(&h), "one twoonethree");
    h.keys("q");
    assert_eq!(h.text(), "q");
    h.keys("^Z^X");
    assert_eq!(h.text(), "", "undo selects it again");
    h.keys("^Z^G2^M");
    assert_eq!(h.cursor().1, 1);
    // Find, and find again; what's typed replaces the match.
    h.keys("^Fth<Esc>");
    assert_eq!(selected(&h), "th");
    h.keys("q^C^Fe<Esc><F3>");
    assert_eq!(
        (h.text().lines().nth(1), selected(&h).as_str()),
        (Some("qree"), "e")
    );
    assert_eq!(h.editor.cursor_position(), 15);
    h.keys("<F3>");
    assert_eq!(h.message(), "Can't find it!");
}

/// Alt with a letter is either case.
#[test]
fn alt_is_either_case() {
    for keys in ["<A-f>", "<A-F>"] {
        let mut h = open("a.txt", "one two\n");
        h.keys(keys);
        assert_eq!(
            (h.cursor(), h.text().as_str()),
            ((3, 0), "one two\n"),
            "{keys}"
        );
    }
}

/// `Alt+N` and `Alt+P` go forward and back by procedures or headings,
/// where the original had `v` and `f` (the user's, 2026-12-29: they were
/// `Ctrl+Alt+.` and `Ctrl+Alt+,`, and `Alt+.` and `Alt+,`).
#[test]
fn alt_n_and_p_go_by_headings() {
    let mut h = open("a.md", "# One\n\ntext\n\n# Two\n\nmore\n\n# Three\n");
    let keys = [("<A-n>", 5), ("<A-n>", 9), ("<A-p>", 5), ("<A-p>", 1)];
    for (keys, to) in keys {
        h.keys(keys);
        let before = &h.text()[..h.editor.cursor_position()];
        assert_eq!(before.matches('\n').count() + 1, to, "{keys}");
    }
    h.keys("<A-v>");
    assert_eq!(h.message(), "Alt+V isn't bound to anything.");
    h.keys("<A-.>");
    assert_eq!(h.message(), "Alt+. isn't bound to anything.");
}

/// Alt with Left and Right is as Ctrl with them; macOS's Terminal sends it as
/// Alt+B and Alt+F.
#[test]
fn alt_goes_by_words_as_ctrl_does() {
    let after = |keys: &str| {
        let mut h = open("a.txt", "one two three four\n");
        h.keys(keys);
        (h.cursor(), selected(&h))
    };
    let (two, _) = after("<C-Right><C-Right>");
    let (back, _) = after("<C-Right><C-Right><C-Left>");
    assert!(two.0 > back.0 && back.0 > 0);
    assert_eq!(after("<A-Right><A-Right>").0, two);
    assert_eq!(after("<A-Right><A-Right><A-Left>").0, back);
    assert_eq!(after("<A-f><A-f>").0, two);
    assert_eq!(after("<A-f><A-f><A-b>").0, back);
    // With Shift, selecting.
    let ctrl = after("<C-Right><C-S-Right><C-S-Right><C-S-Left>");
    assert!(!ctrl.1.is_empty());
    assert_eq!(after("<A-Right><A-S-Right><A-S-Right><A-S-Left>"), ctrl);
    // In the answer to a question too.
    for back in ["<A-b>", "<A-Left>"] {
        let mut h = open("a.txt", "one xtwo\n");
        h.keys(&format!("^Fone two{back}x<Enter>"));
        assert_eq!(h.message(), "", "{back}");
    }
}

/// Alt+Shift+Up and Down move lines too, for terminals that make Ctrl+Up of
/// Alt+Up.
#[test]
fn lines_move_with_alt_and_shift_too() {
    for (up, down) in [("<A-Up>", "<A-Down>"), ("<A-S-Up>", "<A-S-Down>")] {
        let mut h = open("a.txt", "one\ntwo\nthree\n");
        h.keys(&format!("{down}{down}"));
        assert_eq!(h.text(), "two\nthree\none\n", "{down}");
        h.keys(up);
        assert_eq!(h.text(), "two\none\nthree\n", "{up}");
        // Lines selected stay selected.
        h.keys(&format!("<C-Home><S-Down><S-Down>{down}"));
        assert_eq!(h.text(), "three\ntwo\none\n", "{down}");
        assert_eq!(selected(&h).replace('\n', ""), "twoone", "{down}");
        h.keys(&format!("<A-z>br{down}"));
        assert_eq!(
            h.message(),
            "a.txt is in readonly mode; Alt+Z b r leaves it."
        );
        assert_eq!(h.text(), "three\ntwo\none\n");
    }
}

/// `Alt+Shift+N` selects to where `Alt+N` goes, scrolling only as far as
/// it must; `Alt+Shift+P` back. Not `Alt+>` and `Alt+<`, nor
/// `Ctrl+Shift+Up` and `Down` (the user's, 2026-12-29).
#[test]
fn headings_and_paragraphs_are_selected_to() {
    let text = "# One\n\ntext\n\n# Two\n\nmore\n\n# Three\n";
    let mut h = open("a.md", text);
    h.keys("<A-N>");
    assert_eq!(selected(&h), "# Onetext");
    assert_eq!(h.rows()[0], "# One", "not scrolled");
    h.keys("<A-N>");
    assert_eq!(selected(&h), "# Onetext# Twomore");
    h.keys("<A-P>");
    assert_eq!(selected(&h), "# Onetext");
    h.keys("<Delete>");
    assert_eq!(h.text(), "# Two\n\nmore\n\n# Three\n");
    // The Move menu's N and P, with Shift (the user's, 2026-12-30: a
    // Select menu's n and p).
    h.keys("<Esc>^Z<C-Home>emNemN");
    assert_eq!(selected(&h), "# Onetext# Twomore");
    h.keys("emP");
    assert_eq!(selected(&h), "# Onetext");
    h.keys("<Esc><C-Home>emn");
    assert_eq!(h.rows()[0], "# Two");
    // With a count, and then without selecting, which puts it at the top.
    h.keys("^Z<C-Home><A-2><A-N>");
    assert_eq!(h.rows()[0], "# One");
    h.keys("<C-Home><A-n>");
    assert_eq!(h.rows()[0], "# Two");
    // Text goes by paragraphs, and it's only looking, so readonly too.
    let mut h = open("a.txt", "one\ntwo\n\nthree\n");
    h.keys("<A-z>br<A-N>");
    assert_eq!(selected(&h), "onetwo");
    for (key, name) in [("<C-S-Down>", "Ctrl+Shift+Down"), ("<A->>", "Alt+>")] {
        h.keys(&format!("<Esc>{key}"));
        assert_eq!(h.message(), format!("{name} isn't bound to anything."));
    }
}

#[test]
fn counts_are_digits_with_alt() {
    let mut h = open("a.txt", &numbered_lines(40));
    h.keys("<A-1><A-2><Down>");
    assert_eq!(h.message(), "");
    h.keys("^C^X");
    assert_eq!(h.message(), "Cut the line.");
    assert!(
        !h.text()
            .contains(numbered_lines(40).lines().nth(12).unwrap())
    );
    let mut h = open("a.txt", "");
    h.keys("<A-3>x<A-2>y7");
    assert_eq!(h.text(), "xxxyy7");
}

/// A remembered macro leaves out the keys that stop it, typed or picked
/// from the menu a key opens.
#[test]
fn macros_are_remembered_with_either_prefix() {
    for menu in [false, true] {
        let mut h = open("a.txt", "");
        h.keys("<A-z>x[ab<A-z>x");
        // Or with its menu up, moving in it first.
        if menu {
            h.keys("<Down>");
        }
        h.keys("]");
        assert_eq!(h.message(), "Keyboard macro defined.");
        h.keys("<A-2><F4>");
        assert_eq!(h.text(), "ababab", "{menu}");
    }
}

/// Digits are a repeat count in readonly mode and help, as in control mode
/// (the user's, 2026-12-28).
#[test]
fn digits_are_a_count_in_readonly_mode_and_help() {
    let mut h = open("a.txt", "one\ntwo\nthree\nfour\nfive\n");
    h.keys("<A-z>br");
    h.keys("3<Down>");
    assert_eq!(h.cursor().1, 3);
    assert_eq!(h.message(), "");
    h.keys("<F1>");
    let row = h.cursor().1;
    h.keys("4<Down>");
    assert_eq!(h.cursor().1, row + 4, "{}", h.screen());
    assert!(h.screen().contains("Zilch keys"));
}

#[test]
fn readonly_and_help() {
    let mut h = open("a.txt", "one\ntwo\n");
    h.keys("<A-z>br");
    assert!(h.rows().join("\n").contains("<R>"), "{}", h.screen());
    // Only the key for it takes a file out of readonly mode; the typing and
    // editing keys say which it is.
    for key in [
        "<Enter>",
        "y",
        "Y",
        "é",
        "<Tab>",
        "<Backspace>",
        "<Delete>",
        "^Z",
        "^V",
        "^X",
        "^D",
        "<A-/>",
    ] {
        h.keys(key);
        assert_eq!(
            h.message(),
            "a.txt is in readonly mode; Alt+Z b r leaves it."
        );
        assert!(h.rows().join("\n").contains("<R>"), "{}", h.screen());
    }
    h.paste("x");
    assert_eq!(
        h.message(),
        "a.txt is in readonly mode; Alt+Z b r leaves it."
    );
    // Out of it, back to insert mode, where it came from.
    h.keys("<A-z>br");
    assert!(h.rows().join("\n").contains("<I>"), "{}", h.screen());
    h.keys("q");
    assert_eq!(h.text(), "qone\ntwo\n");
    for key in ["<F1>", "<A-?>"] {
        h.keys(key);
        assert!(h.screen().contains("Zilch keys"), "{key}: {}", h.screen());
        // Typing there doesn't close it.
        h.keys("y");
        assert_eq!(
            h.message(),
            "Can't be changed; q, Esc or Enter closes help."
        );
        assert!(h.screen().contains("Zilch keys"), "{key}: {}", h.screen());
        h.keys("<Enter>");
        assert!(h.screen().contains("qone"), "{key}: {}", h.screen());
    }
    // Leaving asks about what isn't saved.
    h.keys("^Q");
    assert!(h.screen().contains("Save file [Y/n]?"), "{}", h.screen());
}

/// `<A-x>` is either case and `<A-X>` the capital, so a file can have both.
#[test]
fn a_file_can_tell_alt_from_alt_shift() {
    let mut h = open("a.txt", "one\n");
    let prompt = "%mode prompt\n{{exit_prompt_mode <Enter>}}\n%mode running\n{{interrupt ^C}}\n";
    let source = format!(
        "%mode control\n{{{{goto_end_of_file <A-e>}}}} {{{{end_of_line <A-E>}}}}\n{prompt}"
    );
    h.editor.load_markdown_bindings("test", &source);
    assert_eq!(h.editor.binding_warnings(), [] as [&str; 0]);
}

/// Return starts the new line under the one it leaves.
#[test]
fn return_keeps_the_indentation() {
    let mut h = open("a.txt", "    one\n\ttwo\n");
    h.keys("<End><Enter>x");
    assert_eq!(h.text(), "    one\n    x\n\ttwo\n");
    // With a tab, as the line has it; from the middle of a line too.
    h.keys("<Down><End><Left><Enter>");
    assert_eq!(h.text(), "    one\n    x\n\ttw\n\to\n");
    // Before the text, only the blanks before the cursor; at the start of
    // the line, none.
    let mut h = open("a.txt", "    one\n");
    h.keys("<Right><Right><Enter>");
    assert_eq!(h.text(), "  \n    one\n");
    let mut h = open("a.txt", "    one\n");
    h.keys("<Enter>");
    assert_eq!(h.text(), "\n    one\n");
    // A line of only blanks is left empty, and the indentation carries on.
    let mut h = open("a.txt", "  one");
    h.keys("<End><A-3><Enter>x");
    assert_eq!(h.text(), "  one\n\n\n  x");
    // It and what's typed after it are one undo step.
    h.keys("^Z^Z^Z");
    assert_eq!(h.text(), "  one");
    // It replaces a selection.
    h.keys("<End><S-Left><Enter>x");
    assert_eq!(h.text(), "  on\n  x");
}

#[test]
fn esc_closes_help_lists_and_previews() {
    let mut h = open("a.md", "# one\n");
    h.keys("<S-Right>");
    for key in ["<F1>", "^P"] {
        h.keys(key);
        assert!(!h.screen().contains("# one"), "{key}: {}", h.screen());
        // With something selected, Esc ends that first.
        h.keys("<S-Right><Esc>");
        assert!(!h.screen().contains("# one"), "{key}: {}", h.screen());
        assert_eq!(selected(&h), "");
        h.keys("<Esc>");
        assert!(h.screen().contains("# one"), "{key}: {}", h.screen());
        assert_eq!(selected(&h), "#", "the file's selection is kept");
    }
    h.keys("^Py");
    assert_eq!(
        h.message(),
        "Can't be changed; Enter goes to that buffer; q or Esc closes the list."
    );
    h.keys("<Esc>");
    let rows = h.rows();
    h.keys("<A-z>bpy");
    assert_eq!(
        h.message(),
        "Enter goes to this place in the file; q or Esc closes the preview."
    );
    h.keys("<Esc>");
    assert_eq!(h.rows()[..10], rows[..10]);
    // A file stays in readonly mode.
    h.keys("<Esc><A-z>br<Esc>y");
    assert_eq!(
        h.message(),
        "a.md is in readonly mode; Alt+Z b r leaves it."
    );
    assert_eq!(h.text(), "# one\n");
}

/// `^Q` exits from help, the buffer list and previews, rather than closing
/// them, asking about the file as it would from there.
#[test]
fn exit_exits_from_help_lists_and_previews() {
    for key in ["<F1>", "^P", "<A-z>bp"] {
        let mut h = open("a.md", "# one\n");
        h.keys(key);
        h.keys("^Q");
        assert!(h.exited, "{key}: {}", h.screen());

        let mut h = open("a.md", "# one\n");
        h.keys("x");
        h.keys(key);
        h.keys("^Q");
        assert!(!h.exited, "{key}");
        assert!(h.screen().contains("Save file [Y/n]?"), "{}", h.screen());
        assert!(h.screen().contains("x# one"), "{key}: {}", h.screen());
        h.keys("<Enter>");
        assert!(h.exited, "{key}: {}", h.screen());
        assert_eq!(h.files["a.md"], b"x# one\n", "{key}");
    }
    // Text with no file yet is asked about from its preview too.
    let mut h = open("a.md", "# one\n");
    h.keys("<A-z>wbnotes<Enter><Esc>");
    h.keys("two");
    h.keys("<A-z>bmmarkdown<Enter><A-z>bp^Q");
    assert!(!h.exited);
    assert!(h.screen().contains("Save file [Y/n]?"), "{}", h.screen());
}

/// Alt+Q writes every changed file and exits, without asking, from help and
/// the buffer list too.
#[test]
fn alt_q_writes_everything_and_exits() {
    for key in ["", "<F1>", "^P", "<A-z>br"] {
        let mut h = open("a.md", "one\n");
        h.files.insert("b.md".into(), b"two\n".to_vec());
        h.keys("x^Ob.md<Enter><Esc>y");
        h.keys(key);
        h.keys("<A-q>");
        assert!(h.exited, "{key}: {}", h.screen());
        assert_eq!(h.files["a.md"], b"xone\n", "{key}");
        assert_eq!(h.files["b.md"], b"ytwo\n", "{key}");
    }
}

/// Text with no file is asked about, if it's the current buffer, once the
/// files are written, as in the original (`EDIT.RAT:192`).
#[test]
fn writing_everything_asks_about_text_with_no_file() {
    for key in ["", "<F1>"] {
        let start = || {
            let mut h = open("a.md", "one\n");
            h.keys("x<A-z>wbnotes<Enter><Esc>two");
            h.keys(key);
            h.keys("<A-q>");
            assert!(!h.exited, "{key}");
            assert!(h.screen().contains("Save file [Y/n]?"), "{}", h.screen());
            assert_eq!(h.files["a.md"], b"xone\n", "{key}");
            h
        };
        let mut h = start();
        h.keys("<Esc>");
        assert!(!h.exited);
        assert_eq!(h.text(), "two");
        let mut h = start();
        h.keys("n<Enter>");
        assert!(h.exited);
        let mut h = start();
        h.keys("<Enter>n.txt<Enter>");
        assert!(h.exited, "{}", h.screen());
        assert!(h.files["n.txt"].starts_with(b"two"));
    }
    // Not if it isn't the current one.
    let mut h = open("a.md", "one\n");
    h.keys("<A-z>wbnotes<Enter>two<A-z>wp<A-q>");
    assert!(h.exited, "{}", h.screen());
}

/// For `zilch --help`.
#[test]
fn the_help_keys_are_all_named() {
    let h = open("a.txt", "");
    assert_eq!(h.editor.help_keys().as_deref(), Some("F1 or Alt+?"));
}

/// A session saved with one set's keys, opened with another's: a readonly
/// file goes back to a map the set in use has keys for, or no key at all
/// would do anything, not even exit.
#[test]
fn leaving_readonly_after_changing_bindings() {
    let mut h = Harness::empty(60, 12);
    h.files.insert("a.txt".into(), b"one\n".to_vec());
    h.open("a.txt");
    h.keys("<A-z>br");
    let session = h.editor.session().expect("session");
    // A set of one's own, with no readonly map.
    let mine = "%define 0 control\n%define 1 insert exit=control\n%mode control\n\
                {{enter_insert_mode i}}\n%mode insert\n{{in_self_insert \\40-~}}\n";
    let mut n = Harness::empty(60, 12);
    n.editor.load_markdown_bindings("mine", mine);
    n.files = h.files.clone();
    n.editor.restore_session(&session, false);
    n.service();
    n.keys("iq");
    assert_eq!(n.text(), "qone\n", "{}", n.message());
}

/// `q` closes what Zilch shows, as in `less`: at once, even with a
/// search's match selected. Return in a preview goes to the file.
#[test]
fn q_closes_help_lists_and_previews() {
    let mut h = open("a.md", "# one\n");
    let before = h.rows();
    for (show, text) in [("<A-?>", "keys"), ("^P", "a.md")] {
        h.keys(show);
        h.keys(&format!("^F{text}<Esc>"));
        assert_eq!(selected(&h), text, "{show}");
        h.keys("q");
        assert!(h.screen().contains("# one"), "{show}: {}", h.screen());
    }
    h.keys("<A-z>bp");
    assert_ne!(h.rows()[..10], before[..10]);
    h.keys("q");
    assert_eq!(h.rows()[..10], before[..10]);
    h.keys("<A-z>bp<Enter>");
    assert_eq!(h.text(), "# one\n", "the file's window");
    assert_ne!(h.rows()[..10], before[..10], "still open");
    // The key for leaving readonly mode is only for files.
    h.keys("<A-z>pn<A-z>br");
    assert!(h.message().contains(" the preview."), "{}", h.message());
    assert_ne!(h.rows()[..10], before[..10], "still open");
    h.keys("q<A-?><A-z>br");
    // The r after a key that opens no menu in help says how to close it.
    let m = h.message();
    let said = m.ends_with(" isn't bound to anything.") || m.ends_with(" closes help.");
    assert!(said, "{m}");
    assert!(!h.screen().contains("# one"), "still open");
}

#[test]
fn deleting_a_line_leaves_what_was_copied() {
    for key in ["^D", "<C-S-k>"] {
        let mut h = open("a.txt", "one\ntwo\nthree\nfour\nfive\n");
        h.keys(&format!("^C<Down><Right>{key}"));
        assert_eq!(h.text(), "one\nthree\nfour\nfive\n");
        assert_eq!(h.clipboard.as_deref(), Some("one\n"));
        h.keys(&format!("^V<A-2>{key}"));
        assert_eq!(h.text(), "one\none\nfive\n");
        h.keys("^Z^Z");
        assert_eq!(h.text(), "one\nthree\nfour\nfive\n", "one step each");
        // Every line a selection touches.
        h.keys(&format!("<C-Home><Right><S-Down>{key}"));
        assert_eq!(h.text(), "four\nfive\n");
        h.keys("^Z");
        assert_eq!(selected(&h), "net", "undo selects it again");
        h.keys(&format!("<C-End>{key}"));
        assert_eq!(h.message(), "There's no line here to delete.");
    }
}

/// In a line that wraps, End goes to the end of the cursor's row first (on
/// its last character), then the line's; Home to the row's start, then the
/// line's first non-blank, then its start.
#[test]
fn home_and_end_go_by_rows_in_a_wrapped_line() {
    let mut h = Harness::new(20, 10, "  aaaa bbbb cccc dddd eeee ffff gggg hhhh\nnext\n");
    h.editor.load_markdown_bindings(
        "default",
        zilch_core::md_bindings::built_in("default").unwrap(),
    );
    h.keys("<Esc>");
    let at = |h: &mut Harness, keys: &str| {
        h.keys(keys);
        h.editor.cursor_position()
    };
    // The rows: "  aaaa bbbb cccc ", "dddd eeee ffff ", "gggg hhhh".
    assert_eq!(at(&mut h, "<End>"), 16);
    assert_eq!(at(&mut h, "<End>"), 41);
    assert_eq!(at(&mut h, "<End>"), 41);
    assert_eq!(at(&mut h, "<Home>"), 32);
    assert_eq!(at(&mut h, "<Home>"), 2);
    assert_eq!(at(&mut h, "<Home>"), 0);
    assert_eq!(at(&mut h, "<Home>"), 2);
    // Typed after End: on the end of the row's last word.
    h.keys("<End>x");
    assert!(
        h.text().starts_with("  aaaa bbbb ccccx dddd"),
        "{}",
        h.text()
    );
    // Shift+End selects to the same place.
    h.keys("<C-Home><Down><S-End>^C<End><End>^V");
    assert!(h.text().contains("hhhhdddd eeee ffff\n"), "{}", h.text());
    // A line that doesn't wrap is as before.
    assert_eq!(at(&mut h, "<C-End><Up><End>"), h.text().len() - 1);
}

/// `F3` searches again forward and `F2` back (the user's, 2026-12-30); the
/// Find menu's `a` the way the last search went.
#[test]
fn f3_and_f2_search_again_forward_and_back() {
    let mut h = open("a.txt", "one x two x three x four\n");
    h.keys("^Fx<Esc><F3>");
    assert_eq!(h.editor.cursor_position(), 11);
    h.keys("<End>^Rx<Esc>");
    assert_eq!(h.editor.cursor_position(), 19);
    h.keys("<F2>");
    assert_eq!(h.editor.cursor_position(), 11);
    h.keys("<F3>");
    assert_eq!(h.editor.cursor_position(), 19);
    h.keys("<F3>");
    assert_eq!(h.message(), "Can't find it!");
    h.keys("<F2><A-z>efa");
    assert_eq!(h.editor.cursor_position(), 5);
    h.keys("<A-z>eff");
    assert_eq!(h.editor.cursor_position(), 11);
}

/// New: ^C cancels a prompt, as Esc does; in the original it typed itself.
#[test]
fn ctrl_c_cancels_a_prompt() {
    let mut h = Harness::new(80, 10, "one\n");
    h.keys("^Gab^C");
    assert_eq!(h.message(), "Aborted.");
    assert_eq!(h.text(), "one\n");
}

/// New: `^]` in `default` goes from a bracket to its match and back, passing
/// over brackets in strings and comments; from inside brackets, to the one
/// that closes them; `Alt+Z e s ]` selects the same way.
/// A macro run is one undo step, and undoing it puts back the selection as
/// it was when it began: none, if the macro made the ones it deleted.
#[test]
fn undoing_a_macro_selects_what_was_selected_before_it() {
    let mut h = open("a.txt", "aa X1 bb\ncc X2 dd\nee X3 ff\n");
    let source = zilch_core::md_bindings::built_in("default").unwrap();
    h.editor.load_markdown_bindings("default", source);
    h.keys("<A-z>x[^FX<Esc><S-Right><Backspace><A-z>x]");
    assert_eq!(h.text(), "aa  bb\ncc X2 dd\nee X3 ff\n");
    h.keys("<A-2><F4>");
    assert_eq!(h.text(), "aa  bb\ncc  dd\nee  ff\n");
    h.keys("^Z");
    assert_eq!(h.text(), "aa  bb\ncc X2 dd\nee X3 ff\n");
    assert_eq!(selected(&h), "");
    // One that deletes the selection it started with selects it again.
    h.keys("<C-Home><S-Right><A-z>x[<Backspace><A-z>x]");
    assert_eq!(h.text(), "a  bb\ncc X2 dd\nee X3 ff\n");
    h.keys("^Z<C-Home><S-Right><S-Right><F4>");
    assert_eq!(h.text(), "  bb\ncc X2 dd\nee X3 ff\n");
    h.keys("^Z");
    assert_eq!(selected(&h), "aa");
}

/// New: Alt+{ and Alt+} go out to the brackets around the cursor, further
/// each time, passing over strings and comments; from the other kind of
/// bracket they select to its match (the user's, 2026-12-30).
#[test]
fn the_brackets_around() {
    let code = "fn f() {\n    let s = \"}\"; // {\n    g(a[1]);\n}\nx\n";
    let mut h = open("a.rs", code);
    let at = |h: &Harness| h.editor.cursor_position();
    let open_brace = code.find('{').unwrap();
    let close_brace = code.rfind('}').unwrap();
    let one = code.find("1]").unwrap();
    go(&mut h, one);
    h.keys("<A-{>");
    assert_eq!(at(&h), one - 1);
    h.keys("<A-{>");
    assert_eq!(at(&h), code.find("(a").unwrap());
    h.keys("<A-{>");
    assert_eq!(at(&h), open_brace);
    h.keys("<A-{>");
    assert_eq!(h.message(), "Not inside brackets.");
    // Alt+} goes just past the closing bracket, outside it as Alt+{ is.
    go(&mut h, one);
    h.keys("<A-}>");
    assert_eq!(at(&h), one + 2);
    h.keys("<A-}>");
    assert_eq!(at(&h), one + 3);
    h.keys("<A-}>");
    assert_eq!(at(&h), close_brace + 1);
    h.keys("<A-}>");
    assert_eq!(h.message(), "Not inside brackets.");
    // A count goes that many out; so does the Move menu.
    go(&mut h, one);
    h.keys("<Esc>3<A-{><Esc>");
    assert_eq!(at(&h), open_brace);
    go(&mut h, one);
    h.keys("<A-z>em}<A-z>em}");
    assert_eq!(at(&h), one + 3);
    // From on a closing bracket, just past it.
    go(&mut h, one + 1);
    h.keys("<A-}>");
    assert_eq!(at(&h), one + 2);
    go(&mut h, code.find('x').unwrap());
    h.keys("<A-}>");
    assert_eq!(h.message(), "Not inside brackets.");

    // From the other kind of bracket, on the side it goes (on an opening
    // one, just past a closing one), it selects, both brackets included,
    // the cursor at the end it went to; the other key goes to the other end.
    let paren = code.find("(a").unwrap();
    go(&mut h, paren);
    h.keys("<A-}>");
    assert_eq!(selected(&h), "(a[1])");
    assert_eq!(at(&h), paren + 6);
    h.keys("<A-{>");
    assert_eq!(selected(&h), "(a[1])");
    assert_eq!(at(&h), paren);
    h.keys("<A-}>");
    assert_eq!(at(&h), paren + 6);
    h.keys("<Left>");
    go(&mut h, paren + 6);
    h.keys("<A-{>");
    assert_eq!(selected(&h), "(a[1])");
    assert_eq!(at(&h), paren);
    // Alt+{ then Alt+}: the brackets around, selected.
    h.keys("<Left>");
    go(&mut h, one);
    h.keys("<A-{><A-}>");
    assert_eq!(selected(&h), "[1]");
    // Again, toward the cursor's end, it widens: the whole lines, then the
    // brackets around, and so on.
    h.keys("<A-}>");
    assert_eq!(selected(&h), "    g(a[1]);");
    assert_eq!(at(&h), code.find("}\nx").unwrap());
    h.keys("<A-}>");
    let body = &code[open_brace..=close_brace];
    assert_eq!(selected(&h), body.replace('\n', ""));
    assert_eq!(at(&h), close_brace + 1);
    h.keys("<A-}>");
    assert_eq!(selected(&h), code[..close_brace + 1].replace('\n', ""));
    h.keys("<A-}>");
    assert_eq!(h.message(), "Not inside brackets.");
    // Any selection widens to the brackets around it.
    h.keys("<Left>");
    go(&mut h, one - 1);
    h.keys("<S-Right><S-Right><A-}>");
    assert_eq!(selected(&h), "[1]");
    assert_eq!(at(&h), one + 2);
    h.keys("<A-}>");
    assert_eq!(selected(&h), "    g(a[1]);");

    // In a comment, its own brackets match.
    let code = "x(1); // (a (b) c)\n";
    let mut h = open("c.rs", code);
    go(&mut h, code.find("(a").unwrap());
    h.keys("<A-}>");
    assert_eq!(selected(&h), "(a (b) c)");

    // Over more lines than are looked at together, both ways.
    let body = "    x(y);\n".repeat(700);
    let long = format!("{{\n{body}}}\n");
    let mut h = open("b.rs", &long);
    h.keys("^G350^M");
    h.keys("<A-}>");
    assert_eq!(at(&h), long.len() - 1);
    h.keys("^G350^M");
    h.keys("<A-{>");
    assert_eq!(at(&h), 0);
}

/// A language's own pairs (`%brackets`).
#[test]
fn a_language_names_its_brackets() {
    let mut h = Harness::empty(60, 12);
    let source = zilch_core::md_bindings::built_in("default").expect("default");
    h.editor.load_markdown_bindings("default", source);
    h.editor
        .load_mapping("x.map", "%language Angles\n%extensions txt\n%brackets <>\n");
    assert!(
        h.editor.mapping_warnings().is_empty(),
        "{:?}",
        h.editor.mapping_warnings()
    );
    h.files.insert("a.txt".into(), b"<a (b> c)\n".to_vec());
    h.open("a.txt");
    h.keys("<Esc>");
    go(&mut h, 3);
    h.keys("<A-}>");
    assert_eq!(h.editor.cursor_position(), 6);
    go(&mut h, 7);
    h.keys("<A-{>");
    assert_eq!(h.message(), "Not inside brackets.");
}

/// Widening a block takes its whole lines first: a function with its
/// signature, an if with its else.
#[test]
fn widening_brackets_takes_whole_lines() {
    let f = "fn f(\n    a: u8,\n) -> u8 {\n    if a > 1 {\n        2\n    } else {\n        3\n    }\n}\n";
    let code = format!("// one\n{f}x\n");
    let mut h = open("a.rs", &code);
    h.editor.handle_resize(60, 30);
    let at = |h: &Harness| h.editor.cursor_position();
    // (What's selected, without the line breaks between rows.)
    let flat = |s: &str| s.replace('\n', "");
    let block = code.find("{\n    if").unwrap();
    // Inside the function's braces, not in the if.
    go(&mut h, code.find("    if").unwrap());
    h.keys("<A-}>");
    assert_eq!(at(&h), code.find("}\nx").unwrap() + 1);
    h.keys("<A-{>");
    assert!(selected(&h).starts_with("{    if"), "{}", selected(&h));
    assert_eq!(at(&h), block);
    h.keys("<A-{>");
    assert_eq!(selected(&h), flat(f));
    assert_eq!(at(&h), code.find(f).unwrap());
    h.keys("<A-}>");
    assert_eq!(selected(&h), flat(f));
    assert_eq!(at(&h), code.find(f).unwrap() + f.len());
    // From the else's closing brace: the if comes too, then the function's
    // braces, then its lines.
    h.keys("<Left>");
    go(&mut h, code.find("    }\n}").unwrap() + 5);
    h.keys("<A-{>");
    assert_eq!(selected(&h), "{        3    }");
    h.keys("<A-{>");
    let lines = "    if a > 1 {\n        2\n    } else {\n        3\n    }\n";
    assert_eq!(selected(&h), flat(lines));
    assert_eq!(at(&h), code.find(lines).unwrap());
    h.keys("<A-{>");
    assert!(selected(&h).starts_with("{    if"), "{}", selected(&h));
    assert_eq!(at(&h), block);
    h.keys("<A-{>");
    assert_eq!(selected(&h), flat(f));
}

/// New, in `default`: Return goes a step deeper after an opener, and between
/// a pair puts the closer on a line of its own; a closer typed first on its
/// line goes under the line that opened it; Tab goes to where the line
/// should start.
#[test]
fn indenting_as_code_is_typed() {
    let mut h = open("a.rs", "");
    h.keys("fn f() {^Mlet a = [^M1,^M]");
    assert_eq!(h.text(), "fn f() {\n    let a = [\n        1,\n    ]");
    h.keys(";^M}");
    assert_eq!(h.text(), "fn f() {\n    let a = [\n        1,\n    ];\n}");
    // Between a pair.
    let mut h = open("a.rs", "fn f() {}\n");
    h.keys("<End><Left>^Mx");
    assert_eq!(h.text(), "fn f() {\n    x\n}\n");
    // One not first on its line stays where it's typed.
    let mut h = open("a.rs", "fn f() {\n        x\n");
    h.keys("<C-Home><Down><End> }");
    assert_eq!(h.text(), "fn f() {\n        x }\n");
    // Tab before the text goes to where it should start, then by steps.
    let mut h = open("a.rs", "fn f() {\n    x;\n\ny;\n}\n");
    h.keys("<C-Home><Down><Down><Tab>");
    assert_eq!(h.text(), "fn f() {\n    x;\n    \ny;\n}\n");
    h.keys("<Tab>");
    assert_eq!(h.text(), "fn f() {\n    x;\n        \ny;\n}\n");
    h.keys("<Down><Home><Tab>");
    assert_eq!(h.text(), "fn f() {\n    x;\n        \n    y;\n}\n");
    assert_eq!(h.cursor(), (4, 3));
    // Python: deeper after a colon, and Shift+Tab back out for the else.
    let mut h = open("a.py", "");
    h.keys("if a:^Mb()^M<S-Tab>else:^Mc()");
    assert_eq!(h.text(), "if a:\n    b()\nelse:\n    c()");
    // Not in a comment or a string, but after one that follows.
    let mut h = open("a.py", "");
    h.keys("# Steps:^Mx = \"a:\"^Mif a:  # why: so^Mb");
    assert_eq!(h.text(), "# Steps:\nx = \"a:\"\nif a:  # why: so\n    b");
    let mut h = open("a.rs", "// if x {\n\n");
    h.keys("<C-Home><End>^Mf() { // start^Mx");
    assert_eq!(h.text(), "// if x {\nf() { // start\n    x\n\n");
    let mut h = open("a.rs", "    // if x {\n\n");
    h.keys("<C-Home><Down><Tab>");
    assert_eq!(h.text(), "    // if x {\n    \n");
    // Bash: after then; text has none.
    let mut h = open("a.sh", "");
    h.keys("if a; then^Mb");
    assert_eq!(h.text(), "if a; then\n  b");
    let mut h = open("a.txt", "");
    h.keys("a {^Mb");
    assert_eq!(h.text(), "a {\nb");
}

/// Alt+Page Up and Down go through the pages too, for terminals that send
/// nothing for Alt++ and Alt+-: Up to the next, as a stack of pages (the
/// user's, 2026-12-29). Alt+_ no longer goes back.
#[test]
fn alt_page_up_and_down_go_through_pages() {
    let mut h = open("a.txt", "apple\n");
    // Pages 0, 1 and 2, on 2.
    h.keys("<A-#>1^M<A-#>2^M");
    let first = h.message();
    h.keys("<A-PageDown>");
    assert_eq!(h.message(), "Page 1", "after {first:?}");
    h.keys("<A-PageUp>");
    assert_eq!(h.message(), "Page 2");
    h.keys("<A-_>");
    assert_eq!(h.message(), "Alt+_ isn't bound to anything.");
}

/// New: in a file whose lines don't wrap, Ctrl+Alt+Left and Right, the
/// sideways wheel and taps on a `$` scroll every line, the cursor coming
/// along; moving or typing past the edge slides only the cursor's line.
#[test]
fn scrolling_sideways() {
    // Each column says where it is: "0000000000111111111122...".
    let line: String = (0..150)
        .map(|c| char::from(b'0' + (c / 10 % 10) as u8))
        .collect();
    let line = |i: usize| format!("{i}{}", &line[1..]);
    let text: String = (0..5).map(|i| line(i) + "\n").collect();
    let mut h = Harness::empty(40, 10);
    let source = zilch_core::md_bindings::built_in("default").unwrap();
    h.editor.load_markdown_bindings("default", source);
    h.files.insert("a.rs".into(), text.into_bytes());
    h.open("a.rs");
    // From column `skip`: a `$`, 38 columns, a `$`.
    let shown = |i: usize, skip: usize| match skip {
        0 => format!("{}$", &line(i)[..39]),
        _ => format!("${}$", &line(i)[skip + 1..skip + 39]),
    };
    // The cursor comes along, to the first column shown, so its line goes
    // with the others.
    h.keys("<C-A-Right>");
    assert_eq!(h.rows()[0], shown(0, 38));
    assert_eq!(h.rows()[1], shown(1, 38));
    assert_eq!(h.cursor(), (1, 0));
    // Moving along a line past the edge slides only it.
    h.keys("<End>");
    assert_ne!(h.rows()[0], shown(0, 38));
    assert_eq!(h.rows()[1], shown(1, 38));
    h.keys("<Home>");
    assert_eq!(h.rows()[0], shown(0, 0));
    assert_eq!(h.rows()[1], shown(1, 38));
    // Scrolling puts it back with the others, the cursor at the last
    // column shown.
    h.keys("<C-A-Right>");
    assert_eq!(h.rows()[0], shown(0, 76));
    assert_eq!(h.cursor(), (1, 0));
    h.keys("<C-A-Left>");
    assert_eq!(h.rows()[0], shown(0, 38));
    assert_eq!(h.cursor(), (38, 0));
    // No further than the longest line needs: its last 19 columns.
    for _ in 0..3 {
        h.keys("<C-A-Right>");
    }
    assert_eq!(h.rows()[2], format!("${}", &line(2)[132..]));
    h.keys("<C-A-Right>");
    assert_eq!(h.message(), "", "only the bell, at the end");
    for _ in 0..4 {
        h.keys("<C-A-Left>");
    }
    assert_eq!(h.rows()[2], shown(2, 0));
    // The sideways wheel, a few columns.
    h.keys("<Home>");
    h.mouse(zilch_core::MouseKind::ScrollRight, 2, 5);
    assert_eq!(h.rows()[2], shown(2, 8));
    assert_eq!(h.rows()[0], shown(0, 8));
    // A tap on a `$` scrolls a screen that way.
    h.click(2, 39);
    assert_eq!(h.rows()[2], shown(2, 46));
    h.click(3, 0);
    assert_eq!(h.rows()[2], shown(2, 8));
    // A double tap goes all the way.
    h.tick(5000);
    h.click(2, 39);
    h.click(2, 39);
    assert_eq!(h.rows()[2], format!("${}", &line(2)[132..]));
    h.tick(10000);
    h.click(2, 0);
    h.click(2, 0);
    assert_eq!(h.rows()[2], shown(2, 0));
    h.mouse(zilch_core::MouseKind::ScrollRight, 2, 5);
    // A session keeps it.
    let session = h.editor.session().unwrap();
    let mut n = Harness::empty(40, 10);
    let source = zilch_core::md_bindings::built_in("default").unwrap();
    n.editor.load_markdown_bindings("default", source);
    n.files = h.files.clone();
    n.editor.restore_session(&session, false);
    n.service();
    assert_eq!(n.rows()[2], shown(2, 8));
    // Where lines wrap there's nothing to the side.
    let mut h = open("a.txt", "a\n");
    h.keys("<C-A-Right>");
    assert_eq!(h.message(), "Lines wrap here: there's nothing to the side.");
}

/// Goes to `pos` by keys.
fn go(h: &mut Harness, pos: usize) {
    h.keys("<C-Home>");
    h.keys(&"<Right>".repeat(pos));
    assert_eq!(h.editor.cursor_position(), pos);
}

/// New: going into a window that's showing a selection puts the marks on
/// it, so once it's gone they still hold what was in front of you; but not
/// a search's match. (While a selection shows, the region keys act on it.)
#[test]
fn the_marks_follow_the_current_window_s_selection() {
    let start = || {
        let mut h = Harness::empty(60, 20);
        h.files
            .insert("a.txt".into(), b"one two\nthree\nfour five\n".to_vec());
        h.open("a.txt");
        h
    };
    // "one" in the top window, "four" in the one below, then back up, and
    // the selection ended: the marks are on "one", which cutting between
    // the marks takes.
    let mut h = start();
    h.keys("<S-Right><S-Right><S-Right>wh<Down><Down><S-Right><S-Right><S-Right><S-Right>");
    h.keys("<A-z>wp<Down><A-z>bkm^X");
    assert_eq!(h.text(), " two\nthree\nfour five\n");
    // A match leaves them where they were: none here.
    let mut h = start();
    h.keys("^Ftwo<Esc>wh<A-z>wp<Down><A-z>bkm");
    assert_eq!(h.message(), "Both marks must be set!");
    assert_eq!(h.text(), "one two\nthree\nfour five\n");
    // Going back by a click, which ends the selection there: as going in,
    // then the click. Select between the marks brings it back.
    let mut h = start();
    h.keys("<S-Right><S-Right><S-Right><A-z>wh");
    h.keys("<Down><Down><S-Right><S-Right><S-Right><S-Right>");
    h.click(1, 2);
    assert_eq!(h.cursor(), (2, 1));
    h.keys("<A-z>bkm");
    let row = &h.editor.render().rows[0];
    let on = row
        .spans
        .iter()
        .find(|s| s.style == zilch_core::Style::Selected);
    assert_eq!(on.map(|s| s.text.as_str()), Some("one"), "{}", h.screen());
}

/// New: a selection of more than one line, when a search or replace asks
/// what to look for, is where it looks, shown faintly, until the cursor
/// leaves it; one of a single line is still what to look for.
#[test]
fn a_selection_of_several_lines_is_where_searches_look() {
    let text = "x1 a\nx2 b\nx3 c\nx4 d\n";
    let start = || {
        let mut h = Harness::empty(90, 12);
        let source = zilch_core::md_bindings::built_in("default").unwrap();
        h.editor.load_markdown_bindings("default", source);
        h.files.insert("a.txt".into(), text.as_bytes().to_vec());
        h.open("a.txt");
        h
    };
    let scoped = |h: &Harness, row: usize| {
        let r = &h.editor.render().rows[row];
        r.spans
            .iter()
            .any(|s| matches!(s.style, zilch_core::Style::SearchScope(_)))
    };
    // Lines 2 and 3 selected: the first x in them, then the next, then
    // no more there.
    let mut h = start();
    h.keys("<Down><S-Down><S-Down>^F");
    // The find box opens looking there, its `Sel` on, drawn as where.
    let selected = |h: &Harness| {
        let r = &h.editor.render().rows[1];
        r.spans
            .iter()
            .any(|s| s.style == zilch_core::Style::Selected)
    };
    assert!(scoped(&h, 1) && !selected(&h));
    let top = |h: &Harness| h.screen().lines().next().unwrap_or("").to_string();
    h.keys("x");
    assert!(top(&h).contains("1 of 2"), "{}", top(&h));
    h.keys("<Esc>");
    assert_eq!(h.cursor(), (1, 1));
    assert!(scoped(&h, 2) && !scoped(&h, 0) && !scoped(&h, 3));
    h.keys("<F3>");
    assert_eq!(h.cursor(), (1, 2));
    h.keys("<F3>");
    assert_eq!(h.message(), "Can't find it in the selection.");
    // Still in it, the box is too, starting from the match selected (from
    // its top until 2026-12-27, when a macro run again found the same one).
    h.keys("^F");
    assert!(top(&h).contains(" x ") && top(&h).contains("2 of 2"));
    h.keys("<Esc>");
    assert_eq!(h.cursor(), (1, 2));
    // Backward, from its bottom.
    h.keys("<C-Home><Down><S-Down><S-Down>^Rx<Esc>");
    assert_eq!(h.cursor(), (1, 2));
    // Leaving it ends it: the whole file again.
    h.keys("<C-Home>");
    assert!(!scoped(&h, 1));
    h.keys("^Fx<Esc><F3><F3><F3>");
    assert_eq!(h.cursor(), (1, 3));
    // Replacing all, only there: the box's replace row.
    let mut h = start();
    h.keys("<Down><S-Down><S-Down>^Fx<Tab>y<A-Enter>");
    assert_eq!(h.text(), "x1 a\ny2 b\ny3 c\nx4 d\n");
    assert_eq!(h.message(), "Replaced 2 of 2.");
    // All of it, from its middle, round past its end.
    let mut h = start();
    h.keys("<Down><S-Down><S-Down>^Fc<Esc>");
    assert_eq!(h.cursor(), (4, 2));
    h.keys("^Fx<Tab>y<A-Enter>");
    assert_eq!(h.text(), "x1 a\ny2 b\ny3 c\nx4 d\n");
    // Closed finding nothing, it's still where it looks (selected again
    // until 2026-12-27).
    let mut h = start();
    h.keys("<Down><S-Down><S-Down>^F<Esc>");
    assert!(!selected(&h) && scoped(&h, 1));
    // One line selected is what to look for, as before.
    let mut h = start();
    h.keys("<Down><Right><S-Right><S-Right>^F");
    let top = h.screen().lines().next().unwrap_or("").to_string();
    // The box is 58 wide, from column 32.
    assert_eq!(&top[32..35], " 2 ", "{top}");
}

/// `^K` and `^U` delete to the line's end and back to its start, keeping
/// nothing to put back (`default` has no key for it); undo brings either back.
#[test]
fn ctrl_k_and_ctrl_u_delete_the_line_s_ends() {
    let mut h = open("a.txt", "one two three\nfour\n");
    h.keys("<Right><Right><Right><Right>^K");
    assert_eq!(h.text(), "one \nfour\n");
    h.keys("<Down><End>^U");
    assert_eq!(h.text(), "one \n\n");
    assert_eq!(h.editor.buffer_text("kill"), None);
    h.keys("^Z^Z");
    assert_eq!(h.text(), "one two three\nfour\n");
}

/// What's on the message line, a question and its answer.
fn asked(h: &Harness) -> String {
    h.rows().last().unwrap().trim_end().to_string()
}

/// An answer is edited with the text's keys: Shift selects, typing
/// replaces what's selected, `^A` `^X` `^V` cut it all and put it back,
/// `^D` deletes it all, `^K` and `^U` to its end and back to its start.
#[test]
fn an_answer_takes_the_text_s_keys() {
    let mut h = open("a.txt", "one\n");
    h.keys("^G12345<Home><S-Right><S-Right>");
    assert_eq!(selected(&h), "12");
    h.keys("9");
    assert_eq!(asked(&h), "Line number? 9345");
    assert_eq!(selected(&h), "");
    h.keys("^A");
    assert_eq!(selected(&h), "9345");
    h.keys("^X");
    assert_eq!(asked(&h), "Line number?");
    h.keys("^V^V");
    assert_eq!(asked(&h), "Line number? 93459345");
    h.keys("^D");
    assert_eq!(asked(&h), "Line number?");
    // Undo brings it back, as the prompt's own undo did.
    h.keys("^Z");
    assert_eq!(asked(&h), "Line number? 93459345");
    h.keys("<Home><C-Right>^K");
    assert_eq!(asked(&h), "Line number? 93459345");
    h.keys("<Home><Right><Right>^K");
    assert_eq!(asked(&h), "Line number? 93");
    h.keys("<Left>^U");
    assert_eq!(asked(&h), "Line number? 3");
    // The text wasn't touched, nor its cursor.
    assert_eq!(h.text(), "one\n");
    h.keys("<Esc>");
    assert_eq!(h.cursor(), (0, 0));
}

/// `^C` copies what's selected in the answer, or with nothing selected
/// cancels the question; a control key with no binding here rings the
/// bell and types nothing.
#[test]
fn ctrl_c_copies_in_an_answer_or_cancels() {
    let mut h = open("a.txt", "one\n");
    h.keys("^G12<S-Left>^C");
    assert_eq!(asked(&h), "Line number? 12");
    assert_eq!(selected(&h), "2");
    let bells = h.bells;
    h.keys("<End>^B^E");
    assert_eq!(h.bells, bells + 2);
    assert_eq!(asked(&h), "Line number? 12");
    h.keys("^V");
    assert_eq!(asked(&h), "Line number? 122");
    h.keys("^C");
    assert_eq!(asked(&h), "Aborted.");
    assert_eq!(h.editor.buffer_text("Save").as_deref(), Some("2"));
}

/// A question asked in readonly mode has an answer that can be edited.
#[test]
fn an_answer_is_edited_in_readonly_mode_too() {
    let mut h = open("a.txt", "one\ntwo\n");
    h.keys("<A-z>br^G23<Backspace><S-Home>");
    assert_eq!(asked(&h), "Line number? 2");
    assert_eq!(selected(&h), "2");
    h.keys("<Enter>");
    assert_eq!(h.cursor(), (0, 1));
}

/// A click in the text cancels a question, then puts the cursor there.
#[test]
fn a_click_in_the_text_cancels_a_question() {
    let mut h = open("a.txt", "one\ntwo\n");
    h.keys("^G2");
    h.click(1, 2);
    assert_eq!(asked(&h), "");
    assert_eq!(h.cursor(), (2, 1));
    h.keys("X");
    assert_eq!(h.text(), "one\ntwXo\n");
}

/// The find box's fields take the text's keys too: what's selected in
/// one shows, and typing replaces it.
#[test]
fn the_find_box_s_fields_take_the_text_s_keys() {
    let mut h = open("a.txt", "one two\n");
    h.keys("^Ftwo<S-Left><S-Left>");
    let frame = h.editor.render();
    let spans = &frame.rows[0].spans;
    assert!(
        spans
            .iter()
            .any(|s| s.style == Style::Selected && s.text == "wo")
    );
    h.keys("ne");
    assert!(h.rows()[0].contains("tne"), "{}", h.rows()[0]);
}

/// In an answer, a click puts the cursor there and a drag selects, past
/// its end to the end; the question stays.
#[test]
fn a_click_or_drag_in_an_answer() {
    use zilch_core::MouseKind::{Drag, Press, Release};
    let mut h = open("a.txt", "one\n");
    h.keys("^G12345");
    // "Line number? " is 13 columns: 1 is at 13.
    let row = 11;
    h.click(row, 15);
    h.keys("x");
    assert_eq!(asked(&h), "Line number? 12x345");
    h.mouse(Press, row, 13);
    h.mouse(Drag, row, 15);
    h.mouse(Release, row, 16);
    assert_eq!(selected(&h), "12x");
    h.keys("9");
    assert_eq!(asked(&h), "Line number? 9345");
    // From inside it past its end; in the question's words, its start.
    h.mouse(Press, row, 15);
    h.mouse(Drag, row, 40);
    h.mouse(Release, row, 40);
    assert_eq!(selected(&h), "45");
    h.click(row, 3);
    h.keys("7");
    assert_eq!(asked(&h), "Line number? 79345");
}

/// An answer too long for the screen shows its end after a `…`: a click
/// goes to the character under it.
#[test]
fn a_click_in_a_long_answer() {
    let mut h = open("a.txt", "one\n");
    let digits: String = (0..70).map(|i| char::from(b'0' + (i % 10) as u8)).collect();
    h.keys(&format!("^G{digits}"));
    let shown = asked(&h);
    assert!(shown.starts_with('…'), "{shown}");
    let under: char = shown.chars().nth(5).unwrap();
    h.click(11, 5);
    h.keys("X");
    let now = asked(&h);
    let x = now.find('X').unwrap();
    assert_eq!(now[x + 1..].chars().next(), Some(under), "{now}");
}

/// A question's cursor is a bar, as the text's is; the original's
/// stayed the terminal's own.
#[test]
fn a_question_has_the_bar_cursor() {
    let mut h = open("a.txt", "one\n");
    h.keys("<A-z>br");
    assert_eq!(h.editor.cursor_shape(), CursorShape::Default);
    h.keys("^G");
    assert_eq!(h.editor.cursor_shape(), CursorShape::BlinkingBar);
    let mut h = Harness::new(40, 8, "one\n");
    h.keys("/");
    assert_eq!(h.editor.cursor_shape(), CursorShape::Default);
}

/// `\` then octal digits types the character they make: the `\` and the
/// digits show as they're typed, until another key ends the number and
/// the character goes in; `\\` types a `\`.
#[test]
fn a_character_by_its_code_shows_its_digits_as_typed() {
    let mut h = open("a.txt", "one\n");
    h.keys(r"^Gx\\");
    assert_eq!(asked(&h), r"Line number? x\");
    h.keys("1");
    assert_eq!(asked(&h), r"Line number? x\1");
    h.keys("01");
    assert_eq!(asked(&h), r"Line number? x\101");
    h.keys("<Left>");
    assert_eq!(asked(&h), "Line number? xA");
    assert_eq!(h.cursor().0, 14);
    h.keys(r"\\007y");
    assert_eq!(asked(&h), "Line number? x^GyA");
    h.keys(r"<End>\\\\");
    assert_eq!(asked(&h), r"Line number? x^GyA\");
    h.keys("^Z");
    assert_eq!(asked(&h), "Line number? x^GyA");
}

/// In `default`, `\@` at a question is where a macro has you type the answer,
/// shown as `<prompt>`; `\0` types the character `^@`, and `^@` itself
/// isn't bound.
#[test]
fn backslash_at_has_you_type_the_answer() {
    let new = zilch_core::md_bindings::built_in("default").expect("default");
    let written =
        format!("{new}\n%mode control insert\n| {{{{macro <F9> = ^G\\\\@<Enter>}}}} | Go. |\n");
    let mut h = open("a.txt", "one\ntwo\nthree\n");
    h.editor.load_markdown_bindings("written", &written);
    assert_eq!(h.editor.binding_warnings(), [] as [&str; 0]);
    h.keys(r"^G\\@");
    assert_eq!(asked(&h), "Line number? <prompt>");
    h.keys(r"<Esc>^G\\0");
    assert_eq!(asked(&h), r"Line number? \0");
    // ^@ ends the number, and isn't bound.
    let bells = h.bells;
    h.keys("^@");
    assert_eq!(
        (asked(&h).as_str(), h.bells),
        ("Line number? ^@", bells + 1)
    );
    h.keys("<Esc><F9>");
    assert_eq!(asked(&h), "Line number?");
    h.keys("3<Enter>");
    assert_eq!(h.cursor(), (0, 2));
}

/// `\n` types a line break at a question and `\t` a tab; `^J` isn't bound.
#[test]
fn backslash_n_and_t_at_a_question() {
    let mut h = open("a.txt", "one\n");
    h.keys(r"^Ga\\nb\\tc");
    assert_eq!(asked(&h), "Line number? a<newline>b^Ic");
    let bells = h.bells;
    h.keys("^J");
    assert_eq!(h.bells, bells + 1);
}

/// Alt+H and Alt+E go to the top and the very end of the file, as Ctrl+Home
/// and Ctrl+End do, where those don't arrive (macOS's Terminal): in control,
/// insert and readonly modes.
#[test]
fn alt_h_and_alt_e_go_to_the_file_s_ends() {
    let text = "one\ntwo\nthree\n";
    for mode in ["", "i", "br"] {
        let mut h = Harness::new(40, 10, text);
        h.keys(mode);
        h.keys("<Down><Right><A-e>");
        assert_eq!(h.editor.cursor_position(), text.len(), "{mode}");
        h.keys("<A-h>");
        assert_eq!(h.editor.cursor_position(), 0, "{mode}");
        assert_eq!(h.text(), text, "{mode}");
    }
}

/// New: `\0` and octal digits type a character by its code, in the text as
/// at a prompt, ended by the next key, which does its own job; `\?` has a
/// menu of characters, where typing words finds those whose names start
/// with them, and Enter types the one selected, where `\?` was, a macro
/// remembering it (the user's, 2027-01-01).
#[test]
fn characters_by_their_code_and_from_a_menu() {
    let mut h = Harness::new(80, 24, "one\n");
    h.keys("`\\\\0351");
    assert_eq!(h.message(), "\\0351");
    h.keys("x");
    assert_eq!(h.text(), "éxone\n");
    // The menu: words start words of the names.
    h.keys("\\\\?");
    assert!(h.screen().contains("─ Character "), "{}", h.screen());
    assert!(h.screen().contains("é  e acute  \\0351"), "{}", h.screen());
    h.keys("e acu");
    assert!(h.screen().contains("─ Character: e acu "), "{}", h.screen());
    assert!(!h.screen().contains("a acute"), "{}", h.screen());
    h.keys("<Backspace><Backspace><Backspace>circ<Down>\r");
    assert_eq!(h.text(), "éxÊone\n", "{}", h.screen());
    // Esc types none.
    h.keys("\\\\?arrow<Esc>");
    assert_eq!(h.text(), "éxÊone\n");
    assert!(!h.screen().contains("─ Character"), "{}", h.screen());
    // At a prompt, in the field.
    h.keys("^Fone<Tab>\\\\?right arrow\r");
    assert!(h.rows()[1].contains('→'), "{}", h.screen());
    h.keys("<Enter><Esc>");
    assert_eq!(h.text(), "éxÊ→\n");
    // Remembered in a macro as the character.
    h.keys("<A-z>x[\\\\?euro\r<A-z>x]");
    assert_eq!(h.text(), "éxÊ→€\n");
    h.keys("<F4>");
    assert_eq!(h.text(), "éxÊ→€€\n");
    // The user's, from the config folder: renamed, and added.
    h.editor.load_characters(
        "characters.md",
        "| € | euro money |\n| ŵ | w circumflex welsh |\n",
    );
    h.keys("\\\\?money\r\\\\?welsh\r");
    assert_eq!(h.text(), "éxÊ→€€€ŵ\n");
    h.editor.load_characters("none.md", "nothing\n");
    let warned = h.editor.mapping_warnings();
    assert!(
        warned
            .iter()
            .any(|w| w.starts_with("none.md: no characters")),
        "{warned:?}"
    );
}
