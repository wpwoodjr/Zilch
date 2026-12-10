//! Bindings files in Markdown, which are their own help (plan section 3.6).

mod harness;
use harness::Harness;

const SMALL: &str = include_str!("fixtures/small.md");
const SMALL_USER: &str = include_str!("fixtures/small-user.md");

fn with(name: &str, source: &str, text: &str) -> Harness {
    let mut h = Harness::new(40, 12, text);
    h.editor.load_markdown_bindings(name, source);
    h
}

#[test]
fn the_small_set_moves_and_types() {
    let mut h = with("small.md", SMALL, "one\ntwo\nthree\n");
    assert!(
        h.editor.binding_warnings().is_empty(),
        "{:?}",
        h.editor.binding_warnings()
    );
    h.keys("<Down><Right><Right>");
    assert_eq!(h.cursor(), (2, 1));
    // i types until Esc; Return in insert mode starts a new line.
    h.keys("iXY^M^[");
    assert_eq!(h.text(), "one\ntwXY\no\nthree\n");
    // Nothing else is bound: the original's j does nothing.
    h.keys("j");
    assert_eq!(h.bells, 1);
    assert_eq!(h.text(), "one\ntwXY\no\nthree\n");
}

#[test]
fn the_users_copy_changes_keys() {
    let mut h = with("small-user.md", SMALL_USER, "one\ntwo\n");
    assert!(
        h.editor.binding_warnings().is_empty(),
        "{:?}",
        h.editor.binding_warnings()
    );
    h.keys("i");
    assert_eq!(h.cursor(), (3, 0));
    h.keys("k");
    assert_eq!(h.cursor(), (0, 0));
    // Esc starts typing, and Esc again stops.
    h.keys("^[ab^[i");
    assert_eq!(h.text(), "abone\ntwo\n");
    assert_eq!(h.cursor(), (5, 0));
}

#[test]
fn help_is_the_file_with_keys_and_descriptions() {
    let h = with("small-user.md", SMALL_USER, "");
    let help = h.editor.help_markdown();
    let (mine, unbound) = help.split_once("## Unbound commands").unwrap();
    assert!(!mine.contains("%mode"), "{mine}");
    assert!(!mine.contains("{{"), "{mine}");
    assert!(!mine.contains("## Errors"), "{mine}");
    // A description of its own, and one from the reference.
    assert!(
        mine.contains("| `i` | To the end of the line, where I usually want to type. |"),
        "{mine}"
    );
    assert!(
        mine.contains("| `Down` | Down a line, to its start"),
        "{mine}"
    );
    assert!(
        mine.contains("| Any character | Goes into the text. |"),
        "{mine}"
    );
    assert!(
        mine.contains("| `Esc` | Start typing; Esc again comes back. |"),
        "{mine}"
    );
    // Unbound commands are listed by name, under the reference's headings.
    assert!(unbound.contains("### Moving the cursor"), "{unbound}");
    assert!(unbound.contains("| `goto_end_of_file` | The very end of the file. |"));
    assert!(!unbound.contains("`next_line`"), "{unbound}");
    assert!(!unbound.contains("`end_of_line`"), "{unbound}");
}

#[test]
fn help_shows_the_file_loaded() {
    let mut h = with("small.md", SMALL, "one\n");
    h.keys("?");
    let screen = h.screen();
    assert!(screen.contains("A small editor"), "{screen}");
    assert!(screen.contains("Control mode"), "{screen}");
}

#[test]
fn problems_are_errors_at_the_top_of_help() {
    let source = "\
%mode control
%colour red

| Keys | |
|---|---|
| {{next_line j <Down> <Down>}} | |
| {{previous_line k}} | |
| {{redraw j}} | |
| {{help k}} | |
| {{no_such_thing x}} | |
| {{exit}} | |
| {{undo <Escape>}} | |
| {{split_window w}} | |
| {{visit_file wv}} | |

%mode sideways
";
    let h = with("mine.md", source, "");
    let errors = h.editor.binding_warnings().join("\n");
    for e in [
        "mine.md:2: unknown directive: %colour",
        "mine.md:6: `j` for next_line is bound again to redraw",
        "mine.md:7: `k` for previous_line is bound again to help",
        "mine.md:10: unknown command: no_such_thing",
        "mine.md:11: no keys for exit",
        "mine.md:12: unknown key <Escape> for undo",
        "mine.md:13: `w` for split_window begins a longer key sequence, so it's never reached",
        "mine.md:16: unknown mode: sideways",
    ] {
        assert!(errors.contains(e), "{e}\nnot in\n{errors}");
    }
    let help = h.editor.help_markdown();
    assert!(help.starts_with("## Errors"), "{help}");
    let (_, mine) = help.split_once("| Keys | |").unwrap();
    let mine = mine.split("## Unbound").next().unwrap();
    // A row keeps the keys it didn't lose, each shown once; a row with none
    // left goes.
    assert!(mine.contains("| `Down` | Down a line"), "{mine}");
    assert!(!mine.contains("Up a line"), "{mine}");
    assert!(mine.contains("| `j` | Redraw the screen. |"), "{mine}");
    assert!(!mine.contains("Split the window"), "{mine}");
    assert!(
        mine.contains("| `wv` | Visit a file in a new window. |"),
        "{mine}"
    );
}

#[test]
fn keys_are_separated_by_spaces_and_code_blocks_are_not_read() {
    let source = "\
%mode control

{{next_character \\40 l}} and {{previous_character h}}

```
{{goto_end_of_file e}}
%mode insert
```

{{goto_beginning_of_file g}}

%mode running
| {{interrupt ^C}} | |
%mode prompt
{{exit_prompt_mode ^M}}
";
    let mut h = with("mine.md", source, "abc\n");
    assert!(
        h.editor.binding_warnings().is_empty(),
        "{:?}",
        h.editor.binding_warnings()
    );
    h.keys(" l");
    assert_eq!(h.cursor(), (2, 0));
    h.keys("e");
    assert_eq!(h.bells, 1);
    // g is still bound in control mode, after the code block.
    h.keys("g");
    assert_eq!(h.cursor(), (0, 0));
    let help = h.editor.help_markdown();
    assert!(help.contains("`Space` or `l` and `h`"), "{help}");
    assert!(help.contains("{{goto_end_of_file e}}"), "{help}");
}

#[test]
fn prompts_must_have_keys_and_so_must_modes_a_file_starts() {
    let errors = |source: &str| {
        let h = with("mine.md", source, "");
        h.editor.binding_warnings().join("\n")
    };
    let e = errors("%mode control\n{{next_line j}}\n");
    assert!(e.contains("mine.md: no keys for prompts"), "{e}");
    assert!(!e.contains("query replace"), "{e}");
    assert!(!e.contains("calculator"), "{e}");
    let e = errors(
        "%mode control\n{{query_replace_string c}} {{enter_calc_mode ^N}}\n%mode running\n{{interrupt ^C}}\n%mode prompt\n{{exit_prompt_mode ^M}}\n",
    );
    assert!(!e.contains("prompts"), "{e}");
    assert!(e.contains("mine.md: no keys for query replace"), "{e}");
    assert!(e.contains("mine.md: no keys for the calculator"), "{e}");
}

#[test]
fn keys_from_a_range_can_be_taken_without_an_error() {
    let source = "\
%mode control
%mode running
| {{interrupt ^C}} | |
%mode prompt
| {{pr_self_insert \\1-\\177\\|Any character}} | |
| {{exit_prompt_mode ^M}} | |
| {{pr_abort ^G}} | |
";
    let h = with("mine.md", source, "");
    assert!(
        h.editor.binding_warnings().is_empty(),
        "{:?}",
        h.editor.binding_warnings()
    );
    let help = h.editor.help_markdown();
    assert!(
        help.contains("| Any character | Type the key as it is. |"),
        "{help}"
    );
    assert!(help.contains("| `Return` | Give the answer. |"), "{help}");
}

#[test]
fn the_small_set_answers_questions() {
    let mut h = with("small.md", SMALL, "one\n");
    h.keys("iX^[^M");
    let asked = h.message();
    assert!(!h.exited, "{asked}");
    // ^G aborts the question; Return then y answers it.
    h.keys("^G");
    assert!(!h.exited);
    h.keys("^My^M");
    assert!(h.exited, "{asked} / {}", h.message());
    assert_eq!(h.files["test.txt"], b"Xone\n");
}

#[test]
fn the_default_set_saves_with_ctrl_s() {
    let default = zilch_core::md_bindings::built_in("default").expect("default");
    let mut h = with("default", default, "one\n");
    assert!(
        h.editor.binding_warnings().is_empty(),
        "{:?}",
        h.editor.binding_warnings()
    );
    // ^T no longer writes in control mode.
    h.keys("`a`^T");
    assert_eq!(h.bells, 1);
    assert_eq!(h.files["test.txt"], b"one\n");
    h.keys("^S");
    assert_eq!(h.files["test.txt"], b"aone\n");
    // In insert mode too, without leaving it.
    h.keys("`b^Sc`");
    assert_eq!(h.files["test.txt"], b"abone\n");
    assert_eq!(h.text(), "abcone\n");
    let help = h.editor.help_markdown();
    assert!(
        help.contains("| `^S` | Write the current file. |"),
        "{help}"
    );
}

#[test]
fn zilch_starts_with_the_default_set() {
    let e = zilch_core::Editor::new(80, 24);
    let help = e.help_markdown();
    assert!(help.contains("the `default` bindings"), "{help}");
}

#[test]
fn buffers_start_in_the_first_mode_named() {
    let source = "\
%mode 7
| {{enter_insert_mode i}} | |
%mode insert
| {{in_self_insert a-z}} | |
| {{mode_7 ^[}} | |
%mode running
| {{interrupt ^C}} | |
%mode prompt
| {{exit_prompt_mode ^M}} | |
";
    let mut h = with("mine.md", source, "x\n");
    assert!(
        h.editor.binding_warnings().is_empty(),
        "{:?}",
        h.editor.binding_warnings()
    );
    h.keys("iab^[");
    assert_eq!(h.text(), "abx\n");
    // A map Zilch enters by itself can't be the first.
    let h = with(
        "bad.md",
        "%mode prompt\n| {{exit_prompt_mode ^M}} | |\n%mode running\n{{interrupt ^C}}\n",
        "",
    );
    let e = h.editor.binding_warnings().join("\n");
    assert!(e.contains("so it can't be prompt"), "{e}");
    let h = with(
        "bad.md",
        "%mode running\n{{interrupt ^C}}\n%mode prompt\n| {{exit_prompt_mode ^M}} | |\n",
        "",
    );
    let e = h.editor.binding_warnings().join("\n");
    assert!(e.contains("so it can't be running"), "{e}");
}

/// Map 5, readonly: views start in it when the bindings have it, and can't
/// leave it; a file can be put in it and taken out again.
#[test]
fn readonly_mode() {
    let default = zilch_core::md_bindings::built_in("default").expect("default");
    let mine = format!(
        "{default}\n%mode control\n| {{{{enter_readonly_mode <F9>}}}} | |\n\
         %mode readonly\n| {{{{exit_readonly_mode <F9>}}}} | |\n"
    );
    let mut h = with("mine", &mine, "one\ntwo\n");
    assert!(
        h.editor.binding_warnings().is_empty(),
        "{:?}",
        h.editor.binding_warnings()
    );
    // Help is in readonly mode: no insert mode, no pasting, no leaving it.
    h.keys("?`");
    assert_eq!(h.message(), "` isn't bound to anything.");
    h.paste("x");
    assert_eq!(h.message(), "Paste isn't bound to anything.");
    h.keys("<F9>");
    assert_eq!(h.message(), "Help can't be changed.");
    // Return leaves it, back to control mode in the file.
    h.keys("^M`a`");
    assert_eq!(h.text(), "aone\ntwo\n");
    // The file in readonly mode, and out again.
    h.keys("<F9>`");
    assert_eq!(h.message(), "` isn't bound to anything.");
    h.keys("j<F9>`b`");
    assert_eq!(h.text(), "aone\nbtwo\n");
}

/// og-zilch has no map 5: views stay in control mode, as in the original.
#[test]
fn without_a_readonly_map_views_are_in_the_first_map() {
    let mut h = Harness::new(40, 12, "one\n");
    h.keys("?j");
    assert_eq!(h.cursor().1, 1);
    // Control mode's keys: insert mode can be entered, though help can't be
    // changed.
    h.keys("`");
    assert!(
        h.rows().iter().any(|r| r.starts_with("<I> ")),
        "{:?}",
        h.rows()
    );
    h.keys("x");
    assert_eq!(h.message(), "Help can't be changed.");
    h.keys("`^M");
    assert_eq!(h.text(), "one\n");
}

/// `%mode` with several maps binds the rows after it in each, shown once in
/// help; a clash in one of them names the map.
#[test]
fn a_mode_line_can_name_several_maps() {
    let source = "\
%mode control readonly
| {{next_line j}} | |
| {{enter_readonly_mode r}} | |
%mode readonly
| {{exit_readonly_mode r}} | |
%mode control
| {{enter_insert_mode i}} | |
%mode insert
| {{in_self_insert a-z}} | |
| {{mode_0 ^[}} | |
%mode running
| {{interrupt ^C}} | |
%mode prompt
| {{exit_prompt_mode ^M}} | |
";
    let mut h = with("mine.md", source, "one\ntwo\nthree\n");
    let e = h.editor.binding_warnings().join("\n");
    assert_eq!(
        e,
        "mine.md:3: `r` for enter_readonly_mode in readonly is bound again to exit_readonly_mode"
    );
    // j in control, and in readonly.
    h.keys("jrjr");
    assert_eq!(h.cursor(), (0, 2));
    h.keys("ix^[");
    assert_eq!(h.text(), "one\ntwo\nxthree\n");
    // Help shows the shared row once, with its key.
    let help = h.editor.help_markdown();
    assert_eq!(help.matches("| `j` |").count(), 1, "{help}");
}

/// default's readonly mode has control mode's keys, except those that change
/// the text.
#[test]
fn readonly_has_controls_keys_that_dont_change_text() {
    let default = zilch_core::md_bindings::built_in("default").expect("default");
    let mut h = with("default", default, "one\ntwo\n");
    h.keys("?");
    // Windows: split, and back to one.
    h.keys("wh");
    assert!(!h.message().contains("isn't bound"), "{}", h.message());
    h.keys("wo");
    // The calculator, which doesn't change the text, and back.
    h.keys("xc1^Q");
    assert!(!h.message().contains("isn't bound"), "{}", h.message());
    // Editing keys aren't bound.
    for k in ["^Z", "c", "^U", "\\177", "wr"] {
        h.keys(k);
        assert_eq!(
            h.message(),
            format!("{k} isn't bound to anything.").replace("\\177", "Rubout")
        );
    }
}
