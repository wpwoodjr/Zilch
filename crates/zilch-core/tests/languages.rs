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
/// 2026-12-31), and F6 the original's `%`.
fn templates(h: &mut Harness) {
    h.bind(&["get_mapping <F5>", "display_window_status <F6>"]);
}

/// The cursor's line, from the window's status.
fn line(h: &mut Harness) -> String {
    h.keys("<F6>");
    let m = h.message();
    let i = m.find("Line: ").expect("a line");
    m[i + 6..].split_whitespace().next().unwrap().to_string()
}

// ---- Templates ----------------------------------------------------------------

/// New (the user's, 2027-01-01): a template goes in whole, the cursor in
/// its first field, and Tab goes to the next, as other editors' snippets;
/// the original held back what followed each stop till Esc
/// (`MAPPINGS.RAT:80-149`).
#[test]
fn a_template_goes_in_whole_and_tab_goes_from_field_to_field() {
    let mut h = editing("m.rs", "");
    h.keys("`<F5>ix > 1");
    assert_eq!(h.text(), "if x > 1 {\n    \n}");
    assert_eq!(h.message(), "Tab: next field (1 more), Esc: done.");
    h.keys("<Tab>y();");
    assert_eq!(h.text(), "if x > 1 {\n    y();\n}");
    assert_eq!(h.message(), "Tab or Esc: done.");
    // Past the last, to its end, and done: Tab indents again.
    h.keys("<Tab>^Mz");
    assert_eq!(h.text(), "if x > 1 {\n    y();\n}\nz");
    assert_eq!(h.message(), "");
    // Shift+Tab goes back, selecting what's there, so typing replaces it.
    let mut h = editing("m.rs", "");
    h.keys("`<F5>ix<Tab>y<S-Tab>ok");
    assert_eq!(h.text(), "if ok {\n    y\n}");
    // Esc ends it, staying in insert mode; Esc again leaves.
    h.keys("<Esc>!<Esc>xj");
    assert_eq!(h.text(), "if ok! {\n    y\n}");
}

/// `\` in insert mode, as the original; a template starts from its line's
/// indentation, so one in an indented block keeps to it, and one after
/// text from where that line's text starts (the user's, 2026-12-31: it
/// went from a tab stop `default` never moved from 0), with a space.
#[test]
fn a_template_starts_from_its_line_s_indentation() {
    let mut h = editing("a.rs", "fn main() {\n    let x = 1;\n}\n");
    h.keys("xj`<End>^M\\\\ix > 0<Tab>x += 1;<Tab>");
    let block = "fn main() {\n    let x = 1;\n    if x > 0 {\n        x += 1;\n    }";
    assert_eq!(h.text(), format!("{block}\n}}\n"));
    h.keys("\\\\ey();<Tab>");
    let more = " else {\n        y();\n    }";
    assert_eq!(h.text(), format!("{block}{more}\n}}\n"));
}

/// What's after the cursor goes on the line after a template of lines,
/// at its indentation; after Python's, on its last line, a field, where
/// the cursor goes on from the block.
#[test]
fn what_follows_goes_after_the_block() {
    let mut h = editing("a.rs", "    f();\n");
    h.keys("`<F5>ix<Tab>y();<Tab>");
    assert_eq!(h.text(), "    if x {\n        y();\n    }\n    f();\n");
    // At the line's text, its indentation, not where Tab would go.
    let mut h = editing("a.rs", "fn main() {\nf();\n}\n");
    h.keys("xj`<F5>ix<Tab>y();<Tab>");
    assert_eq!(h.text(), "fn main() {\nif x {\n    y();\n}\nf();\n}\n");
    let mut h = editing("a.py", "f()\n");
    h.keys("`<F5>ix<Tab>y()<Tab>z");
    assert_eq!(h.text(), "if x:\n    y()\nzf()\n");
    // Not after one on a line of its own.
    let mut h = editing("a.rs", "a b\n");
    h.keys("`<Right><F5>v");
    assert_eq!(h.text(), "a let name = value; b\n");
}

#[test]
fn templates_nest() {
    // Tab past the inner's last field goes to its end, in the outer's
    // field still; the next Tab goes on to the outer's next.
    let mut h = editing("m.rs", "");
    h.keys("`<F5>iok<Tab><F5>phi<Tab><Enter>x();<Tab>z");
    assert_eq!(h.text(), "if ok {\n    println!(\"hi\");\n    x();\n}z");
}

#[test]
fn go_indents_with_tabs_and_python_ends_blocks_with_tab() {
    let mut h = editing("m.go", "");
    h.keys("`<F5>ix<Tab>y()<Tab>");
    assert_eq!(h.text(), "if x {\n\ty()\n}");
    // Python's last field is the line after the block.
    let mut h = editing("m.py", "");
    h.keys("`<F5>nf<Tab>a<Tab>pass<Tab>x = 1");
    assert_eq!(h.text(), "def f(a):\n    pass\nx = 1");
}

/// New (the user's, 2027-01-01, as other editors' "surround with"): what's
/// selected goes in the template.
#[test]
fn a_template_goes_around_what_s_selected() {
    // Whole lines, in its body a step in, the cursor in its first field.
    let mut h = editing("a.rs", "fn main() {\n    a();\n      b();\n}\n");
    h.keys("xj`<S-Down><S-Down><F5>iok");
    let wrapped = "fn main() {\n    if ok {\n        a();\n          b();\n    }\n}\n";
    assert_eq!(h.text(), wrapped);
    // Undo puts them back as they were, the typing over the placeholder
    // first, and `\` Rubout too.
    h.keys("<Esc>^Z^Z");
    assert_eq!(h.text(), "fn main() {\n    a();\n      b();\n}\n");
    h.keys("^Y^Y");
    assert_eq!(h.text(), wrapped);
    let mut h = editing("a.rs", "a();\n");
    h.keys("`<S-Down><F5>ix<F5>\\177");
    assert_eq!(h.text(), "a();\n");
    // Part of a line, in its first field, the cursor in the next.
    let mut h = editing("a.rs", "");
    h.keys("`y = x > 0<S-Left><S-Left><S-Left><S-Left><S-Left><F5>iz");
    assert_eq!(h.text(), "y = if x > 0 {\n    z\n}");
    // With its only field filled, past it.
    let mut h = editing("a.md", "a word");
    h.keys("`<End><C-S-Left><F5>b!");
    assert_eq!(h.text(), "a **word**!");
}

#[test]
fn a_field_s_placeholder_is_selected() {
    let mut h = editing("m.rs", "");
    let map = "%language Test\n%extensions tst\n%indent_step 4\n%indent_with spaces\n\
               f   for {{item}} in {{iter}} {\n        {{}}\n    }\n";
    h.editor.load_mapping("test.map", map);
    assert!(h.editor.mapping_warnings().is_empty());
    h.files.insert("a.tst".into(), Vec::new());
    h.open("a.tst");
    h.keys("`<F5>fx<Tab><Tab>");
    assert_eq!(h.text(), "for x in iter {\n    \n}");
    h.keys("<S-Tab>v");
    assert_eq!(h.text(), "for x in v {\n    \n}");
}

#[test]
fn no_template_types_the_key() {
    // SPFILES.RAT:30-31: \x with no entry inserts x; plain text has none.
    let mut h = editing("notes.txt", "");
    h.keys("`<F5>i<F5>\\\\<F5>`");
    assert_eq!(h.text(), "i\\`");
    // And in a language, keys it has no template for; either case finds
    // one (MAPPINGS.RAT: the search ignores case), after text with a space.
    let mut h = editing("m.rs", "");
    h.keys("`<F5>j<F5>V");
    assert_eq!(h.text(), "j let name = value;");
}

#[test]
fn cancel_takes_out_a_template() {
    // MAPPINGS.RAT:234-252: \ Rubout, until Return or a cursor move.
    let mut h = editing("m.rs", "");
    h.keys("`ab<F5>ix<Tab>y<F5>\\177");
    assert_eq!(h.text(), "ab");
    // It's done with: Esc leaves insert mode.
    h.keys("^[");
    h.keys("xj");
    assert_eq!(h.text(), "ab");
    let mut h = editing("m.rs", "");
    h.keys("`<F5>ix^M<F5>\\177");
    assert_eq!(h.message(), "Can't cancel mapping!");
    assert_eq!(h.text(), "if x\n {\n    \n}");
}

#[test]
fn templates_follow_the_buffer_s_case() {
    // MAPPINGS.RAT:116-120: upper case, except after \ in the file.
    let mut h = editing("m.rs", "");
    h.keys("b\\^`<F5>v");
    assert_eq!(h.text(), "LET NAME = VALUE;");
}

/// `\/` is the comment in every language, and `\{` the block (the
/// user's, 2027-01-01; the original's `\{` was the comment). A comment
/// after text goes at the line's end, at the comment column
/// (`MAPPINGS.RAT:32-43`, where it went from the cursor); on a blank line
/// at the indent, as any template; before a line's text, on a line of its
/// own above it.
#[test]
fn the_comment_column() {
    let mut h = editing("m.rs", "");
    h.keys("`x<F5>/");
    assert_eq!(h.text(), format!("x{}// ", " ".repeat(39)));
    // From the middle of the text, at its end.
    let mut h = editing("m.rs", "let x = 1;");
    h.keys("`<Right><Right><F5>/note");
    assert_eq!(h.text(), format!("let x = 1;{}// note", " ".repeat(30)));
    // Past the column, a space.
    let long = format!("f({});", "a".repeat(40));
    let mut h = editing("m.rs", &long);
    h.keys("`<End><F5>/");
    assert_eq!(h.text(), format!("{long} // "));
    // C's comment is /* */, and %comment knows it.
    let mut h = editing("m.c", "x;");
    h.keys("`<End><F5>/");
    assert_eq!(h.text(), format!("x;{}/*  */", " ".repeat(38)));
    // A blank line: at the indent.
    let mut h = editing("m.rs", "fn main() {\n    f();\n\n}");
    h.keys("xjxj`<F5>/note");
    assert_eq!(h.text(), "fn main() {\n    f();\n    // note\n}");
    // Before a line's text: above it.
    let mut h = editing("m.rs", "fn main() {\n    f();\n}");
    h.keys("xj`<F5>/note");
    assert_eq!(h.text(), "fn main() {\n    // note\n    f();\n}");
    // Python's too, and the block is \{ there as well.
    let mut h = editing("m.py", "");
    h.keys("`x = 1<F5>/note");
    assert_eq!(h.text(), format!("x = 1{}# note", " ".repeat(35)));
    let mut h = editing("m.py", "");
    h.keys("`while x<F5>{f()");
    assert_eq!(h.text(), "while x:\n    f()\n");
    let mut h = editing("m.rs", "");
    h.keys("`loop<F5>{f();");
    assert_eq!(h.text(), "loop {\n    f();\n}");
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
    h.keys("`<F5>ix^[^[bmcobol^M");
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
    h2.keys("`<F5>ix<Tab>y");
    assert_eq!(h2.text(), "if x:\n    y\n");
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

/// New (the user's, 2027-01-01): `\` has a menu of what can follow, as a
/// key that begins longer sequences has.
#[test]
fn backslash_has_a_menu_of_templates() {
    let mut h = editing("m.rs", "");
    h.keys("`\\\\");
    let screen = h.screen();
    for row in [
        "Template (\\)",
        "A backslash",
        "if condition { …",
        "struct Name { …",
    ] {
        assert!(screen.contains(row), "{row}: {screen}");
    }
    // A key after it goes on as without it, and the menu goes.
    h.keys("r");
    assert_eq!(h.text(), "return ");
    assert!(!h.screen().contains("Template"));
    // Esc closes it, forgetting the `\`; picking an entry types its key.
    h.keys("\\\\<Esc>x\\\\<Down><Down><Down><Down><Down>^M");
    assert_eq!(h.text(), "return x if condition {\n    \n}");
}

/// On a blank line a template starts where Tab would go, or at the cursor
/// if further; where blocks end by indentation (`%blocks_by_indentation`,
/// Python's), at the cursor (the user's, 2027-01-01).
#[test]
fn a_template_on_a_blank_line_goes_to_the_indent() {
    // An empty line in a body, at column 0: in the body.
    let mut h = editing("m.rs", "fn main() {\n    f();\n\n}");
    h.keys("xjxj`\\\\iok");
    assert_eq!(
        h.text(),
        "fn main() {\n    f();\n    if ok {\n        \n    }\n}"
    );
    // Past it, at the cursor.
    let mut h = editing("m.rs", "fn main() {\n    f();\n\n}");
    h.keys("xjxj`      \\\\iok");
    assert_eq!(
        h.text(),
        "fn main() {\n    f();\n      if ok {\n          \n      }\n}"
    );
    // Python, after a block: at the cursor, so `else:` goes under its `if`.
    let mut h = editing("m.py", "if a:\n    f()\n");
    h.keys("xjxj`\\\\e");
    assert_eq!(h.text(), "if a:\n    f()\nelse:\n    \n");
}

/// A template over a selection that has no field for it (the user's,
/// 2027-01-01), and one over more than one line, whole or not, which is
/// taken as whole lines: a comment over lines comments each, as `toggle_comment`;
/// over part of a line, around it in place where the language has a
/// closing, else the line; a one-line template over one line takes its
/// text, over several it's refused.
#[test]
fn templates_over_selections_without_a_field_for_them() {
    let body = "fn m() {\n    f();\n    g();\n}\n";
    let part = "<Right><Right><Right><Right><S-Right><S-Right><S-Right><S-Right><S-Right>";
    for (name, text, keys, want) in [
        (
            "m.rs",
            body,
            "xj<S-Down><S-Down>`<F5>/",
            "fn m() {\n    // f();\n    // g();\n}\n",
        ),
        (
            "m.py",
            "f()\ng()\n",
            "<S-Down><S-Down>`<F5>/",
            "# f()\n# g()\n",
        ),
        ("m.rs", body, "xj<S-Down><S-Down>`<F5>v", body),
        // Over lines, whole or not, as whole lines.
        (
            "m.rs",
            body,
            "xj<Right><Right><Right><Right><Right><S-Down><S-Right>`<F5>ix",
            "fn m() {\n    if x {\n        f();\n        g();\n    }\n}\n",
        ),
        (
            "m.rs",
            body,
            "xj<Right><Right><Right><Right><Right><S-Down>`<F5>/",
            "fn m() {\n    // f();\n    // g();\n}\n",
        ),
        (
            "m.rs",
            body,
            "xj<S-Down>`<F5>r",
            "fn m() {\n    return f();\n    g();\n}\n",
        ),
        ("m.rs", body, "xj<S-Down>`<F5>r^Z", body),
        (
            "m.rs",
            "x = a + b;\n",
            &format!("{part}`<F5>/"),
            "x = /* a + b */;\n",
        ),
        (
            "m.md",
            "x a + b\n",
            "<Right><Right><S-Right><S-Right><S-Right><S-Right><S-Right>`<F5>/",
            "x <!-- a + b -->\n",
        ),
        (
            "m.py",
            "x = a + b\n",
            &format!("{part}`<F5>/"),
            "# x = a + b\n",
        ),
    ] {
        let mut h = editing(name, text);
        h.keys(keys);
        assert_eq!(h.text(), want, "{name} {keys}");
    }
    let mut h = editing("m.rs", body);
    h.keys("xj<S-Down><S-Down>`<F5>v");
    assert!(
        h.message().contains("no place for lines"),
        "{}",
        h.message()
    );
}

/// The fields are faint, as where searches look, an empty one on the
/// character after it; the one the cursor is in, empty, is drawn as a
/// space selected, as one with text is (the user's, 2027-01-01).
#[test]
fn the_empty_field_the_cursor_is_in_looks_selected() {
    let styled = |h: &Harness, row: usize, scope: bool| {
        h.editor.render().rows[row]
            .spans
            .iter()
            .any(|s| match scope {
                true => matches!(s.style, zilch_core::Style::SearchScope(_)),
                false => s.style == zilch_core::Style::Selected,
            })
    };
    let mut h = editing("m.rs", "");
    h.keys("`<F5>i");
    // The condition selected; the body faint.
    assert!(styled(&h, 0, false) && styled(&h, 1, true) && !styled(&h, 1, false));
    h.keys("<Tab>");
    assert!(!styled(&h, 0, false) && styled(&h, 1, false));
}

/// A field the cursor has come to, as it came to it, is a block: Delete
/// and Backspace take it out, placeholder and field, and nothing around
/// it, and Tab goes past it; once it's typed in, they're as ever (the
/// user's, 2027-01-01).
#[test]
fn delete_takes_out_a_field_as_it_came() {
    for (name, keys, want) in [
        // The spaces stay, the cursor between them.
        ("m.rs", "`<F5>i<Delete>ok", "if ok {\n    \n}"),
        ("m.rs", "`<F5>i<Backspace><Tab>x", "if  {\n    x\n}"),
        (
            "m.py",
            "`<F5>tf()<Tab><Delete><Tab>g()",
            "try:\n    f()\nexcept :\n    g()\n",
        ),
        // An empty one: the field alone; then Delete is Delete again.
        (
            "m.rs",
            "`<F5>nf<Tab><Tab><Delete><Tab>x",
            "fn f() {\n    x\n}",
        ),
        (
            "m.rs",
            "`<F5>i<Tab><Delete><Delete>",
            "if condition {\n    }",
        ),
        // Shift+Tab goes past it too.
        (
            "m.rs",
            "`<F5>f<Tab><Delete><S-Tab>x",
            "for x in  {\n    \n}",
        ),
        // Typed in, Backspace is Backspace: the third takes a space.
        (
            "m.rs",
            "`<F5>iab<Backspace><Backspace><Backspace>",
            "if {\n    \n}",
        ),
    ] {
        let mut h = editing(name, "");
        h.keys(keys);
        assert_eq!(h.text(), want, "{keys}");
    }
    // Taken out, it's no longer drawn, nor counted.
    let mut h = editing("m.rs", "");
    h.keys("`<F5>f<Delete>");
    assert_eq!(h.message(), "Tab: next field (2 more), Esc: done.");
}

/// Tab past a placeholder left as it is stops selecting it: typing goes in
/// the next field, empty or at the end (the user's, 2027-01-01).
#[test]
fn tab_past_a_placeholder_deselects_it() {
    for (keys, text) in [
        ("`\\\\i<Tab>x", "if condition {\n    x\n}"),
        ("`\\\\f<Tab><Tab>x", "for item in items {\n    x\n}"),
        ("`\\\\v<Tab><Tab>x", "let name = value;x"),
        ("`\\\\i<Tab><S-Tab><Tab>x", "if condition {\n    x\n}"),
    ] {
        let mut h = editing("m.rs", "");
        h.keys(keys);
        assert_eq!(h.text(), text, "{keys}");
    }
}

/// Whole programs typed with templates (the user's, 2027-01-01): each
/// Tab past a template's last field goes to its end, still in the field
/// of the one it's in, and Tab from the line after a Python block takes
/// that line out, going on to the next field.
#[test]
fn a_python_program_from_templates() {
    let mut h = editing("s.py", "");
    h.keys("`\\\\@random<Enter><Enter><Enter>");
    h.keys("\\\\lDeck<Tab>");
    h.keys("\\\\n__init__<Tab>self, cards<Tab>self.cards = cards<Tab><Enter>");
    h.keys("\\\\ndeal<Tab>self<Tab>\\\\iself.cards<Tab>\\\\rself.cards.pop()<Tab>");
    h.keys("\\\\e\\\\rNone<Tab><Tab><Tab>");
    h.keys("<Enter><Enter>\\\\ntotal<Tab>hand<Tab>result = 0<Enter>");
    h.keys("\\\\fcard<Tab>hand<Tab>result += card<Tab>\\\\rresult<Tab>");
    h.keys("<Enter><Enter>\\\\m");
    h.keys("deck = Deck([2, 3, 4])<Enter>\\\\xdeck.cards<Tab>");
    h.keys("\\\\t\\\\pdeck.deal()<Tab><Tab>IndexError<Tab>\\\\b<Tab><Tab>");
    h.keys("\\\\ptotal([2, 3])<Tab>");
    let program = r#"import random


class Deck:
    def __init__(self, cards):
        self.cards = cards

    def deal(self):
        if self.cards:
            return self.cards.pop()
        else:
            return None


def total(hand):
    result = 0
    for card in hand:
        result += card
    return result


if __name__ == "__main__":
    deck = Deck([2, 3, 4])
    while deck.cards:
        try:
            print(deck.deal())
        except IndexError:
            break
    print(total([2, 3]))"#;
    assert_eq!(h.text(), program);
}

#[test]
fn a_rust_program_from_templates() {
    let mut h = editing("s.rs", "");
    h.keys("`\\\\@std::collections::HashMap;<Enter><Enter>");
    h.keys("\\\\sCounter<Tab>counts: HashMap<String, u32>,<Tab><Enter><Enter>");
    h.keys("\\\\tCounter<Tab>\\\\nadd<Tab>&mut self, word: &str<Tab><Tab>");
    h.keys("\\\\vn<Tab>self.counts.entry(word.to_string()).or_insert(0)<Tab>");
    h.keys("<Enter>*n += 1;<Tab><Tab><Enter><Enter>");
    h.keys("\\\\nmain<Tab><Tab><Tab>\\\\vmut count<Tab>0<Tab><Enter>\\\\l");
    h.keys("count += 1;<Enter>\\\\icount == 3<Tab>\\\\pthree<Tab><Enter>\\\\c<Tab>");
    h.keys("\\\\zcount > 5<Tab>\\\\b<Tab><Enter>");
    h.keys("\\\\fi<Tab>0..count<Tab>\\\\p{i}<Tab><Tab><Tab><Tab>");
    let program = r#"use std::collections::HashMap;

struct Counter {
    counts: HashMap<String, u32>,
}

impl Counter {
    fn add(&mut self, word: &str) {
        let n = self.counts.entry(word.to_string()).or_insert(0);
        *n += 1;
    }
}

fn main() {
    let mut count = 0;
    loop {
        count += 1;
        if count == 3 {
            println!("three");
            continue;
        } else if count > 5 {
            break;
        }
        for i in 0..count {
            println!("{i}");
        }
    }
}"#;
    assert_eq!(h.text(), program);
}
