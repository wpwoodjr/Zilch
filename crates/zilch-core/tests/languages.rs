//! Language modes and templates: mapping files, `\` templates, `f` and
//! `v`, and `wm` (plan section 3.11). Citations are to the original on the
//! `window-last` branch.

mod harness;

use harness::Harness;

/// 60 columns by 16 rows, editing `name`.
fn editing(name: &str, text: &str) -> Harness {
    let mut h = Harness::empty(60, 16);
    h.files.insert(name.into(), text.as_bytes().to_vec());
    h.open(name);
    h
}

/// The cursor's line, from `%`.
fn line(h: &mut Harness) -> String {
    h.keys("%");
    let m = h.message();
    let i = m.find("Line: ").expect("a line");
    m[i + 6..].split_whitespace().next().unwrap().to_string()
}

// ---- Templates ----------------------------------------------------------------

#[test]
fn a_template_and_its_held_back_parts() {
    // MAPPINGS.RAT:80-149: what follows a stop waits for Esc; the tab stop
    // goes in and out with the block.
    let mut h = editing("m.rs", "");
    h.keys("`\\\\ix > 1");
    assert_eq!(h.text(), "if x > 1");
    h.keys("^[y();");
    assert_eq!(h.text(), "if x > 1 {\n    y();");
    h.keys("^[");
    assert_eq!(h.text(), "if x > 1 {\n    y();\n}");
    // Nothing is held back now: Esc leaves insert mode, so j moves.
    h.keys("^[j");
    assert_eq!(h.text(), "if x > 1 {\n    y();\n}");
}

#[test]
fn templates_nest() {
    let mut h = editing("m.rs", "");
    h.keys("`\\\\iok^[\\\\phi^[^[");
    assert_eq!(h.text(), "if ok {\n    println!(\"hi\");\n}");
}

#[test]
fn go_indents_with_tabs_and_python_ends_blocks_with_esc() {
    let mut h = editing("m.go", "");
    h.keys("`\\\\ix^[y()^[");
    assert_eq!(h.text(), "if x {\n\ty()\n}");
    let mut h = editing("m.py", "");
    h.keys("`\\\\nf^[a^[pass^[x = 1");
    assert_eq!(h.text(), "def f(a):\n    pass\nx = 1");
}

#[test]
fn no_template_types_the_key() {
    // SPFILES.RAT:30-31: \x with no entry inserts x; plain text has none.
    let mut h = editing("notes.txt", "");
    h.keys("`\\\\i\\\\\\\\\\\\`");
    assert_eq!(h.text(), "i\\`");
    // And in a language, keys it has no template for; either case finds
    // one (MAPPINGS.RAT: the search ignores case).
    let mut h = editing("m.rs", "");
    h.keys("`\\\\j\\\\V");
    // Past the tab stop, the template's tab is a space.
    assert_eq!(h.text(), "j let ");
}

#[test]
fn cancel_takes_out_a_template() {
    // MAPPINGS.RAT:234-252: \ Rubout, until Return or a cursor move.
    let mut h = editing("m.rs", "");
    h.keys("`ab\\\\ix^[y\\\\\\177");
    assert_eq!(h.text(), "ab");
    // Its held-back parts are gone: Esc leaves insert mode.
    h.keys("^[");
    h.keys("j");
    assert_eq!(h.text(), "ab");
    let mut h = editing("m.rs", "");
    h.keys("`\\\\ix^M\\\\\\177");
    assert_eq!(h.message(), "Can't cancel mapping!");
    assert_eq!(h.text(), "if x\n");
}

#[test]
fn q_keeps_the_held_back_parts_for_later() {
    // ZILCH.DOC:554-557 (the original's ^Z).
    let mut h = editing("m.rs", "");
    h.keys("`\\\\ix^Q");
    assert_eq!(h.text(), "if x");
    h.keys("`^[");
    assert_eq!(h.text(), "if x {\n    ");
}

#[test]
fn templates_follow_the_buffer_s_case() {
    // MAPPINGS.RAT:116-120: upper case, except after \ in the file.
    let mut h = editing("m.rs", "");
    h.keys("w\\^`\\\\v");
    assert_eq!(h.text(), "LET ");
}

#[test]
fn the_comment_column() {
    // MAPPINGS.RAT:32-43.
    let mut h = editing("m.rs", "");
    h.keys("`x\\\\{");
    assert_eq!(h.text(), format!("x{}// ", " ".repeat(39)));
}

// ---- f and v ------------------------------------------------------------------

const RUST: &str = "\
use std::io;

/// Doc for a.
#[inline]
fn a() {
}

// Section.

/// Doc for b.
pub(crate) fn b() {
    if x {
    }
}
";

#[test]
fn f_and_v_stop_at_comments_before_definitions() {
    // MAPPINGS.RAT:331-527: the first non-blank line after the code before
    // a definition, which goes to the top of the window.
    let mut h = editing("m.rs", RUST);
    h.keys("v");
    assert_eq!(line(&mut h), "3/15");
    assert_eq!(h.rows()[0].trim_end(), "/// Doc for a.");
    h.keys("v");
    assert_eq!(line(&mut h), "8/15");
    assert_eq!(h.rows()[0].trim_end(), "// Section.");
    // No more: the end of the file.
    h.keys("v");
    assert_eq!(line(&mut h), "15/15");
    h.keys("f");
    assert_eq!(line(&mut h), "8/15");
    h.keys("2f");
    assert_eq!(line(&mut h), "1/15");
}

#[test]
fn python_decorators_go_with_their_definition() {
    let mut h = editing(
        "m.py",
        "import os\n\nclass A:\n    @property\n    # The x.\n    def x(self):\n        return 1\n",
    );
    h.keys("v");
    assert_eq!(line(&mut h), "3/8");
    h.keys("v");
    assert_eq!(line(&mut h), "4/8");
}

#[test]
fn markdown_by_heading_and_text_by_paragraph() {
    let mut h = editing(
        "r.md",
        "# Title\n\nSome text.\n\n## Part\n\n    # not a heading\n",
    );
    h.keys("v");
    assert_eq!(line(&mut h), "5/8");
    h.keys("v");
    assert_eq!(line(&mut h), "8/8");
    let mut h = editing("r.txt", "One\ntwo\n\n\nThree\n  \n  four\n");
    h.keys("v");
    assert_eq!(line(&mut h), "5/8");
    h.keys("v");
    assert_eq!(line(&mut h), "7/8");
    h.keys("ff");
    assert_eq!(line(&mut h), "1/8");
}

#[test]
fn c_functions_but_not_statements() {
    let mut h = editing(
        "m.c",
        "#include <stdio.h>\n\n/* Main. */\nint\nmain(void)\n{\n    if (x)\n        return 0;\n}\n\nstatic int f(int a) {\n}\n",
    );
    // The return type on its own line goes with the function.
    h.keys("v");
    assert_eq!(line(&mut h), "3/13");
    h.keys("v");
    assert_eq!(line(&mut h), "11/13");
}

// ---- wm and languages -----------------------------------------------------------

#[test]
fn wm_changes_the_language() {
    // MAPPINGS.RAT:204-232.
    let mut h = Harness::empty(120, 16);
    h.files.insert("notes.txt".into(), Vec::new());
    h.open("notes.txt");
    h.keys("wm");
    assert!(h.screen().contains(
        "Language (Rust, Go, C, C++, JavaScript, TypeScript, Python, Swift, Bash, Markdown, Text) [Text]?"
    ));
    // Return alone keeps the one it has.
    h.keys("^M");
    assert_eq!(h.message(), "Language is still Text.");
    h.keys("wmgo^M");
    assert_eq!(h.message(), "Language is now Go.");
    h.keys("`\\\\ix^[^[^[wmcobol^M");
    assert_eq!(h.message(), "Unknown language: cobol");
    assert_eq!(h.text(), "if x {\n\t\n}");
}

/// A question too long for the screen leaves the cursor and what's typed in
/// sight.
#[test]
fn a_long_question_shows_the_answer() {
    let mut h = editing("notes.txt", "");
    h.keys("wm");
    let row = h.rows()[15].clone();
    assert!(
        row.starts_with('…') && row.ends_with("Text) [Text]?"),
        "{row}"
    );
    assert_eq!(h.cursor(), (59, 15));
    h.keys("rus");
    let row = h.rows()[15].clone();
    assert!(row.ends_with("Text) [Text]? rus"), "{row}");
    assert_eq!(h.cursor(), (59, 15));
    // What goes before it still shows as the cursor moves back.
    h.keys("^D^D");
    assert!(h.rows()[15].contains("[Text]? rus"), "{}", h.rows()[15]);
    assert_eq!(h.cursor(), (57, 15));
    h.keys("^Et^M");
    assert_eq!(h.message(), "Language is now Rust.");
    // A long answer, from its end to its start.
    h.keys(&format!("wv^U{}xyz", "a/".repeat(40)));
    assert!(h.rows()[15].starts_with('…') && h.rows()[15].ends_with("/xyz"));
    assert_eq!(h.cursor(), (59, 15));
    h.keys("<C-Left>".repeat(45).as_str());
    assert!(
        h.rows()[15].starts_with("Visit file: a/a/"),
        "{}",
        h.rows()[15]
    );
    assert_eq!(h.cursor(), (12, 15));
    h.keys("^G");
}

/// The language isn't the text, so readonly mode lets it change; what Zilch
/// shows in that mode itself stays text.
#[test]
fn the_language_changes_in_readonly_mode() {
    for (set, readonly, change) in [
        ("og-zilch", "xv", "wm"),
        ("default", "xv", "wm"),
        ("new", "<C-A-f>o", "<C-A-f>l"),
    ] {
        let mut h = editing("a.md", "# One\n");
        let source = zilch_core::md_bindings::built_in(set).unwrap();
        h.editor.load_markdown_bindings(set, source);
        h.keys(readonly);
        h.keys(&format!("{change}rust^M"));
        assert_eq!(h.message(), "Language is now Rust.", "{set}");
        assert!(
            h.rows().join("\n").contains("<R> a.md"),
            "{set}: {}",
            h.screen()
        );
        assert_eq!(h.text(), "# One\n", "{set}");
    }
    // The buffer list and help have no key for it in `new`.
    for (set, view, change, name) in [
        ("og-zilch", "?", "wm", "Help"),
        ("og-zilch", "wl", "wm", "Buffer list"),
        ("new", "<C-A-f>p", "<C-A-f>l", "a.md preview"),
    ] {
        let mut h = editing("a.md", "# One\n");
        let source = zilch_core::md_bindings::built_in(set).unwrap();
        h.editor.load_markdown_bindings(set, source);
        h.keys(&format!("{view}{change}"));
        assert_eq!(
            h.message(),
            format!("The language of {name} can't be changed.")
        );
    }
}

#[test]
fn languages_come_from_extensions() {
    for (file, lang) in [
        ("a.RS", "Rust"),
        ("b.h", "C"),
        ("c.hpp", "C++"),
        ("d.test.mjs", "JavaScript"),
        ("e.tsx", "TypeScript"),
        ("f.pyi", "Python"),
        ("g.markdown", "Markdown"),
        ("Makefile", "Text"),
    ] {
        let h = editing(file, "x\n");
        let s = h.editor.session().unwrap();
        assert_eq!(s.buffers[0].language.as_deref(), Some(lang), "{file}");
    }
}

#[test]
fn a_session_keeps_the_language() {
    let mut h = editing("notes.txt", "");
    h.keys("wmpython^M");
    let s = h.editor.session().unwrap();
    assert_eq!(s.buffers[0].language.as_deref(), Some("Python"));
    let mut h2 = Harness::empty(60, 16);
    h2.files.insert("notes.txt".into(), Vec::new());
    h2.editor.restore_session(&s, false);
    h2.service();
    h2.keys("`\\\\ix^[y");
    assert_eq!(h2.text(), "if x:\n    y");
}

#[test]
fn a_user_mapping_file_replaces_a_built_in_one() {
    let mut h = editing("m.rs", "");
    h.editor
        .load_mapping("rust.map", "%language rust\n%extensions rs\ni hello\n");
    assert!(h.editor.mapping_warnings().is_empty());
    h.keys("`\\\\i");
    assert_eq!(h.text(), "hello");
}
