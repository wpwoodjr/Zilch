//! New: the original Zilch's single keys, `%when ogz` in `default`, on and
//! off with `Alt+Z z +` and `-` or `--ogz-keys` (the user's, 2026-12-30).

mod harness;
use harness::Harness;

const TEXT: &str = "one\ntwo\nthree\nfour\n";

fn at(h: &Harness) -> usize {
    h.editor.cursor_position()
}

#[test]
fn off_unless_turned_on() {
    let mut h = Harness::new(60, 16, TEXT);
    assert!(!h.editor.binding_option("ogz"));
    h.keys("j");
    assert_eq!(h.message(), "Control mode: Esc to type.");
    assert_eq!(at(&h), 0);
    // The menu has only what turns them on.
    h.keys("<A-z>oz");
    let screen = h.screen();
    assert!(
        screen.contains("Turn OG Zilch control mode keys on"),
        "{screen}"
    );
    assert!(!screen.contains("Back a character"), "{screen}");
    h.keys("<Esc>");
    // Off again does nothing, so a macro can be sure where it ends.
    h.keys("<A-z>oz-");
    assert!(!h.editor.binding_option("ogz"));
}

#[test]
fn on_the_keys_work_in_control_mode() {
    let mut h = Harness::new(60, 16, TEXT);
    h.keys("<A-z>oz+");
    assert_eq!(
        h.message(),
        "The original Zilch's keys are on: Alt+Z o z lists them."
    );
    assert_eq!(h.editor.binding_warnings(), [] as [&str; 0]);
    h.keys("jj");
    assert_eq!(at(&h), TEXT.find("three").unwrap());
    h.keys("k");
    assert_eq!(at(&h), TEXT.find("two").unwrap());
    h.keys("ll");
    assert_eq!(at(&h), TEXT.find("o\nthree").unwrap());
    h.keys("h");
    assert_eq!(at(&h), TEXT.find("wo").unwrap());
    // With Shift, they select.
    h.keys("<C-Home>JJ^C");
    assert_eq!(h.clipboard.as_deref(), Some("one\ntwo\n"));
    h.keys("K^C");
    assert_eq!(h.clipboard.as_deref(), Some("one\n"));
    // In the menu too, the capital on its letter's line.
    h.keys("<Esc><C-Home><A-z>ozJ^C");
    assert_eq!(h.clipboard.as_deref(), Some("one\n"));
    h.keys("<A-z>oz");
    assert!(
        h.screen()
            .contains("Down a line, to its start (shift selects)")
    );
    assert!(!h.screen().contains("\u{2502} J "), "{}", h.screen());
    h.keys("<Esc>");
    // (Left goes to the selection's start.)
    h.keys("<Left>L^C");
    assert_eq!(h.clipboard.as_deref(), Some("o"));
    h.keys("<Esc><C-Home>jll");
    // m to the start of the line, then its end.
    h.keys("m");
    assert_eq!(at(&h), TEXT.find("two").unwrap());
    h.keys("m");
    assert_eq!(at(&h), TEXT.find("\nthree").unwrap());
    // Again on does nothing; the menu has what turns them off, and the keys.
    h.keys("<A-z>oz+");
    assert!(h.editor.binding_option("ogz"));
    h.keys("<A-z>oz");
    let screen = h.screen();
    assert!(
        screen.contains("Turn OG Zilch control mode keys off"),
        "{screen}"
    );
    assert!(!screen.contains("keys on"), "{screen}");
    assert!(screen.contains("Back a character"), "{screen}");
    // Each is in it, by the same key.
    h.keys("j");
    assert_eq!(at(&h), TEXT.find("three").unwrap());

    // The marks, and s copying between them.
    h.keys("<C-Home><");
    h.keys("j>s");
    assert_eq!(h.clipboard.as_deref(), Some("one\n"));
    h.keys("<Esc>");
    // / finds; c replaces, in the replace field.
    h.keys("/");
    assert!(h.rows()[0].contains("Find"), "{}", h.screen());
    h.keys("two<Enter><Esc>c");
    // With the last search in the find field.
    assert!(h.rows()[0].contains("two"), "{}", h.screen());
    h.keys("XYZ");
    // (The box's second row is the replace field.)
    assert!(h.rows()[1].contains("XYZ"), "{}", h.screen());
    assert!(!h.rows()[0].contains("XYZ"), "{}", h.screen());
    h.keys("<Esc>");

    // Off: the keys say control mode again.
    h.keys("<A-z>oz-");
    assert_eq!(h.message(), "The original Zilch's keys are off.");
    h.keys("j");
    assert_eq!(h.message(), "Control mode: Esc to type.");
}

/// In readonly mode and views too, but for c, which would change the text.
#[test]
fn and_in_readonly_mode_and_views() {
    let mut h = Harness::new(60, 16, TEXT);
    h.keys("<A-z>oz+br");
    h.keys("j");
    assert_eq!(at(&h), TEXT.find("two").unwrap());
    h.keys("c");
    assert_eq!(h.text(), TEXT);
    assert!(!h.rows()[0].contains("Find"), "{}", h.screen());
    // Help is a view.
    h.keys("<F1>");
    let top = at(&h);
    h.keys("j");
    assert!(at(&h) > top);
    // And its text has their section.
    assert!(h.text().contains("The original Zilch's keys"));
}

/// Switching keeps each buffer's mode, and help has their section only
/// while they're on.
#[test]
fn switching_keeps_the_modes() {
    let mut h = Harness::new(60, 16, TEXT);
    h.keys("<Esc>");
    h.keys("<A-z>oz+j");
    assert_eq!(h.text(), format!("j{TEXT}"));
    h.keys("<A-z>oz-");
    h.keys("j");
    assert_eq!(h.text(), format!("jj{TEXT}"));
    h.keys("<F1>");
    assert!(!h.text().contains("The original Zilch's keys"));
}

/// The session keeps them, and wins over the command line's.
#[test]
fn a_session_keeps_them() {
    let mut h = Harness::new(60, 16, TEXT);
    h.keys("<A-z>oz+");
    let session = h.editor.session().expect("a session");
    assert_eq!(session.binding_options, Some(vec!["ogz".to_string()]));
    let mut again = Harness::empty(60, 16);
    again.editor.restore_session(&session, false);
    assert!(again.editor.binding_option("ogz"));
    // One saved without them on turns them off.
    h.keys("<A-z>oz-");
    let session = h.editor.session().expect("a session");
    again.editor.restore_session(&session, false);
    assert!(!again.editor.binding_option("ogz"));
}

/// With them on, `/` and `\` open the find box, but in it they type, and
/// quote, as ever, not find again (the user's, 2027-01-01).
#[test]
fn slash_and_backslash_type_in_the_find_box() {
    let mut h = Harness::new(60, 12, "one\na\\b\na/b\n");
    h.editor.set_binding_option("ogz", true);
    h.keys("/a/b");
    assert!(h.rows()[0].starts_with("   a/b "), "{}", h.screen());
    h.keys("<Esc>\\\\a\\\\\\\\b");
    assert!(h.rows()[0].starts_with("   a\\b "), "{}", h.screen());
    assert!(h.rows()[0].contains("1 of 1"), "{}", h.screen());
}
