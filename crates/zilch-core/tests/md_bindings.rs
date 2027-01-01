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
| {{udk_N q}} | |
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
        "mine.md:17: udk_N needs keys that end in a digit",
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
        mine.contains("| `wv` | Visit a file in a new window"),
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
fn comments_are_not_read_or_shown() {
    let source = "\
// %mode sideways
%mode control

## Moving

| | |
|---|---|
| {{next_character l}} | |
// Not {{previous_character l}}, nor {{no_such_thing x}}.
| {{previous_character h}} | See http://example.com // there. |

```
// In a code block, shown.
```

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
    h.keys("l");
    assert_eq!(h.cursor(), (1, 0));
    let help = h.editor.help_markdown();
    assert!(!help.contains("%mode sideways"), "{help}");
    assert!(!help.contains("// Not"), "{help}");
    // The table goes on without a gap.
    assert!(
        help.contains(
            "| `l` | Forward one character. |\n| `h` | See http://example.com // there. |"
        ),
        "{help}"
    );
    assert!(help.contains("// In a code block, shown."), "{help}");
}

#[test]
fn prompts_must_have_keys_and_so_must_modes_a_file_starts() {
    let errors = |source: &str| {
        let h = with("mine.md", source, "");
        h.editor.binding_warnings().join("\n")
    };
    let e = errors("%mode control\n{{next_line j}}\n");
    assert!(e.contains("mine.md: no keys for prompts"), "{e}");
    assert!(!e.contains("calculator"), "{e}");
    let e = errors(
        "%mode control\n{{enter_calc_mode ^N}}\n%mode running\n{{interrupt ^C}}\n%mode prompt\n{{exit_prompt_mode ^M}}\n",
    );
    assert!(!e.contains("prompts"), "{e}");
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
    assert!(help.contains("| `Enter` | Give the answer. |"), "{help}");
}

#[test]
fn the_small_set_answers_questions() {
    let mut h = with("small.md", SMALL, "one\n");
    h.keys("iX^[^M");
    let asked = h.message();
    assert!(!h.exited, "{asked}");
    // ^G aborts the question; Enter then y answers it.
    h.keys("^G");
    assert!(!h.exited);
    h.keys("^My^M");
    assert!(h.exited, "{asked} / {}", h.message());
    assert_eq!(h.files["test.txt"], b"Xone\n");
}

/// ^S saves, in control mode and in insert mode without leaving it.
#[test]
fn ctrl_s_saves() {
    let mut h = Harness::new(40, 12, "one\n");
    h.keys("`a<Esc>^S");
    assert_eq!(h.files["test.txt"], b"aone\n");
    h.keys("`b^Sc<Esc>");
    assert_eq!(h.files["test.txt"], b"abone\n");
    assert_eq!(h.text(), "abcone\n");
    let help = h.editor.help_markdown();
    assert!(help.contains("| `^S` |"), "{help}");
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

/// Map 5, readonly: a file can be put in it and taken out again. Help and
/// the buffer list have map 8, `view`, much the same.
#[test]
fn readonly_mode() {
    let mut h = Harness::new(40, 12, "one\ntwo\n");
    h.bind_markdown(
        "%mode control\n| {{enter_readonly_mode <F9>}} | |\n\
         %mode readonly\n| {{exit_readonly_mode <F9>}} | |\n",
    );
    // Help has a map like it: no insert mode, no pasting, no leaving it.
    let help = "Can't be changed; q, Esc or Enter closes help.";
    h.keys("<F1>`");
    assert_eq!(h.message(), help);
    h.paste("x");
    assert_eq!(h.message(), help);
    h.keys("<F9>");
    assert_eq!(h.message(), "F9 isn't bound to anything.");
    // Closing it is back to control mode in the file.
    h.keys("q`a<Esc>");
    assert_eq!(h.text(), "aone\ntwo\n");
    // The file in readonly mode, and out again.
    // Its message names the key, the first bound.
    h.keys("<F9>`");
    assert_eq!(h.message(), "test.txt is in readonly mode; F9 leaves it.");
    h.keys("xj<F9>`b<Esc>");
    assert_eq!(h.text(), "aone\nbtwo\n");
    assert!(!h.screen().contains("Save file"));
}

/// Help and the buffer list are in the map that says `views`, or with none
/// that does, the readonly one, as previews always are.
#[test]
fn views_have_their_own_map() {
    let source = |views: &str| {
        format!(
            "%define 0 control\n%define 5 readonly nowrite\n{views}\n\
             %mode control\n{{{{help ?}}}} {{{{list_buffers l}}}} {{{{preview p}}}}\n\
             %mode readonly\n{{{{close_view q}}}} {{{{redraw a}}}}\n"
        )
    };
    let own = source("%define 8 look views\n%mode look\n{{close_view z}}");
    for (bindings, close, other) in [(own, "z", "q"), (source(""), "q", "z")] {
        let mut h = with("mine.md", &bindings, "# one\n");
        for show in ["?", "l"] {
            h.keys(show);
            h.keys(other);
            assert_eq!(h.message(), format!("{other} isn't bound to anything."));
            h.paste("x");
            h.keys(close);
            assert_eq!(h.text(), "# one\n");
        }
    }
}

/// A file with no `nowrite` map: views are in the first map, and `exit`
/// leaves them rather than exiting Zilch, having no other key for it.
#[test]
fn without_a_readonly_map_views_are_in_the_first_map() {
    let mut h = with("small.md", SMALL, "one\n");
    h.keys("?<Down>");
    assert_eq!(h.cursor().1, 1);
    // Control mode's keys: insert mode can be entered, though help can't be
    // changed.
    h.keys("i");
    assert!(
        h.rows().iter().any(|r| r.starts_with("<I> ")),
        "{:?}",
        h.rows()
    );
    h.keys("x");
    assert_eq!(h.message(), "Help can't be changed.");
    h.keys("^[^M");
    assert!(!h.exited);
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

/// Readonly mode has control mode's keys, except those that change the
/// text, which say so.
#[test]
fn readonly_has_controls_keys_that_dont_change_text() {
    let mut h = Harness::new(40, 12, "one\ntwo\n");
    h.keys("<F1>");
    // Windows: split, and back to one.
    h.keys("wh");
    assert!(!h.message().contains("isn't bound"), "{}", h.message());
    assert_eq!(h.mode_line_rows().len(), 2);
    h.keys("wo");
    assert_eq!(h.mode_line_rows().len(), 1);
    // The calculator, which doesn't change the text, and back.
    h.keys("oc1<Esc>");
    assert!(!h.message().contains("isn't bound"), "{}", h.message());
    // Editing keys say how to leave.
    for k in ["^Z", "c", "^U", "<Backspace>"] {
        h.keys(k);
        assert_eq!(
            h.message(),
            "Can't be changed; q, Esc or Enter closes help.",
            "{k}"
        );
    }
}

/// `%define`: a map's name and settings, checked.
#[test]
fn define_lines_are_checked() {
    let errors = |source: &str| {
        let h = with("mine.md", source, "");
        h.editor.binding_warnings().join("\n")
    };
    let e = errors(
        "%define 1 typing\n%define 3 prompt nowrite\n%define 8 eight loud\n%define 7 edit\n\
         %define 7 edit\n%define 8 control\n%define 9 mine exit=nowhere\n%define 11 big\n",
    );
    for want in [
        "mine.md:1: map 1 is called insert, not typing",
        "mine.md:2: prompt takes no settings but cursor=",
        "mine.md:3: %define: unknown setting loud",
        "mine.md:5: map 7 is defined twice",
        "mine.md:6: %define: control is another map's name",
        "mine.md:7: %define: exit to an unknown map: nowhere",
        "mine.md:8: %define: no map 11",
    ] {
        assert!(e.contains(want), "{want}\nnot in\n{e}");
    }
}

/// A map of your own, named and set up by `%define`, as map 7 of the new
/// default will be.
#[test]
fn a_defined_map_has_its_settings() {
    let source = "\
%define 7 edit indicator=<E> cursor=bar
%mode edit
{{in_self_insert \\40-~}} {{previous_character <Left>}} {{undo ^Z}} {{mode_0 ^[}}
%mode control
{{mode_7 i}}
";
    let mut h = with("mine.md", source, "\n");
    assert!(
        h.rows().iter().any(|r| r.starts_with("<E> test.txt")),
        "{:?}",
        h.rows()
    );
    assert_eq!(h.editor.cursor_shape(), zilch_core::CursorShape::Bar);
    // A run of typing is one undo step; moving ends it.
    h.keys("abc<Left>de");
    assert_eq!(h.text(), "abdec\n");
    h.keys("^Z");
    assert_eq!(h.text(), "abc\n");
    h.keys("^Z");
    assert_eq!(h.text(), "\n");
    // Map 0 isn't defined: the terminal's cursor, no indicator.
    h.keys("^[");
    assert_eq!(h.editor.cursor_shape(), zilch_core::CursorShape::Default);
    assert!(
        h.rows().iter().any(|r| r.starts_with("test.txt")),
        "{:?}",
        h.rows()
    );
}

/// `nowrite`: commands can't change the text; help starts in the first
/// such map.
#[test]
fn a_nowrite_map_refuses_edits() {
    let source = "\
%define 8 look nowrite
%mode control
{{in_self_insert a-z}} {{mode_8 ^L}} {{mode_0 ^K}} {{help ?}} {{exit ^M}}
%mode look
{{in_self_insert a-z}} {{mode_0 ^K}} {{exit ^M}}
";
    let mut h = with("mine.md", source, "one\n");
    h.keys("x");
    assert_eq!(h.text(), "xone\n");
    h.keys("^Ly");
    assert_eq!(h.text(), "xone\n");
    assert_eq!(h.message(), "The text can't be changed in look mode.");
    h.keys("^Kz");
    assert_eq!(h.text(), "xzone\n", "the cursor stayed put");
    // Help is in look mode, and can't leave it for control mode.
    h.keys("?");
    h.keys("q");
    assert_eq!(h.message(), "Help can't be changed.");
}

/// `exit=previous`: back to the map the buffer came from; one that began in
/// the map stays.
#[test]
fn exit_previous_goes_back_where_the_buffer_came_from() {
    let source = "\
%define 5 readonly nowrite indicator=<R> exit=previous
%define 7 edit
%mode readonly
{{exit_readonly_mode ^Q}} {{mode_7 ^E}}
%mode edit
{{in_self_insert a-z}} {{enter_readonly_mode ^R}}
";
    let mut h = with("mine.md", source, "one\n");
    assert!(
        h.rows().iter().any(|r| r.starts_with("<R> test.txt")),
        "{:?}",
        h.rows()
    );
    h.keys("^Q");
    assert_eq!(h.message(), "Nowhere to go back to.");
    h.keys("^Ea^R^Qb");
    assert_eq!(h.text(), "abone\n");
}

/// Enter in readonly mode leaves help, and opens the buffer on the buffer
/// list's line.
#[test]
fn return_in_readonly_mode_leaves_views() {
    let mut h = Harness::new(40, 12, "one\n");
    h.keys("<F1>");
    assert_ne!(h.rows()[0], "one");
    h.keys("^M");
    assert_eq!(h.rows()[0], "one", "help closed");
    h.keys("^P");
    assert!(h.screen().contains("test.txt"), "{}", h.screen());
    h.keys("^M");
    assert_eq!(h.rows()[0], "one", "the list closed");
    assert!(!h.screen().contains("Save file"));
}

/// `Alt+Z b r` puts a file in readonly mode and takes it out again, to
/// control mode; `q`, which closes help, exits Zilch in a file, as in
/// less, asking about changes; in help it only closes that.
#[test]
fn readonly_mode_from_the_file_menu() {
    let mut h = Harness::new(40, 12, "one\n");
    h.keys("<A-z>br");
    assert!(
        h.rows().iter().any(|r| r.starts_with("<R> test.txt")),
        "{:?}",
        h.rows()
    );
    h.keys("`");
    assert_eq!(
        h.message(),
        "test.txt is in readonly mode; Alt+Z b r leaves it."
    );
    h.keys("<A-z>br<Esc>a<Esc>");
    assert_eq!(h.text(), "aone\n");
    h.keys("<A-z>br<A-z>br<Esc>b<Esc>");
    assert_eq!(h.text(), "abone\n");
    h.keys("<A-z>br<F1>q");
    assert!(!h.exited);
    h.keys("q");
    assert!(h.screen().contains("Save file [Y/n]?"), "{}", h.screen());
    h.keys("n^M");
    assert!(h.exited);
}

/// Keys typed, and the cursor and text they left.
type Seen = std::cell::RefCell<std::collections::HashMap<String, ((u16, u16), String)>>;

/// What the Mac's Terminal sends for moving, selecting and deleting by word
/// does as the Ctrl keys do, in control, insert and readonly modes; and
/// sections can be selected.
#[test]
fn the_mac_s_word_keys_work_in_every_mode() {
    for mode in ["", "<Esc>", "fr"] {
        // Each run of keys once: an editor each is slow.
        let seen = Seen::default();
        let after = |keys: &str| {
            if let Some(done) = seen.borrow().get(keys) {
                return done.clone();
            }
            let mut h = Harness::new(40, 12, "one two three four\n");
            h.keys(mode);
            h.keys(keys);
            let message = h.message();
            assert!(!message.contains("bound"), "{mode} {keys}: {message}");
            let done = (h.cursor(), h.text());
            seen.borrow_mut().insert(keys.to_string(), done.clone());
            done
        };
        let same = |a: &str, b: &str| assert_eq!(after(a), after(b), "{mode} {a}");
        same("<A-Right><A-Right><A-Left>", "<C-Right><C-Right><C-Left>");
        same("<A-f><A-f><A-b>", "<C-Right><C-Right><C-Left>");
        assert_ne!(after("<C-Right><C-Right><C-Left>").0, after("").0, "{mode}");
        if mode != "fr" {
            same(
                "<A-S-Right><A-S-Right><A-S-Left>^X",
                "<C-S-Right><C-S-Right><C-S-Left>^X",
            );
            assert_ne!(after("<A-S-Right>^X").1, after("").1, "{mode}");
            same("<A-(>", "<C-Delete>");
            assert_ne!(after("<A-(>").1, after("").1, "{mode}");
        }
    }
    // At a prompt: the answer as typed so far.
    let answer = |keys: &str| {
        let mut h = Harness::new(40, 12, "one\n");
        h.keys(&format!("^Gone two{keys}"));
        h.rows().last().unwrap().clone()
    };
    let ctrl = answer("<C-Left><C-Left><C-Delete>x<C-Right>y");
    for (back, on) in [("<A-b>", "<A-f>"), ("<A-Left>", "<A-Right>")] {
        let alt = answer(&format!("{back}{back}<A-(>x{on}y"));
        assert_eq!(alt, ctrl, "{back}");
        assert!(alt.contains('x') && alt != answer("x"), "{alt}");
    }
    let text = "a\n# One\nb\n# Two\nc\n";
    let mut h = Harness::empty(60, 24);
    h.files.insert("a.md".into(), text.into());
    h.open("a.md");
    h.keys("<A-N>");
    assert_eq!(h.cursor(), (0, 1));
    h.keys("<A-N><A-P>^X");
    assert_eq!(h.text(), "# One\nb\n# Two\nc\n");
}

/// `^K` in `default`, as on the Mac and in bash.
#[test]
fn new_deletes_to_the_end_of_the_line() {
    let new = include_str!("../../../bindings/default.md");
    let mut h = with("default.md", new, "one two\nthree\n");
    h.keys("<Right><Right><Right>^K");
    assert_eq!(h.text(), "one\nthree\n");
    h.keys("^Z");
    assert_eq!(h.text(), "one two\nthree\n");
}

/// `%when NAME` sections count only with the option on, help leaves them
/// out otherwise, and they end in the modes they began in.
#[test]
fn a_when_section_counts_only_with_its_option() {
    let md = "%mode control\n| {{next_line j}} | |\n| {{enter_insert_mode i}} | |\n\
              %when extra\n## Extra keys\n%mode insert\n| {{previous_line k}} | |\n%when\n\
              | {{previous_character h}} | |\n";
    let mut h = with("w.md", md, "one\ntwo\n");
    // (It has no prompt or running mode, which is said whatever else.)
    let fine = |h: &Harness| {
        let w = h.editor.binding_warnings();
        w.iter().all(|w| w.starts_with("w.md: no keys for"))
    };
    assert!(fine(&h), "{:?}", h.editor.binding_warnings());
    assert!(!h.editor.help_markdown().contains("Extra keys"));
    h.keys("jh");
    assert_eq!(h.editor.cursor_position(), 3);
    h.editor.set_binding_option("extra", true);
    assert!(fine(&h), "{:?}", h.editor.binding_warnings());
    assert!(h.editor.help_markdown().contains("Extra keys"));
    // k is in insert mode, in the section; h after it in control mode only.
    h.keys("j");
    assert_eq!(h.editor.cursor_position(), 4);
    h.keys("ih");
    assert_eq!(h.editor.cursor_position(), 4);
    h.keys("k");
    assert_eq!(h.editor.cursor_position(), 0);

    // One inside another, an end with none begun, and one not ended.
    let bad = "%mode control\n%when a\n%when b\n%when\n%when\n%when c\n";
    let h = with("bad.md", bad, "");
    let warnings = h.editor.binding_warnings().join("\n");
    assert!(
        warnings.contains("bad.md:3: %when NAME inside another"),
        "{warnings}"
    );
    assert!(
        warnings.contains("bad.md:5: %when ends only a %when NAME"),
        "{warnings}"
    );
    assert!(
        warnings.contains("bad.md: a %when NAME has no %when to end it"),
        "{warnings}"
    );
}
