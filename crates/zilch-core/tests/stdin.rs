//! Standard input: `git log | zilch`.

mod harness;

use harness::Harness;
use zilch_core::{IoError, IoErrorKind, Kind, Response, STANDARD_INPUT, Style};

/// An editor opened on these files, with nothing read from the pipe yet.
fn opened(bindings: &str, words: &[&str]) -> Harness {
    let mut h = Harness::empty(100, 12);
    let source = zilch_core::md_bindings::built_in(bindings).unwrap();
    h.editor.load_markdown_bindings(bindings, source);
    h.files.insert("a.txt".into(), b"apple\n".to_vec());
    let groups: Vec<Vec<String>> = words
        .iter()
        .map(|w| w.split(',').map(String::from).collect())
        .collect();
    h.editor.open_file_groups(&groups, false);
    h.service();
    h
}

fn arrives(h: &mut Harness, bytes: &[u8]) {
    h.editor.handle_response(Response::InputRead {
        bytes: bytes.to_vec(),
    });
    h.service();
}

fn ends(h: &mut Harness) {
    h.editor
        .handle_response(Response::InputEnded { result: Ok(()) });
    h.service();
}

#[test]
fn it_is_shown_readonly_as_it_arrives() {
    for set in ["new", "og-zilch", "default"] {
        let mut h = opened(set, &[STANDARD_INPUT]);
        assert!(
            h.rows().join("\n").contains("<R> stdin"),
            "{set}: {}",
            h.screen()
        );
        arrives(&mut h, b"one\ntwo\n");
        assert_eq!(h.text(), "one\ntwo\n");
        assert_eq!(h.cursor(), (0, 0), "{set}");
        h.keys("<Down>");
        arrives(&mut h, b"three");
        ends(&mut h);
        assert_eq!(h.text(), "one\ntwo\nthree");
        assert_eq!(h.cursor(), (0, 1), "{set}");
        assert_eq!(h.message(), "", "{set}");
        // Not changed, so exiting doesn't ask.
        h.keys(if set == "new" { "x^Q" } else { "^M" });
        assert!(h.exited, "{set}: {}", h.screen());
        assert_eq!(h.text(), "one\ntwo\nthree");
    }
}

#[test]
fn leaving_readonly_mode_it_can_be_changed_and_saved() {
    let mut h = opened("new", &[STANDARD_INPUT]);
    arrives(&mut h, b"one\n");
    h.keys("<C-A-f>r<Esc>x");
    // More of it is no change of the user's, for undoing.
    arrives(&mut h, b"two\n");
    h.keys("<C-End>y");
    arrives(&mut h, b"three\n");
    assert_eq!(h.text(), "xone\ntwo\nythree\n");
    h.keys("^Z^Z");
    assert_eq!(h.text(), "one\ntwo\nthree\n");
    h.keys("^Y^Y");
    assert_eq!(h.text(), "xone\ntwo\nythree\n");
    h.keys("^Q");
    assert!(h.screen().contains("Save file [Y/n]?"), "{}", h.screen());
    h.keys("<Esc><C-A-f>aout.txt<Enter>");
    assert_eq!(h.files["out.txt"], b"xone\ntwo\nythree\n");
    // What comes after it's written isn't in the file.
    arrives(&mut h, b"four\n");
    h.keys("^Q");
    assert!(!h.exited);
    h.keys("y<Enter>");
    assert!(h.exited, "{}", h.screen());
    assert_eq!(h.files["out.txt"], b"xone\ntwo\nythree\nfour\n");
}

#[test]
fn a_cursor_at_the_end_follows() {
    let mut h = opened("new", &[STANDARD_INPUT]);
    let lines = |r: std::ops::Range<u32>| r.map(|i| format!("{i}\n")).collect::<String>();
    arrives(&mut h, lines(0..30).as_bytes());
    assert_eq!(h.rows()[0], "0");
    h.keys("<C-End>");
    arrives(&mut h, lines(30..60).as_bytes());
    assert!(h.rows().contains(&"59".to_string()), "{:?}", h.rows());
    h.keys("<C-Home>");
    arrives(&mut h, lines(60..90).as_bytes());
    assert_eq!(h.rows()[0], "0");
}

#[test]
fn other_files_can_be_opened_with_it() {
    let mut h = opened("new", &["-,a.txt"]);
    arrives(&mut h, b"piped\n");
    let screen = h.screen();
    assert!(
        screen.contains("piped") && screen.contains("apple"),
        "{screen}"
    );
    // It isn't in the session, as it won't be there again.
    let s = serde_json::to_string(&h.editor.session().unwrap()).unwrap();
    assert!(s.contains("a.txt") && !s.contains("stdin"), "{s}");
    // On its own, there's no session to save.
    let mut h = opened("new", &[STANDARD_INPUT]);
    arrives(&mut h, b"# Piped\n");
    h.keys("<C-A-f>lmarkdown<Enter><C-A-f>p");
    assert!(h.screen().contains("┴ R   Preview"), "{}", h.screen());
    assert!(h.editor.session().is_none());
}

#[test]
fn encodings_line_ends_and_languages() {
    let mut h = opened("new", &[STANDARD_INPUT]);
    arrives(&mut h, b"#!/usr/bin/env python3\r\n");
    arrives(&mut h, b"x = 1\r\n");
    assert_eq!(h.text(), "#!/usr/bin/env python3\nx = 1\n");
    // On the mode line, as it isn't plain UTF-8.
    assert!(h.screen().contains("CRLF"), "{}", h.screen());
    // Python, by its first line.
    let comment = Style::Kind(Kind::Comment);
    let row = &h.editor.render().rows[0];
    assert!(row.spans.iter().any(|s| s.style == comment), "{row:?}");
    // Windows-1252, then what that can't store.
    let mut h = opened("new", &[STANDARD_INPUT]);
    arrives(&mut h, b"caf\xe9\n");
    arrives(&mut h, "日本\n".as_bytes());
    assert_eq!(h.text(), "café\n日本\n");
    h.keys("<C-A-f>aout.txt<Enter>");
    assert_eq!(h.files["out.txt"], "café\n日本\n".as_bytes());
}

#[test]
fn nothing_or_an_error_says_so() {
    let mut h = opened("new", &[STANDARD_INPUT]);
    ends(&mut h);
    assert_eq!(h.message(), "There was nothing on standard input.");
    h.editor.handle_response(Response::InputEnded {
        result: Err(IoError {
            kind: IoErrorKind::Other,
            message: "broken".into(),
        }),
    });
    assert_eq!(h.message(), "Can't read standard input: broken");
}
