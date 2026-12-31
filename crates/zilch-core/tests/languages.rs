//! Language modes and templates: mapping files, templates, the next and
//! previous sections, and changing the language (plan section 3.11).
//! Citations are to the original on the `window-last` branch.

mod harness;

use harness::Harness;

/// 60 columns by 16 rows, editing `name`.
fn editing(name: &str, text: &str) -> Harness {
    let mut h = Harness::empty(60, 16);
    h.files.insert(name.into(), text.as_bytes().to_vec());
    h.open(name);
    templates(&mut h);
    h
}

/// Keys for templates: F5 for `\` (which `default` has too, since
/// 2026-12-31), F7 the original's `^Q` in insert mode (leaving it with the
/// held-back parts kept), and F6 its `%`.
fn templates(h: &mut Harness) {
    h.bind(&[
        "get_mapping <F5>",
        "display_window_status <F6>",
        "exit_insert_mode_without_popping_mappings <F7>",
    ]);
}

/// The cursor's line, from the window's status.
fn line(h: &mut Harness) -> String {
    h.keys("<F6>");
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
    h.keys("`<F5>ix > 1");
    assert_eq!(h.text(), "if x > 1");
    h.keys("^[y();");
    assert_eq!(h.text(), "if x > 1 {\n    y();");
    h.keys("^[");
    assert_eq!(h.text(), "if x > 1 {\n    y();\n}");
    // Nothing is held back now: Esc leaves insert mode, so a key moves.
    h.keys("^[xj");
    assert_eq!(h.text(), "if x > 1 {\n    y();\n}");
}

/// `\` in insert mode, as the original; a template starts from its line's
/// indentation, so one in an indented block keeps to it, and one after
/// text from where that line's text starts (the user's, 2026-12-31: it
/// went from a tab stop `default` never moved from 0).
#[test]
fn a_template_starts_from_its_line_s_indentation() {
    let mut h = editing("a.rs", "fn main() {\n    let x = 1;\n}\n");
    h.keys("xj`<End>^M\\\\ix > 0<Esc>x += 1;<Esc>");
    let block = "fn main() {\n    let x = 1;\n    if x > 0 {\n        x += 1;\n    }";
    assert_eq!(h.text(), format!("{block}\n}}\n"));
    h.keys("\\\\ey();<Esc>");
    let more = " else {\n        y();\n    }";
    assert_eq!(h.text(), format!("{block}{more}\n}}\n"));
}

#[test]
fn templates_nest() {
    let mut h = editing("m.rs", "");
    h.keys("`<F5>iok^[<F5>phi^[^[");
    assert_eq!(h.text(), "if ok {\n    println!(\"hi\");\n}");
}

#[test]
fn go_indents_with_tabs_and_python_ends_blocks_with_esc() {
    let mut h = editing("m.go", "");
    h.keys("`<F5>ix^[y()^[");
    assert_eq!(h.text(), "if x {\n\ty()\n}");
    let mut h = editing("m.py", "");
    h.keys("`<F5>nf^[a^[pass^[x = 1");
    assert_eq!(h.text(), "def f(a):\n    pass\nx = 1");
}

#[test]
fn no_template_types_the_key() {
    // SPFILES.RAT:30-31: \x with no entry inserts x; plain text has none.
    let mut h = editing("notes.txt", "");
    h.keys("`<F5>i<F5>\\\\<F5>`");
    assert_eq!(h.text(), "i\\`");
    // And in a language, keys it has no template for; either case finds
    // one (MAPPINGS.RAT: the search ignores case).
    let mut h = editing("m.rs", "");
    h.keys("`<F5>j<F5>V");
    // Past the tab stop, the template's tab is a space.
    assert_eq!(h.text(), "j let ");
}

#[test]
fn cancel_takes_out_a_template() {
    // MAPPINGS.RAT:234-252: \ Rubout, until Return or a cursor move.
    let mut h = editing("m.rs", "");
    h.keys("`ab<F5>ix^[y<F5>\\177");
    assert_eq!(h.text(), "ab");
    // Its held-back parts are gone: Esc leaves insert mode.
    h.keys("^[");
    h.keys("xj");
    assert_eq!(h.text(), "ab");
    let mut h = editing("m.rs", "");
    h.keys("`<F5>ix^M<F5>\\177");
    assert_eq!(h.message(), "Can't cancel mapping!");
    assert_eq!(h.text(), "if x\n");
}

#[test]
fn q_keeps_the_held_back_parts_for_later() {
    // ZILCH.DOC:554-557 (the original's ^Z).
    let mut h = editing("m.rs", "");
    h.keys("`<F5>ix<F7>");
    assert_eq!(h.text(), "if x");
    h.keys("`^[");
    assert_eq!(h.text(), "if x {\n    ");
}

#[test]
fn templates_follow_the_buffer_s_case() {
    // MAPPINGS.RAT:116-120: upper case, except after \ in the file.
    let mut h = editing("m.rs", "");
    h.keys("b\\^`<F5>v");
    assert_eq!(h.text(), "LET ");
}

#[test]
fn the_comment_column() {
    // MAPPINGS.RAT:32-43.
    let mut h = editing("m.rs", "");
    h.keys("`x<F5>{");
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
    h.keys("<A-n>");
    assert_eq!(line(&mut h), "3/15");
    assert_eq!(h.rows()[0].trim_end(), "/// Doc for a.");
    h.keys("<A-n>");
    assert_eq!(line(&mut h), "8/15");
    assert_eq!(h.rows()[0].trim_end(), "// Section.");
    // No more: the end of the file.
    h.keys("<A-n>");
    assert_eq!(line(&mut h), "15/15");
    h.keys("<A-p>");
    assert_eq!(line(&mut h), "8/15");
    h.keys("2<A-p>");
    assert_eq!(line(&mut h), "1/15");
}

#[test]
fn python_decorators_go_with_their_definition() {
    let mut h = editing(
        "m.py",
        "import os\n\nclass A:\n    @property\n    # The x.\n    def x(self):\n        return 1\n",
    );
    h.keys("<A-n>");
    assert_eq!(line(&mut h), "3/8");
    h.keys("<A-n>");
    assert_eq!(line(&mut h), "4/8");
}

#[test]
fn markdown_by_heading_and_text_by_paragraph() {
    let mut h = editing(
        "r.md",
        "# Title\n\nSome text.\n\n## Part\n\n    # not a heading\n",
    );
    h.keys("<A-n>");
    assert_eq!(line(&mut h), "5/8");
    h.keys("<A-n>");
    assert_eq!(line(&mut h), "8/8");
    let mut h = editing("r.txt", "One\ntwo\n\n\nThree\n  \n  four\n");
    h.keys("<A-n>");
    assert_eq!(line(&mut h), "5/8");
    h.keys("<A-n>");
    assert_eq!(line(&mut h), "7/8");
    h.keys("<A-p><A-p>");
    assert_eq!(line(&mut h), "1/8");
}

#[test]
fn c_functions_but_not_statements() {
    let mut h = editing(
        "m.c",
        "#include <stdio.h>\n\n/* Main. */\nint\nmain(void)\n{\n    if (x)\n        return 0;\n}\n\nstatic int f(int a) {\n}\n",
    );
    // The return type on its own line goes with the function.
    h.keys("<A-n>");
    assert_eq!(line(&mut h), "3/13");
    h.keys("<A-n>");
    assert_eq!(line(&mut h), "11/13");
}

// ---- wm and languages -----------------------------------------------------------

#[test]
fn wm_changes_the_language() {
    // MAPPINGS.RAT:204-232.
    let mut h = Harness::empty(120, 16);
    h.files.insert("notes.txt".into(), Vec::new());
    h.open("notes.txt");
    templates(&mut h);
    h.keys("bm");
    // The languages are a list to pick from.
    let screen = h.screen();
    assert!(screen.contains("Language [Text]?"), "{screen}");
    for name in ["Rust", "Go", "C++", "TypeScript", "Swift", "Markdown"] {
        assert!(screen.contains(name), "{name}: {screen}");
    }
    // Enter alone keeps the one it has.
    h.keys("^M");
    assert_eq!(h.message(), "Language is still Text.");
    h.keys("bmgo^M");
    assert_eq!(h.message(), "Language is now Go.");
    h.keys("`<F5>ix^[^[^[bmcobol^M");
    assert_eq!(h.message(), "Unknown language: cobol");
    assert_eq!(h.text(), "if x {\n\t\n}");
}

/// A question too long for the screen leaves the cursor and what's typed in
/// sight.
#[test]
fn a_long_question_shows_the_answer() {
    let mut h = editing("notes.txt", "");
    // A long answer, from its end to its start.
    h.keys(&format!("^O^U{}xyz", "a/".repeat(40)));
    assert!(h.rows()[15].starts_with('…') && h.rows()[15].ends_with("/xyz"));
    assert_eq!(h.cursor(), (59, 15));
    h.keys("<C-Left>".repeat(45).as_str());
    assert!(
        h.rows()[15].starts_with("Visit file: a/a/"),
        "{}",
        h.rows()[15]
    );
    assert_eq!(h.cursor(), (12, 15));
    h.keys("<Esc>");
}

/// The language isn't the text, so readonly mode lets it change; what Zilch
/// shows in that mode itself stays text.
#[test]
fn the_language_changes_in_readonly_mode() {
    let mut h = editing("a.md", "# One\n");
    h.keys("brbmrust^M");
    assert_eq!(h.message(), "Language is now Rust.");
    assert!(h.rows().join("\n").contains("<R> a.md"), "{}", h.screen());
    assert_eq!(h.text(), "# One\n");
    // A preview, the buffer list and help have no key for it: a preview's
    // menu says so, and the others' names have no menu.
    for view in ["bp", "^P", "<F1>"] {
        let mut h = editing("a.md", "# One\n");
        h.keys(&format!("{view}<A-z>bm"));
        if view == "bp" {
            let says = "The language of a.md preview can't be changed.";
            assert_eq!(h.message(), says);
        }
        assert!(!h.screen().contains("Language ["), "{view}: {}", h.screen());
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
    h.keys("bmpython^M");
    let s = h.editor.session().unwrap();
    assert_eq!(s.buffers[0].language.as_deref(), Some("Python"));
    let mut h2 = Harness::empty(60, 16);
    h2.files.insert("notes.txt".into(), Vec::new());
    h2.editor.restore_session(&s, false);
    h2.service();
    templates(&mut h2);
    h2.keys("`<F5>ix^[y");
    assert_eq!(h2.text(), "if x:\n    y");
}

#[test]
fn a_user_mapping_file_replaces_a_built_in_one() {
    let mut h = editing("m.rs", "");
    h.editor
        .load_mapping("rust.map", "%language rust\n%extensions rs\ni hello\n");
    assert!(h.editor.mapping_warnings().is_empty());
    h.keys("`<F5>i");
    assert_eq!(h.text(), "hello");
}
