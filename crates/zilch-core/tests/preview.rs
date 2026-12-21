//! Kinds on the screen, and Markdown previews (new: `xp`).

mod harness;

use harness::Harness;
use zilch_core::{Kind, Style};

const DOC: &str = "\
# Title

Some **bold** text.

## Part

- one
- two
";

/// 60 columns by 20 rows, editing `name`.
fn editing(name: &str, text: &str) -> Harness {
    let mut h = Harness::empty(60, 20);
    h.files.insert(name.into(), text.as_bytes().to_vec());
    h.open(name);
    h
}

/// The text on screen with kind `k` in row `row`.
fn styled(h: &Harness, row: usize, k: Kind) -> String {
    styled_from(h, 0, row, k)
}

/// The same from column `col` on: in a pane.
fn styled_from(h: &Harness, col: u16, row: usize, k: Kind) -> String {
    h.editor.render().rows[row]
        .spans
        .iter()
        .filter(|s| s.style == Style::Kind(k) && s.col >= col)
        .map(|s| s.text.as_str())
        .collect()
}

#[test]
fn help_is_markdown_laid_out() {
    let mut h = Harness::new(60, 90, "");
    h.keys("?");
    let rows = h.rows();
    let row = rows.iter().position(|r| r == "Moving the cursor").unwrap();
    assert_eq!(styled(&h, row, Kind::Heading), "Moving the cursor");
    assert_eq!(rows[row + 1], "─".repeat(17));
    // Keys, filled in from the bindings, are code.
    let r = &rows[row + 3];
    assert!(
        r.starts_with("h or Left ") && r.ends_with("  Back one character."),
        "{rows:?}"
    );
    assert_eq!(styled(&h, row + 3, Kind::Code), "hLeft");
    // It's in readonly mode, with no keys that change text; Return
    // leaves it.
    h.keys("`");
    assert_eq!(h.message(), "` isn't bound to anything.");
    h.keys("^M");
    assert!(!h.screen().contains("Moving the cursor"));
}

#[test]
fn help_fits_a_narrow_screen() {
    let mut h = Harness::new(40, 20, "");
    h.keys("?");
    h.editor.handle_resize(40, 20);
    assert!(h.rows().iter().all(|r| !r.ends_with('$')), "{:?}", h.rows());
}

#[test]
fn xp_opens_a_preview_beside() {
    let mut h = editing("r.md", DOC);
    h.keys("xp");
    // The source keeps the left half; the preview is in a pane on the right,
    // past the divider and a blank column, and current.
    let (left, right) = (h.columns(0, 30), h.columns(32, 60));
    assert_eq!(&left[..3], ["# Title", "", "Some **bold** text."]);
    assert!(
        h.rows()[..18]
            .iter()
            .all(|r| r.chars().nth(30) == Some('│'))
    );
    assert_eq!(h.cursor(), (32, 0));
    assert_eq!(
        h.message(),
        "Return goes to this place in the file; q closes the preview."
    );
    assert_eq!(&right[..5], ["Title", "═════", "", "Some bold text.", ""]);
    // One mode line, each pane's part with its own `R` and name: the
    // file's, and `Preview`, whose `R` is bright (and which has no `*`).
    let bar = h.screen().lines().nth(18).unwrap().to_string();
    assert!(bar.starts_with(" R   *  r.md "), "{bar}");
    assert_eq!(bar.chars().nth(30), Some('┴'), "{bar}");
    assert!(bar.contains("┴ R  Prev"), "{bar}");
    let r = h.editor.render().rows[18]
        .spans
        .iter()
        .find(|s| s.col == 31)
        .cloned();
    assert_eq!(
        r.map(|s| (s.text, s.style)),
        Some((" R ".into(), Style::ModeLineButton))
    );
    assert_eq!(styled_from(&h, 31, 0, Kind::Heading), "Title");
    assert_eq!(styled_from(&h, 31, 3, Kind::Strong), "bold");
    // Again: it closes, from either window, the cursor back in the source.
    h.keys("xp");
    assert!(!h.screen().contains("r.md preview"));
    assert_eq!(h.cursor(), (0, 0));
    h.keys("xpwpxp");
    assert!(!h.screen().contains("r.md preview"));
    assert_eq!(h.text(), DOC);
}

/// It opens at the cursor's place, wherever that is, and closing it leaves
/// the source's cursor where it was.
#[test]
fn a_preview_opens_at_the_cursor() {
    let long: String = (1..=30).map(|i| format!("Paragraph {i}.\n\n")).collect();
    let mut h = editing("r.md", &long);
    h.keys("/Paragraph 20^M");
    let dot = h.editor.cursor_position();
    h.keys("xp");
    let (col, row) = h.cursor();
    assert!(col > 30, "{col}");
    assert!(h.columns(32, 60)[row as usize].starts_with("Paragraph 20."));
    h.keys("jjxp");
    assert_eq!(h.editor.cursor_position(), dot);
}

/// The preview waits for a pause of 150 ms in the changes.
#[test]
fn the_preview_changes_when_typing_pauses() {
    let mut h = editing("r.md", DOC);
    h.keys("xpwpjj`");
    let shown = |h: &Harness| h.columns(32, 60)[3].clone();
    h.tick(1000);
    h.keys("Ver");
    assert_eq!(h.editor.next_wakeup(), Some(1150));
    h.tick(1100);
    h.keys("y ");
    // Counted from the last change; moving the cursor isn't one.
    h.tick(1200);
    h.keys("<Left>");
    assert_eq!(h.editor.next_wakeup(), Some(1250));
    h.tick(1249);
    assert_eq!(shown(&h), "Some bold text.");
    h.tick(1250);
    assert_eq!(shown(&h), "Very Some bold text.");
    // Only the automatic checkpoint is left to wake for.
    assert!(h.editor.next_wakeup().is_none_or(|t| t > 10_000));
}

/// Going into a preview doesn't wait: it's up to date, at the cursor, and
/// Return goes back there. Nor does opening one, though it was closed
/// before the change.
#[test]
fn a_preview_is_up_to_date_when_you_go_into_it() {
    let mut h = editing("r.md", DOC);
    h.keys("xpwpjj`Very ^[");
    let source = h.editor.cursor_position();
    assert_eq!(h.columns(32, 60)[3], "Some bold text.");
    h.keys("wn");
    assert_eq!(h.columns(32, 60)[3], "Very Some bold text.");
    assert_eq!(h.cursor().1, 3);
    assert!(h.editor.next_wakeup().is_none_or(|t| t > 10_000));
    h.keys("^M");
    assert_eq!(h.editor.cursor_position(), source);
    // Closed, changed, and opened again.
    h.keys("xp`Oh ^[xp");
    assert!(
        h.columns(32, 60)[3].contains("Oh "),
        "{:?}",
        h.columns(32, 60)
    );
}

#[test]
fn return_in_the_preview_goes_to_the_source() {
    let mut h = editing("r.md", DOC);
    h.keys("xp");
    // "bold" in the preview, at row 3.
    h.click(3, 37);
    h.keys("^M");
    // On "bold" in the source pane, which is current again.
    assert_eq!(h.cursor(), (7, 2));
    h.keys("`X^[");
    assert!(h.text().contains("**Xbold**"), "{}", h.text());
}

#[test]
fn a_preview_can_t_be_changed() {
    let mut h = editing("r.md", DOC);
    h.keys("xp`x");
    assert_eq!(h.message(), "` isn't bound to anything.");
    assert!(!h.screen().contains("xTitle"));
}

#[test]
fn only_languages_with_a_preview() {
    let mut h = editing("m.rs", "fn main() {}\n");
    h.keys("xp");
    assert_eq!(h.message(), "Rust has no preview.");
}

#[test]
fn the_preview_follows_the_cursor() {
    let long: String = (1..=30).map(|i| format!("Paragraph {i}.\n\n")).collect();
    let mut h = editing("r.md", &long);
    h.keys("xpwp");
    assert!(h.columns(32, 60)[0].starts_with("Paragraph 1."));
    h.keys("/Paragraph 30^M");
    let right = h.columns(32, 60);
    assert!(
        right[..18].iter().any(|r| r == "Paragraph 30."),
        "{right:?}"
    );
}

#[test]
fn several_previews() {
    let mut h = Harness::empty(60, 30);
    h.files.insert("a.md".into(), b"# A\n".to_vec());
    h.files.insert("b.md".into(), b"# B\n".to_vec());
    h.open("a.md");
    h.keys("xp");
    h.keys("wvb.md^Mxpwp");
    let screen = h.screen();
    assert_eq!(screen.matches("┴ R  Prev").count(), 2, "{screen}");
    // Each follows its own source.
    h.keys("ll`Big ^[");
    h.tick(zilch_core::preview::PAUSE);
    let right = h.columns(32, 60);
    assert!(right.contains(&"Big B".to_string()), "{right:?}");
    assert!(right.contains(&"A".to_string()), "{right:?}");
}

#[test]
fn a_session_keeps_previews() {
    let mut h = editing("r.md", DOC);
    h.keys("xp");
    let s = h.editor.session().unwrap();
    let json = serde_json::to_string(&s).unwrap();
    assert!(json.contains(r#""preview":"r.md""#), "{json}");
    let mut h2 = Harness::empty(60, 20);
    h2.files.insert("r.md".into(), DOC.as_bytes().to_vec());
    h2.editor.restore_session(&s, false);
    h2.service();
    assert_eq!(h2.rows()[..19], h.rows()[..19]);
    assert_eq!(h2.cursor(), h.cursor());
}

/// Saves the session and restores it into a new editor, with the same files.
fn restarted(h: &Harness, files: &[&str]) -> Harness {
    let s = h.editor.session().expect("a session");
    let json = serde_json::to_string(&s).unwrap();
    let mut n = Harness::empty(60, 20);
    for f in files {
        n.files.insert((*f).into(), h.files[*f].clone());
    }
    n.editor
        .restore_session(&serde_json::from_str(&json).unwrap(), false);
    n.service();
    n
}

/// A preview whose file has no window: the file is read all the same, or
/// the preview would be blank.
#[test]
fn a_session_keeps_a_preview_without_its_file_s_window() {
    let long: String = (1..60).map(|i| format!("Line {i}\n\n")).collect();
    let mut h = editing("r.txt", &long);
    // Markdown by hand, which the session keeps for the file too.
    h.keys("wmmarkdown^Mxp");
    h.keys("wpwd");
    assert!(h.screen().contains("r.txt preview"), "{}", h.screen());
    h.keys("<PageDown><PageDown><Down>");
    let (rows, cursor) = (h.rows(), h.cursor());
    assert!(rows.contains(&"Line 20".to_string()), "{rows:?}");
    let h = restarted(&h, &["r.txt"]);
    assert_eq!(h.rows()[..19], rows[..19]);
    assert_eq!(h.cursor(), cursor);
    // Saved again without a change, it's the same.
    let h = restarted(&h, &["r.txt"]);
    assert_eq!(h.rows()[..19], rows[..19]);
    // On a page that isn't shown between one restart and the next, too.
    let mut h = restarted(&h, &["r.txt"]);
    h.files.insert("b.txt".into(), b"b\n".to_vec());
    h.keys("#2^Mwcb.txt^M");
    assert_eq!(h.text(), "b\n");
    let h = restarted(&h, &["r.txt", "b.txt"]);
    let mut h = restarted(&h, &["r.txt", "b.txt"]);
    assert_eq!(h.text(), "b\n");
    h.keys("\\-");
    assert_eq!(h.rows()[..19], rows[..19]);
    h.keys("^M");
    assert!(h.text().starts_with("Line 1\n\n"), "{}", h.text());
    h.keys("xp");
    assert!(h.screen().contains("┴ R  Prev"), "{}", h.screen());
    // Its bold text and headings are still that.
    let mut h = editing("r.md", DOC);
    h.keys("xpwpwd");
    let bold = |h: &Harness| (styled(h, 0, Kind::Heading), styled(h, 3, Kind::Strong));
    assert_eq!(bold(&h), ("Title".into(), "bold".into()));
    assert_eq!(bold(&restarted(&h, &["r.md"])), bold(&h));
}

/// A blank line between items spaces the whole list out, as Markdown has it,
/// but each bullet stays with its text.
#[test]
fn a_loose_list_keeps_its_bullets_with_their_text() {
    let laid_out = |src: &str| {
        let mut h = editing("r.md", src);
        h.keys("xp");
        h.columns(32, 60)[..18]
            .join("|")
            .trim_end_matches('|')
            .to_string()
    };
    assert_eq!(laid_out("- a\n- b\n- c\n"), "• a|• b|• c");
    assert_eq!(laid_out("- a\n\n- b\n- c\n"), "• a||• b||• c");
    assert_eq!(laid_out("1. a\n\n   more\n\n2. b\n"), "1. a||   more||2. b");
    assert_eq!(laid_out("- a\n-\n- b\n"), "• a|•|• b");
    assert_eq!(laid_out("- a\n  - b\n- c\n\nend\n"), "• a|  ◦ b|• c||end");
    assert_eq!(laid_out("- > q\n- ```\n  x\n  ```\n"), "• │ q||•     x");
}
