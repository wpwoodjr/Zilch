//! New: files changed outside Zilch are noticed (plan section 3.9).

mod harness;
use harness::Harness;

fn watching(text: &str) -> Harness {
    let mut h = Harness::new(80, 12, text);
    h.editor.set_watch_files(true);
    h.tick(1);
    h
}

/// Changed outside, `file` as it is now.
fn changed(h: &mut Harness, file: &str, text: &str) {
    h.files.insert(file.into(), text.as_bytes().to_vec());
}

fn modified(h: &Harness) -> bool {
    h.editor
        .render()
        .to_text()
        .lines()
        .any(|l| l.contains("test.txt *"))
}

/// An unmodified buffer is read again at the next look, five seconds on:
/// the cursor stays on its line, the buffer is as saved, and one undo takes
/// the change back.
#[test]
fn an_unmodified_buffer_is_read_again() {
    let mut h = watching("one\ntwo\nthree\n");
    h.keys("xjxj");
    assert_eq!(h.cursor(), (0, 2));
    changed(&mut h, "test.txt", "zero\none\ntwo\nthree\n");
    h.tick(4000);
    assert_eq!(h.text(), "one\ntwo\nthree\n");
    h.tick(5001);
    assert_eq!(h.text(), "zero\none\ntwo\nthree\n");
    assert_eq!(
        h.message(),
        "test.txt was re-read because it changed on disk."
    );
    // On the same line as before, not the same text.
    assert_eq!(h.cursor(), (0, 2));
    assert!(!modified(&h), "{}", h.screen());
    h.keys("^Z");
    assert_eq!(h.text(), "one\ntwo\nthree\n");
    h.keys("^Y");
    assert_eq!(h.text(), "zero\none\ntwo\nthree\n");
}

/// At the end, it stays at the end, as `tail -f` does.
#[test]
fn the_end_follows_the_end() {
    let mut h = watching("a\nb\n");
    // The empty line after the last line break.
    h.keys("xjxj");
    let end = h.cursor();
    assert_eq!(end.1, 2);
    changed(&mut h, "test.txt", "a\nb\nc\nd\n");
    h.tick(5001);
    assert_eq!(h.text(), "a\nb\nc\nd\n");
    assert_eq!(h.cursor(), (end.0, end.1 + 2));
}

/// A modified buffer isn't touched, and saving it asks first.
#[test]
fn a_modified_buffer_asks_before_saving() {
    let mut h = watching("one\n");
    h.keys("`x<Esc>");
    changed(&mut h, "test.txt", "theirs\n");
    h.tick(5001);
    assert_eq!(h.text(), "xone\n");
    assert_eq!(
        h.message(),
        "test.txt has changed on disk too: saving it will ask first."
    );
    h.keys("^S");
    assert!(
        h.screen()
            .contains("test.txt has changed on disk since it was read: write over it [y/N]?"),
        "{}",
        h.screen()
    );
    h.keys("\r");
    assert_eq!(h.message(), "Not written.");
    assert_eq!(h.files["test.txt"], b"theirs\n");
    h.keys("^Sy\r");
    assert_eq!(h.files["test.txt"], b"xone\n");
    // Saved, it's the same as on disk again.
    h.tick(10002);
    h.keys("^S");
    assert_eq!(h.message(), "Wrote test.txt");
}

/// Zilch's own saves aren't changes from outside.
#[test]
fn its_own_saves_are_not_outside() {
    let mut h = watching("one\n");
    h.keys("`x<Esc>^S");
    h.tick(5001);
    assert_eq!(h.message(), "Wrote test.txt");
    assert_eq!(h.text(), "xone\n");
}

/// A file deleted is said once; the buffer stays.
#[test]
fn a_file_gone_is_said_once() {
    let mut h = watching("one\n");
    h.files.remove("test.txt");
    h.tick(5001);
    assert_eq!(h.message(), "test.txt's file is gone from disk.");
    h.keys("xj");
    h.tick(10002);
    assert_eq!(h.message(), "");
    assert_eq!(h.text(), "one\n");
}

/// Only while the terminal has focus; at once when it gets it back.
#[test]
fn it_looks_while_focused() {
    let mut h = watching("one\n");
    h.editor.handle_focus(false);
    changed(&mut h, "test.txt", "two\n");
    h.tick(20000);
    assert_eq!(h.text(), "one\n");
    assert_eq!(h.editor.next_wakeup(), None);
    h.editor.handle_focus(true);
    h.tick(20001);
    assert_eq!(h.text(), "two\n");
}

/// A buffer in another window, or in none, is read again too.
#[test]
fn other_buffers_too() {
    let mut h = watching("one\n");
    h.files.insert("b.txt".into(), b"bee\n".to_vec());
    h.keys("^Ob.txt\r");
    assert_eq!(h.text(), "bee\n");
    changed(&mut h, "test.txt", "won\n");
    h.tick(5001);
    assert!(h.screen().contains("won"), "{}", h.screen());
    assert_eq!(h.text(), "bee\n");
}

/// A save looks at the file first, so a change since the last look isn't
/// written over without asking.
#[test]
fn a_save_looks_first() {
    let mut h = watching("one\n");
    h.keys("`x<Esc>");
    changed(&mut h, "test.txt", "theirs\n");
    h.keys("^S");
    assert!(
        h.screen().contains("write over it [y/N]?"),
        "{}",
        h.screen()
    );
    h.keys("n\r");
    assert_eq!(h.files["test.txt"], b"theirs\n");
    // Unchanged, it's written at once.
    let mut h = watching("one\n");
    h.keys("`x<Esc>^S");
    assert_eq!(h.message(), "Wrote test.txt");
    assert_eq!(h.files["test.txt"], b"xone\n");
}

/// New: Save As onto a file another buffer has asks first, and the buffer
/// saved takes the other's place, so one file stays one buffer.
#[test]
fn save_as_onto_a_file_open_in_another_buffer() {
    let start = || {
        let mut h = Harness::new(80, 14, "aaa\n");
        h.files.insert("b.txt".into(), b"bbb\n".to_vec());
        h.keys("^Ob.txt\r<A-z>wn");
        assert_eq!(h.text(), "aaa\n");
        h
    };
    let mut h = start();
    h.keys("bab.txt\r");
    assert!(
        h.screen()
            .contains("b.txt is open in another buffer: write over it [y/N]?"),
        "{}",
        h.screen()
    );
    h.keys("y\r");
    assert_eq!(h.files["b.txt"], b"aaa\n");
    // Both windows show it, by the file's own name.
    let screen = h.screen();
    assert_eq!(screen.matches("aaa").count(), 2, "{screen}");
    assert!(
        !screen.contains("bbb") && !screen.contains("b.txt<2>"),
        "{screen}"
    );
    assert_eq!(screen.matches(" b.txt ").count(), 2, "{screen}");

    // No leaves both as they were.
    let mut h = start();
    h.keys("bab.txt\rn\r");
    assert_eq!(h.message(), "Not written.");
    assert_eq!(h.files["b.txt"], b"bbb\n");

    // The other with changes isn't written over.
    let mut h = start();
    h.keys("<A-z>wn`x<Esc><A-z>wnbab.txt\r");
    assert_eq!(
        h.message(),
        "b.txt has unsaved changes in another buffer: save or revert it first."
    );
    assert_eq!(h.files["b.txt"], b"bbb\n");

    // A buffer with no file, saved, the same.
    let mut h = start();
    h.keys("wxscratch\r`new<Esc>^S");
    assert!(
        h.screen().contains("Write buffer scratch to file:"),
        "{}",
        h.screen()
    );
    h.keys("b.txt\r");
    assert!(
        h.screen().contains("write over it [y/N]?"),
        "{}",
        h.screen()
    );
    h.keys("y\r");
    assert_eq!(h.files["b.txt"], b"new");

    // The other's preview shows the one saved; a preview isn't saved over
    // its own source.
    let mut h = Harness::new(80, 16, "# New heading\n");
    h.files.insert("b.md".into(), b"# Old heading\n".to_vec());
    h.keys("^Ob.md\rbp");
    h.tick(1000);
    h.keys("bab.md\r");
    assert_eq!(
        h.message(),
        "b.md is what this is a preview of: it can't be saved over it."
    );
    h.keys("<A-z>wnbab.md\ry\r");
    h.tick(2000);
    let screen = h.screen();
    assert!(
        screen.contains("│ New heading") && !screen.contains("Old"),
        "{screen}"
    );
}

/// New: a preview saved is written as laid out, and is an ordinary buffer
/// of that file from then on, no longer its source's.
#[test]
fn a_preview_saved_is_a_file() {
    let mut h = Harness::new(80, 16, "one\n");
    h.files.insert("b.md".into(), b"# Heading\n".to_vec());
    h.keys("^Ob.md\rbp");
    h.tick(1000);
    assert!(h.screen().contains("R   Preview"), "{}", h.screen());
    // Its menu's Save asks for a name, as ^S does, as for a buffer with no
    // file.
    h.keys("bs");
    assert!(
        h.screen().contains("Write buffer b.md preview to file:"),
        "{}",
        h.screen()
    );
    h.keys("<Esc>^S");
    assert!(
        h.screen().contains("Write buffer b.md preview to file:"),
        "{}",
        h.screen()
    );
    h.keys("b.txt\r");
    assert_eq!(h.message(), "Wrote b.txt");
    assert_eq!(h.files["b.txt"], "Heading\n═══════\n".as_bytes());
    let screen = h.screen();
    assert!(
        !screen.contains("Preview") && screen.contains(" b.txt "),
        "{screen}"
    );
    // It can be changed, and changing its source doesn't change it.
    h.keys("`x<Esc>");
    assert_eq!(h.text(), "xHeading\n═══════\n");
    h.keys("pp`y<Esc>");
    assert_eq!(h.text(), "y# Heading\n");
    h.tick(3000);
    h.keys("pn");
    assert_eq!(h.text(), "xHeading\n═══════\n");

    // With `--readonly` it starts in readonly mode, as a file read does,
    // which it can leave.
    let mut h = Harness::new(80, 16, "one\n");
    h.editor.set_readonly_files(true);
    h.files.insert("b.md".into(), b"# Heading\n".to_vec());
    h.keys("^Ob.md\rbr");
    h.keys("bp");
    h.tick(1000);
    h.keys("^Sb.txt\r");
    assert_eq!(h.message(), "Wrote b.txt");
    h.keys("`x<Esc>");
    assert_eq!(h.text(), "Heading\n═══════\n");
    h.keys("br`x<Esc>");
    assert_eq!(h.text(), "xHeading\n═══════\n");

    // Help, saved, is written and stays help.
    let mut h = Harness::new(80, 16, "one\n");
    h.keys("<F1>");
    let help = h.text();
    h.keys("^S");
    h.keys("help.txt\r");
    assert_eq!(h.message(), "Wrote help.txt");
    assert_eq!(h.files["help.txt"], help.as_bytes());
    assert_eq!(h.text(), help);
}

/// New (the user's, 2026-12-25): undoing back past reading a file again
/// says so, and saving it after that asks first, as a file changed on disk
/// does; exiting too, so undoing it all then exiting doesn't put the old
/// text back over the new.
#[test]
fn undoing_past_a_reload_asks_before_saving() {
    let mut h = watching("one\n");
    changed(&mut h, "test.txt", "theirs\n");
    h.tick(5001);
    assert_eq!(h.text(), "theirs\n");
    h.keys("^Z");
    assert_eq!(h.text(), "one\n");
    assert_eq!(
        h.message(),
        "Undid reading test.txt again: the file on disk is newer."
    );
    h.keys("^S");
    let asks = "test.txt: undone past its change on disk: write over it [y/N]?";
    assert!(h.screen().contains(asks), "{}", h.screen());
    h.keys("\r");
    assert_eq!(h.message(), "Not written.");
    assert_eq!(h.files["test.txt"], b"theirs\n");
    // Exiting, saving it: the same question, and no means no exit.
    h.keys("^Qy\r");
    assert!(h.screen().contains(asks), "{}", h.screen());
    h.keys("\r");
    assert!(!h.exited);
    assert_eq!(h.files["test.txt"], b"theirs\n");
    // Redone, it's as on disk, and nothing's asked.
    h.keys("^Y`x<Esc>^S");
    assert_eq!(h.files["test.txt"], b"xtheirs\n");
    // Undone and typed over, still asked; yes writes it, and then it's
    // the file's.
    let mut h = watching("one\n");
    changed(&mut h, "test.txt", "theirs\n");
    h.tick(5001);
    h.keys("^Z`x<Esc>^S");
    assert!(h.screen().contains(asks), "{}", h.screen());
    h.keys("y\r");
    assert_eq!(h.files["test.txt"], b"xone\n");
    h.keys("`y<Esc>^S");
    assert_eq!(h.files["test.txt"], b"xyone\n");
}

/// Undoing and redoing a reading again keeps the cursor and the window
/// where they were, on their lines and columns, as the reading did.
#[test]
fn undoing_a_reload_keeps_the_place() {
    let text: String = (0..40).map(|n| format!("line {n}\n")).collect();
    let mut h = watching(&text);
    h.keys(&"<Down>".repeat(25));
    h.keys("<Right><Right>");
    // The text's rows, not the mode line's or the message's.
    let text_rows = |h: &Harness| h.rows()[..10].to_vec();
    let (before, cursor) = (text_rows(&h), h.cursor());
    assert_ne!(before[0], "line 0");
    changed(&mut h, "test.txt", &format!("new\n{text}"));
    h.tick(5001);
    let after = text_rows(&h);
    assert_eq!(h.cursor(), cursor);
    h.keys("^Z");
    assert_eq!((text_rows(&h), h.cursor()), (before, cursor));
    h.keys("^Y");
    assert_eq!((text_rows(&h), h.cursor()), (after, cursor));
}
