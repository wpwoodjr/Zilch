//! The editing map (map 7) and the `new` bindings, which are to be the next
//! default: typing goes in the text, commands are on Ctrl, Alt and the rest.

mod harness;

use harness::{Harness, numbered_lines};
use zilch_core::{CursorShape, Style};

fn open(path: &str, text: &str) -> Harness {
    let mut h = Harness::empty(60, 12);
    let source = zilch_core::md_bindings::built_in("new").expect("new");
    h.editor.load_markdown_bindings("new", source);
    assert_eq!(h.editor.binding_warnings(), [] as [&str; 0]);
    h.files.insert(path.into(), text.as_bytes().to_vec());
    h.open(path);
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
fn typing_goes_in_the_text_from_the_start() {
    let mut h = open("a.txt", "one\ntwo\n");
    assert_eq!(h.editor.cursor_shape(), CursorShape::BlinkingBar);
    h.keys("wv 5\\\\/`~é^M");
    assert_eq!(h.text(), "wv 5\\/`~é\none\ntwo\n");
    // No indicator, and the rest of the line stays where it is.
    assert!(!h.screen().contains("<I>"), "{}", h.screen());
    h.keys("X");
    assert_eq!(h.rows()[1].trim_end(), "Xone");
    // A run of typing, from the Return that began it, is one undo step.
    h.keys("^Z^Z");
    assert_eq!(h.text(), "one\ntwo\n");
    h.keys("^Y");
    assert_eq!(h.text(), "wv 5\\/`~éone\ntwo\n");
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

/// `Alt+<` and `Alt+>` go back and forward by procedures or headings, where
/// the original had `f` and `v`.
#[test]
fn alt_with_the_angle_brackets_goes_by_headings() {
    let mut h = open("a.md", "# One\n\ntext\n\n# Two\n\nmore\n\n# Three\n");
    for (keys, to) in [("<A->>", 5), ("<A->>", 9), ("<A-<>", 5), ("<A-<>", 1)] {
        h.keys(keys);
        let before = &h.text()[..h.editor.cursor_position()];
        assert_eq!(before.matches('\n').count() + 1, to, "{keys}");
    }
    h.keys("<A-v>");
    assert_eq!(h.message(), "Alt+V isn't bound to anything.");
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
        h.keys(&format!("^Fone two{back}x<Return>"));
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
        h.keys(&format!("<C-A-f>o{down}"));
        assert_eq!(
            h.message(),
            "a.txt is in readonly mode; Ctrl+Alt+F o leaves it."
        );
        assert_eq!(h.text(), "three\ntwo\none\n");
    }
}

/// `Ctrl+Shift+Down` selects to where `Alt+>` goes, scrolling only as far as
/// it must.
#[test]
fn headings_and_paragraphs_are_selected_to() {
    let text = "# One\n\ntext\n\n# Two\n\nmore\n\n# Three\n";
    let mut h = open("a.md", text);
    h.keys("<C-S-Down>");
    assert_eq!(selected(&h), "# Onetext");
    assert_eq!(h.rows()[0], "# One", "not scrolled");
    h.keys("<C-S-Down>");
    assert_eq!(selected(&h), "# Onetext# Twomore");
    h.keys("<C-S-Up>");
    assert_eq!(selected(&h), "# Onetext");
    h.keys("<Delete>");
    assert_eq!(h.text(), "# Two\n\nmore\n\n# Three\n");
    // With a count, and then without selecting, which puts it at the top.
    h.keys("^Z<C-Home><A-2><C-S-Down>");
    assert_eq!(h.rows()[0], "# One");
    h.keys("<C-Home><A->>");
    assert_eq!(h.rows()[0], "# Two");
    // Text goes by paragraphs, and it's only looking, so readonly too.
    let mut h = open("a.txt", "one\ntwo\n\nthree\n");
    h.keys("<C-A-f>o<C-S-Down>");
    assert_eq!(selected(&h), "onetwo");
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
        h.keys("<C-A-z>m[ab<C-A-z>");
        // Or with its menu up, moving in it first.
        if menu {
            h.keys("<Down>");
        }
        h.keys("m]");
        assert_eq!(h.message(), "Keyboard macro defined.");
        h.keys("<A-2><F4>");
        assert_eq!(h.text(), "ababab", "{menu}");
    }
}

#[test]
fn readonly_and_help() {
    let mut h = open("a.txt", "one\ntwo\n");
    h.keys("<C-A-f>o");
    assert!(h.rows().join("\n").contains("<R>"), "{}", h.screen());
    // Only the key for it takes a file out of readonly mode; the typing and
    // editing keys say which it is.
    for key in [
        "<Return>",
        "z",
        "Z",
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
            "a.txt is in readonly mode; Ctrl+Alt+F o leaves it."
        );
        assert!(h.rows().join("\n").contains("<R>"), "{}", h.screen());
    }
    h.paste("x");
    assert_eq!(
        h.message(),
        "a.txt is in readonly mode; Ctrl+Alt+F o leaves it."
    );
    h.keys("<C-A-f>oq");
    assert_eq!(h.text(), "qone\ntwo\n");
    for key in ["<F1>", "<A-?>"] {
        h.keys(key);
        assert!(h.screen().contains("Zilch keys"), "{key}: {}", h.screen());
        // Typing there doesn't close it.
        h.keys("z");
        assert_eq!(
            h.message(),
            "Can't be changed; q, Esc or Return closes help."
        );
        assert!(h.screen().contains("Zilch keys"), "{key}: {}", h.screen());
        h.keys("<Return>");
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
    let prompt = "%mode prompt\n{{exit_prompt_mode <Return>}}\n%mode running\n{{interrupt ^C}}\n";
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
    h.keys("<End><Return>x");
    assert_eq!(h.text(), "    one\n    x\n\ttwo\n");
    // With a tab, as the line has it; from the middle of a line too.
    h.keys("<Down><End><Left><Return>");
    assert_eq!(h.text(), "    one\n    x\n\ttw\n\to\n");
    // Before the text, only the blanks before the cursor; at the start of
    // the line, none.
    let mut h = open("a.txt", "    one\n");
    h.keys("<Right><Right><Return>");
    assert_eq!(h.text(), "  \n    one\n");
    let mut h = open("a.txt", "    one\n");
    h.keys("<Return>");
    assert_eq!(h.text(), "\n    one\n");
    // A line of only blanks is left empty, and the indentation carries on.
    let mut h = open("a.txt", "  one");
    h.keys("<End><A-3><Return>x");
    assert_eq!(h.text(), "  one\n\n\n  x");
    // It and what's typed after it are one undo step.
    h.keys("^Z^Z^Z");
    assert_eq!(h.text(), "  one");
    // It replaces a selection.
    h.keys("<End><S-Left><Return>x");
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
    h.keys("^Pz");
    assert_eq!(
        h.message(),
        "Can't be changed; Return goes to that buffer; q or Esc closes the list."
    );
    h.keys("<Esc>");
    let rows = h.rows();
    h.keys("<C-A-f>pz");
    assert_eq!(
        h.message(),
        "Return goes to this place in the file; q or Esc closes the preview."
    );
    h.keys("<Esc>");
    assert_eq!(h.rows()[..10], rows[..10]);
    // A file stays in readonly mode.
    h.keys("<Esc><C-A-f>o<Esc>z");
    assert_eq!(
        h.message(),
        "a.md is in readonly mode; Ctrl+Alt+F o leaves it."
    );
    assert_eq!(h.text(), "# one\n");
}

/// `^Q` exits from help, the buffer list and previews, rather than closing
/// them, asking about the file as it would from there.
#[test]
fn exit_exits_from_help_lists_and_previews() {
    for key in ["<F1>", "^P", "<C-A-f>p"] {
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
        h.keys("<Return>");
        assert!(h.exited, "{key}: {}", h.screen());
        assert_eq!(h.files["a.md"], b"x# one\n", "{key}");
    }
    // Text with no file yet is asked about from its preview too.
    let mut h = open("a.md", "# one\n");
    h.keys("<C-A-w>bnotes<Return>");
    h.keys("two");
    h.keys("<C-A-f>lmarkdown<Return><C-A-f>p^Q");
    assert!(!h.exited);
    assert!(h.screen().contains("Save file [Y/n]?"), "{}", h.screen());
}

/// Alt+Q writes every changed file and exits, without asking, from help and
/// the buffer list too.
#[test]
fn alt_q_writes_everything_and_exits() {
    for key in ["", "<F1>", "^P", "<C-A-f>o"] {
        let mut h = open("a.md", "one\n");
        h.files.insert("b.md".into(), b"two\n".to_vec());
        h.keys("x^Ob.md<Return>y");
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
            h.keys("x<C-A-w>bnotes<Return>two");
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
        h.keys("n<Return>");
        assert!(h.exited);
        let mut h = start();
        h.keys("<Return>n.txt<Return>");
        assert!(h.exited, "{}", h.screen());
        assert!(h.files["n.txt"].starts_with(b"two"));
    }
    // Not if it isn't the current one.
    let mut h = open("a.md", "one\n");
    h.keys("<C-A-w>bnotes<Return>two<A-P><A-q>");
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
    for (saved, opened, enter, typed) in [
        ("default", "new", "xv", "<C-A-f>oq"),
        ("new", "default", "<C-A-f>o", "xv`q`"),
    ] {
        let mut h = Harness::empty(60, 12);
        let load = |h: &mut Harness, name| {
            let source = zilch_core::md_bindings::built_in(name).expect(name);
            h.editor.load_markdown_bindings(name, source);
        };
        load(&mut h, saved);
        h.files.insert("a.txt".into(), b"one\n".to_vec());
        h.open("a.txt");
        h.keys(enter);
        let session = h.editor.session().expect("session");
        let mut n = Harness::empty(60, 12);
        load(&mut n, opened);
        n.files = h.files.clone();
        n.editor.restore_session(&session, false);
        n.service();
        assert!(
            n.rows().join("\n").contains("<R>"),
            "{opened}: {}",
            n.screen()
        );
        n.keys(typed);
        assert_eq!(n.text(), "qone\n", "{saved} to {opened}: {}", n.message());
    }
}

/// `q` closes what Zilch shows, as in `less`, in both sets: at once, even
/// with a search's match selected. Return in a preview goes to the file.
#[test]
fn q_closes_help_lists_and_previews() {
    for (set, help, list, (find, found), preview, next, exit) in [
        (
            "new",
            "<A-?>",
            "^P",
            ("^F", "<Esc>"),
            "<C-A-f>p",
            "<C-A-p>n",
            "<C-A-f>o",
        ),
        ("og-zilch", "?", "wl", ("/", "<Return>"), "xp", "w>", "xv"),
    ] {
        let mut h = open("a.md", "# one\n");
        let source = zilch_core::md_bindings::built_in(set).expect(set);
        h.editor.load_markdown_bindings(set, source);
        assert_eq!(h.editor.binding_warnings(), [] as [&str; 0]);
        let before = h.rows();
        for (show, text) in [(help, "keys"), (list, "a.md")] {
            h.keys(show);
            h.keys(&format!("{find}{text}{found}"));
            assert_eq!(selected(&h), text, "{set}");
            h.keys("q");
            assert!(h.screen().contains("# one"), "{set}: {}", h.screen());
        }
        h.keys(preview);
        assert_ne!(h.rows()[..10], before[..10], "{set}");
        h.keys("q");
        assert_eq!(h.rows()[..10], before[..10], "{set}");
        h.keys(&format!("{preview}<Return>"));
        assert_eq!(h.text(), "# one\n", "{set}: the file's window");
        assert_ne!(h.rows()[..10], before[..10], "{set}: still open");
        // The key for leaving readonly mode is only for files.
        h.keys(&format!("{next}{exit}"));
        assert!(h.message().contains(" the preview."), "{set}");
        assert_ne!(h.rows()[..10], before[..10], "{set}: still open");
        h.keys(&format!("q{help}{exit}"));
        // In `new`, the o after a key that opens no menu in help is typing.
        let m = h.message();
        let said = m.ends_with(" isn't bound to anything.") || m.ends_with(" closes help.");
        assert!(said, "{set}: {m}");
        assert!(!h.screen().contains("# one"), "{set}: still open");
    }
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
    h.editor
        .load_markdown_bindings("new", zilch_core::md_bindings::built_in("new").unwrap());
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

/// `F3` searches again the way the last search went.
#[test]
fn f3_searches_again_the_same_way() {
    let mut h = open("a.txt", "one x two x three x four\n");
    h.keys("^Fx<Esc><F3>");
    assert_eq!(h.editor.cursor_position(), 11);
    h.keys("<End>^\\x<Esc>");
    assert_eq!(h.editor.cursor_position(), 19);
    h.keys("<F3>");
    assert_eq!(h.editor.cursor_position(), 11);
    h.keys("<F3><F3>");
    assert_eq!(h.message(), "Can't find it!");
}

/// New: ^C cancels a prompt in `new` and `default`, as Esc does; in
/// `og-zilch` it types itself, as in the original.
#[test]
fn ctrl_c_cancels_a_prompt() {
    for (set, ask) in [("new", "^R"), ("default", "/")] {
        let mut h = Harness::new(80, 10, "one\n");
        let source = zilch_core::md_bindings::built_in(set).unwrap();
        h.editor.load_markdown_bindings(set, source);
        h.keys(ask);
        h.keys("ab^C");
        assert_eq!(h.message(), "Aborted.", "{set}");
        assert_eq!(h.text(), "one\n");
    }
    let mut h = Harness::new(80, 10, "one\n");
    h.keys("/ab^C");
    assert_eq!(h.rows().last().unwrap(), "Search for: ab^C");
}

/// New: `^]` in `new` goes from a bracket to its match and back, passing
/// over brackets in strings and comments; from inside brackets, to the one
/// that closes them; `Ctrl+Alt+E s ]` selects the same way.
/// A macro run is one undo step, and undoing it puts back the selection as
/// it was when it began: none, if the macro made the ones it deleted.
#[test]
fn undoing_a_macro_selects_what_was_selected_before_it() {
    let mut h = open("a.txt", "aa X1 bb\ncc X2 dd\nee X3 ff\n");
    let source = zilch_core::md_bindings::built_in("new").unwrap();
    h.editor.load_markdown_bindings("new", source);
    h.keys("<C-A-z>m[^FX<Esc><S-Right><Backspace><C-A-z>m]");
    assert_eq!(h.text(), "aa  bb\ncc X2 dd\nee X3 ff\n");
    h.keys("<A-2><F4>");
    assert_eq!(h.text(), "aa  bb\ncc  dd\nee  ff\n");
    h.keys("^Z");
    assert_eq!(h.text(), "aa  bb\ncc X2 dd\nee X3 ff\n");
    assert_eq!(selected(&h), "");
    // One that deletes the selection it started with selects it again.
    h.keys("<C-Home><S-Right><C-A-z>m[<Backspace><C-A-z>m]");
    assert_eq!(h.text(), "a  bb\ncc X2 dd\nee X3 ff\n");
    h.keys("^Z<C-Home><S-Right><S-Right><F4>");
    assert_eq!(h.text(), "  bb\ncc X2 dd\nee X3 ff\n");
    h.keys("^Z");
    assert_eq!(selected(&h), "aa");
}

#[test]
fn the_matching_bracket() {
    let code = "fn f() {\n    let s = \"}\"; // {\n    g(a[1]);\n}\nx\n";
    let mut h = open("a.rs", code);
    let at = |h: &Harness| h.editor.cursor_position();
    let open_brace = code.find('{').unwrap();
    let close_brace = code.rfind('}').unwrap();
    go(&mut h, open_brace);
    h.keys("^]");
    assert_eq!(at(&h), close_brace);
    h.keys("^]");
    assert_eq!(at(&h), open_brace);
    // Just after a bracket counts too.
    let paren = code.find("g(").unwrap() + 1;
    go(&mut h, code.find(");").unwrap() + 1);
    h.keys("^]");
    assert_eq!(at(&h), paren);
    // Inside brackets: to the one that closes them, then back.
    go(&mut h, code.find("let").unwrap());
    h.keys("^]");
    assert_eq!(at(&h), close_brace);
    h.keys("^]");
    assert_eq!(at(&h), open_brace);
    // One in a string or comment matches only within it.
    go(&mut h, code.find("\"}").unwrap() + 1);
    h.keys("^]");
    assert_eq!(h.message(), "Nothing matches this bracket.");
    go(&mut h, code.find('x').unwrap());
    h.keys("^]");
    assert_eq!(h.message(), "Not inside brackets.");
    // Selecting, both brackets included.
    go(&mut h, paren);
    h.keys("<C-A-e>s]");
    assert_eq!(selected(&h), "(a[1])");
    h.keys("<Left>");
    go(&mut h, paren);
    h.keys("<A-]>");
    assert_eq!(selected(&h), "(a[1])");
    h.keys("<Left>");
    go(&mut h, code.find("a[").unwrap() + 2);
    h.keys("<C-A-e>m]");
    assert_eq!(at(&h), code.find("1]").unwrap() + 1);

    // In a comment, its own brackets match.
    let code = "x(1); // (a (b) c)\n";
    let mut h = open("c.rs", code);
    go(&mut h, code.find("(a").unwrap());
    h.keys("^]");
    assert_eq!(at(&h), code.rfind(')').unwrap());

    // Over more lines than are looked at together, both ways.
    let body = "    x(y);\n".repeat(700);
    let long = format!("{{\n{body}}}\n");
    let mut h = open("b.rs", &long);
    h.keys("^]");
    assert_eq!(at(&h), long.len() - 2);
    h.keys("^]");
    assert_eq!(at(&h), 0);
    h.keys("^G350^M");
    h.keys("^]");
    assert_eq!(at(&h), long.len() - 2);
}

/// A language's own pairs (`%brackets`).
#[test]
fn a_language_names_its_brackets() {
    let mut h = Harness::empty(60, 12);
    let source = zilch_core::md_bindings::built_in("new").expect("new");
    h.editor.load_markdown_bindings("new", source);
    h.editor
        .load_mapping("x.map", "%language Angles\n%extensions txt\n%brackets <>\n");
    assert!(
        h.editor.mapping_warnings().is_empty(),
        "{:?}",
        h.editor.mapping_warnings()
    );
    h.files.insert("a.txt".into(), b"<a (b> c)\n".to_vec());
    h.open("a.txt");
    h.keys("^]");
    assert_eq!(h.editor.cursor_position(), 5);
    go(&mut h, 3);
    h.keys("^]");
    assert_eq!(h.editor.cursor_position(), 5);
    go(&mut h, 7);
    h.keys("^]");
    assert_eq!(h.message(), "Not inside brackets.");
}

/// Goes to `pos` by keys.
/// Pressed again, Alt+] takes the whole lines: a function with its
/// signature, an if with its else.
#[test]
fn the_matching_bracket_again_takes_whole_lines() {
    let f = "fn f(\n    a: u8,\n) -> u8 {\n    if a > 1 {\n        2\n    } else {\n        3\n    }\n}\n";
    let code = format!("// one\n{f}x\n");
    let mut h = open("a.rs", &code);
    h.editor.handle_resize(60, 30);
    // Inside the function's braces, not in the if.
    go(&mut h, code.find("    if").unwrap());
    h.keys("<A-]>");
    // (What's selected, without the line breaks between rows.)
    let flat = |s: &str| s.replace('\n', "");
    assert!(selected(&h).starts_with("{    if"), "{}", selected(&h));
    assert_eq!(h.editor.cursor_position(), code.find("{\n    if").unwrap());
    h.keys("<A-]>");
    assert_eq!(selected(&h), flat(f));
    assert_eq!(h.editor.cursor_position(), code.find(f).unwrap());
    // ^] with it selected keeps it, the cursor at the other end, and back.
    let block = code.find("{\n    if").unwrap();
    h.keys("<Left>");
    go(&mut h, code.find("    if").unwrap());
    h.keys("<A-]>^]");
    assert!(selected(&h).starts_with("{    if"), "{}", selected(&h));
    assert_eq!(h.editor.cursor_position(), code.find("}\nx").unwrap() + 1);
    h.keys("^]");
    assert!(selected(&h).starts_with("{    if"), "{}", selected(&h));
    assert_eq!(h.editor.cursor_position(), block);
    // From the else's closing brace: the if comes too.
    h.keys("<Left>");
    go(&mut h, code.find("    }\n}").unwrap() + 4);
    h.keys("<A-]>");
    assert_eq!(selected(&h), "{        3    }");
    h.keys("<A-]>");
    let lines = "    if a > 1 {\n        2\n    } else {\n        3\n    }\n";
    assert_eq!(selected(&h), flat(lines));
    assert_eq!(h.editor.cursor_position(), code.find(lines).unwrap());
}

/// New, in `new`: Return goes a step deeper after an opener, and between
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
/// nothing for Alt++ and Alt+-; and Alt+_, Alt++'s pair.
#[test]
fn alt_page_up_and_down_go_through_pages() {
    let mut h = open("a.txt", "apple\n");
    h.keys("<A-#>2^M");
    let first = h.message();
    h.keys("<A-PageUp>");
    assert_eq!(h.message(), "Page 0", "after {first:?}");
    h.keys("<A-PageDown>");
    assert_eq!(h.message(), "Page 2");
    // Alt+_ goes back, as Alt++ (Alt+Shift+=) goes on.
    h.keys("<A-_>");
    assert_eq!(h.message(), "Page 0");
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
    let source = zilch_core::md_bindings::built_in("new").unwrap();
    h.editor.load_markdown_bindings("new", source);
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
    let source = zilch_core::md_bindings::built_in("new").unwrap();
    n.editor.load_markdown_bindings("new", source);
    n.files = h.files.clone();
    n.editor.restore_session(&session, false);
    n.service();
    assert_eq!(n.rows()[2], shown(2, 8));
    // Where lines wrap there's nothing to the side.
    let mut h = open("a.txt", "a\n");
    h.keys("<C-A-Right>");
    assert_eq!(h.message(), "Lines wrap here: there's nothing to the side.");
}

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
    let start = |set: &str| {
        let mut h = Harness::empty(60, 20);
        let source = zilch_core::md_bindings::built_in(set).unwrap();
        h.editor.load_markdown_bindings(set, source);
        h.files
            .insert("a.txt".into(), b"one two\nthree\nfour five\n".to_vec());
        h.open("a.txt");
        h
    };
    for set in ["og-zilch", "default"] {
        // "one" in the top window, "four" in the one below, then back up,
        // and the selection ended: the marks are on "one".
        let mut h = start(set);
        h.keys("<S-Right><S-Right><S-Right>wh<Down><Down><S-Right><S-Right><S-Right><S-Right>");
        h.keys("wp<Down>^D");
        assert_eq!(h.text(), " two\nthree\nfour five\n", "{set}");
        // A match leaves them where they were: none here.
        let mut h = start(set);
        h.keys("/two^Mwhwp<Down>^D");
        assert_eq!(h.message(), "Both marks must be set!", "{set}");
        assert_eq!(h.text(), "one two\nthree\nfour five\n", "{set}");
    }
    // Going back by a click, which ends the selection there: as going in,
    // then the click. In new, Select between the marks brings it back.
    let mut h = start("new");
    h.keys("<S-Right><S-Right><S-Right><C-A-w>s");
    h.keys("<Down><Down><S-Right><S-Right><S-Right><S-Right>");
    h.click(1, 2);
    assert_eq!(h.cursor(), (2, 1));
    h.keys("<C-A-f>mm");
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
        let source = zilch_core::md_bindings::built_in("new").unwrap();
        h.editor.load_markdown_bindings("new", source);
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
    // Still in it, the box is too, starting with the match, from its top.
    h.keys("^F");
    assert!(top(&h).contains(" x ") && top(&h).contains("1 of 2"));
    h.keys("<Esc>");
    assert_eq!(h.cursor(), (1, 1));
    // Backward, from its bottom.
    h.keys("<C-Home><Down><S-Down><S-Down>^\\x<Esc>");
    assert_eq!(h.cursor(), (1, 2));
    // Leaving it ends it: the whole file again.
    h.keys("<C-Home>");
    assert!(!scoped(&h, 1));
    h.keys("^Fx<Esc><F3><F3><F3>");
    assert_eq!(h.cursor(), (1, 3));
    // Replacing all, only there.
    let mut h = start();
    h.keys("<Down><S-Down><S-Down>^R");
    assert_eq!(h.rows().last().unwrap(), "Old string in selection?");
    h.keys("x^My^M!");
    assert_eq!(h.text(), "x1 a\ny2 b\ny3 c\nx4 d\n");
    assert_eq!(h.message(), "Replaced 2 occurrences.");
    // All of it, from its middle, then back there.
    let mut h = start();
    h.keys("<Down><S-Down><S-Down>^Fc<Esc>");
    assert_eq!(h.cursor(), (4, 2));
    h.keys("^Rx^My^M!");
    assert_eq!(h.text(), "x1 a\ny2 b\ny3 c\nx4 d\n");
    assert_eq!(h.cursor(), (4, 2));
    // Closed finding nothing, it's selected again.
    let mut h = start();
    h.keys("<Down><S-Down><S-Down>^F<Esc>");
    assert!(selected(&h) && !scoped(&h, 1));
    // One line selected is what to look for, as before.
    let mut h = start();
    h.keys("<Down><Right><S-Right><S-Right>^F");
    let top = h.screen().lines().next().unwrap_or("").to_string();
    // The box is 58 wide, from column 32.
    assert_eq!(&top[32..35], " 2 ", "{top}");
}
