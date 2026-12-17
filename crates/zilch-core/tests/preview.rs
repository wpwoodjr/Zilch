//! Kinds on the screen, and Markdown previews (new: `xp`).

mod harness;

use harness::{Harness, without_buttons};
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
    h.editor.render().rows[row]
        .spans
        .iter()
        .filter(|s| s.style == Style::Kind(k))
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
fn xp_opens_a_preview_below() {
    let mut h = editing("r.md", DOC);
    h.keys("xp");
    let rows = h.rows();
    // The source keeps rows 0-8; the preview is below, and current.
    assert_eq!(rows[0], "# Title");
    assert_eq!(h.cursor(), (0, 10));
    assert_eq!(
        h.message(),
        "Return goes to this place in the file; q closes the preview."
    );
    assert_eq!(without_buttons(&rows[9]), "r.md", "{rows:?}");
    assert_eq!(&rows[10..15], ["Title", "═════", "", "Some bold text.", ""]);
    assert!(rows[19 - 1].starts_with("<R> r.md preview"), "{rows:?}");
    assert_eq!(styled(&h, 10, Kind::Heading), "Title");
    assert_eq!(styled(&h, 13, Kind::Strong), "bold");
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
    let (_, row) = h.cursor();
    assert!((10..18).contains(&row), "{row}");
    assert!(h.rows()[row as usize].starts_with("Paragraph 20."));
    h.keys("jjxp");
    assert_eq!(h.editor.cursor_position(), dot);
}

#[test]
fn the_preview_changes_as_you_type() {
    let mut h = editing("r.md", DOC);
    h.keys("xpwpjj`Very ^[");
    assert!(
        h.rows().contains(&"Very Some bold text.".to_string()),
        "{:?}",
        h.rows()
    );
}

#[test]
fn return_in_the_preview_goes_to_the_source() {
    let mut h = editing("r.md", DOC);
    h.keys("xp");
    // "bold" in the preview, at row 13.
    h.click(13, 5);
    h.keys("^M");
    // On "bold" in the source window, which is current again.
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
    assert!(h.rows()[10].starts_with("Paragraph 1."));
    h.keys("/Paragraph 30^M");
    let rows = h.rows();
    assert!(
        rows[10..18].iter().any(|r| r == "Paragraph 30."),
        "{rows:?}"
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
    assert!(screen.contains("a.md preview"), "{screen}");
    assert!(screen.contains("b.md preview"), "{screen}");
    // Each follows its own source.
    h.keys("ll`Big ^[");
    let rows = h.rows();
    assert!(rows.contains(&"Big B".to_string()), "{rows:?}");
    assert!(rows.contains(&"A".to_string()), "{rows:?}");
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
    let rows = h2.rows();
    assert_eq!(&rows[10..12], ["Title", "═════"], "{rows:?}");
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
    assert!(h.screen().contains("r.txt preview"), "{}", h.screen());
    // Its bold text and headings are still that.
    let mut h = editing("r.md", DOC);
    h.keys("xpwpwd");
    let bold = |h: &Harness| (styled(h, 0, Kind::Heading), styled(h, 3, Kind::Strong));
    assert_eq!(bold(&h), ("Title".into(), "bold".into()));
    assert_eq!(bold(&restarted(&h, &["r.md"])), bold(&h));
}
