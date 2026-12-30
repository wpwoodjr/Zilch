//! Kinds on the screen, and Markdown previews (the file menu's `p`).

mod harness;

use harness::Harness;
use zilch_core::{Kind, Style, Tint};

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

/// How many previews beside their files there are: a narrow one shows its
/// name before its `R`, unless it's current.
fn previews_shown(screen: &str) -> usize {
    screen.matches("┴ R   Pre").count() + screen.matches("┴ Preview").count()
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

/// The text a diff tints `t` in row `row` from column `col` on, each with
/// its kind.
fn tinted(h: &Harness, col: u16, row: usize, t: Tint) -> Vec<(String, Option<Kind>)> {
    let mut out: Vec<(String, Option<Kind>)> = Vec::new();
    for s in &h.editor.render().rows[row].spans {
        let Style::Diff(tint, k) = s.style else {
            continue;
        };
        if tint != t || s.col < col {
            continue;
        }
        match out.last_mut() {
            Some((text, kind)) if *kind == k => text.push_str(&s.text),
            _ => out.push((s.text.clone(), k)),
        }
    }
    out
}

#[test]
fn help_is_markdown_laid_out() {
    let mut h = Harness::new(60, 250, "");
    h.keys("<F1>");
    let rows = h.rows();
    let row = rows.iter().position(|r| r == "Moving the cursor").unwrap();
    assert_eq!(styled(&h, row, Kind::Heading), "Moving the cursor");
    assert_eq!(rows[row + 1], "─".repeat(17));
    // Keys, filled in from the bindings, are code.
    let r = &rows[row + 3];
    assert!(
        r.starts_with("Left ") && r.ends_with("  Back one character."),
        "{rows:?}"
    );
    assert_eq!(styled(&h, row + 3, Kind::Code), "Left");
    // It's in readonly mode, with no keys that change text; Enter
    // leaves it.
    h.keys("`");
    assert_eq!(
        h.message(),
        "Can't be changed; q, Esc or Enter closes help."
    );
    h.keys("^M");
    assert!(!h.screen().contains("Moving the cursor"));
}

#[test]
fn help_fits_a_narrow_screen() {
    let mut h = Harness::new(40, 20, "");
    h.keys("<F1>");
    h.editor.handle_resize(40, 20);
    assert!(h.rows().iter().all(|r| !r.ends_with('$')), "{:?}", h.rows());
}

#[test]
fn xp_opens_a_preview_beside() {
    let mut h = editing("r.md", DOC);
    h.keys("bp");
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
        "Enter goes to this place in the file; q or Esc closes the preview."
    );
    assert_eq!(&right[..5], ["Title", "═════", "", "Some bold text.", ""]);
    // One mode line, each pane's part with its own `R` and name: the
    // file's, and `Preview`, whose `R` is dim, as it can't be made writable
    // (and which has no `*`).
    let bar = h.screen().lines().nth(18).unwrap().to_string();
    assert!(bar.starts_with(" C   *   r.md "), "{bar}");
    assert_eq!(bar.chars().nth(30), Some('┴'), "{bar}");
    assert!(bar.contains("┴ R   Pre"), "{bar}");
    let r = h.editor.render().rows[18]
        .spans
        .iter()
        .find(|s| s.col == 31)
        .cloned();
    assert_eq!(
        r.map(|s| (s.text, s.style)),
        Some((" R ".into(), Style::ModeLineButtonOff))
    );
    assert_eq!(styled_from(&h, 31, 0, Kind::Heading), "Title");
    assert_eq!(styled_from(&h, 31, 3, Kind::Strong), "bold");
    // Again: it closes, from either window, the cursor back in the source.
    h.keys("bp");
    assert!(!h.screen().contains("r.md preview"));
    assert_eq!(h.cursor(), (0, 0));
    h.keys("bpppbp");
    assert!(!h.screen().contains("r.md preview"));
    assert_eq!(h.text(), DOC);
}

/// It opens at the cursor's place, wherever that is; the source follows its
/// cursor, so closing it leaves the source's cursor where the preview's was.
#[test]
fn a_preview_opens_at_the_cursor() {
    let long: String = (1..=30).map(|i| format!("Paragraph {i}.\n\n")).collect();
    let mut h = editing("r.md", &long);
    h.keys("^G39^M");
    let dot = h.editor.cursor_position();
    h.keys("bp");
    let (col, row) = h.cursor();
    assert!(col > 30, "{col}");
    assert!(h.columns(32, 60)[row as usize].starts_with("Paragraph 20."));
    h.keys("xjxjbp");
    // Two lines on: "Paragraph 21.", 15 characters after "Paragraph 20.".
    assert_eq!(h.editor.cursor_position(), dot + 15);
}

/// The preview waits for a pause of 150 ms in the changes.
#[test]
fn the_preview_changes_when_typing_pauses() {
    let mut h = editing("r.md", DOC);
    h.keys("bpppxjxj`");
    // The paragraph's row, wherever following has put it.
    let shown = |h: &Harness| {
        let rows = h.columns(32, 60);
        rows.into_iter()
            .find(|r| r.contains("bold text."))
            .unwrap_or_default()
    };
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
/// Enter goes back there. Nor does opening one, though it was closed
/// before the change.
#[test]
fn a_preview_is_up_to_date_when_you_go_into_it() {
    let mut h = editing("r.md", DOC);
    h.keys("bpppxjxj`Very <Esc>");
    let source = h.editor.cursor_position();
    // Level with the file's cursor, on row 2.
    assert_eq!(h.columns(32, 60)[2], "Some bold text.", "{}", h.screen());
    h.keys("pn");
    assert_eq!(h.columns(32, 60)[2], "Very Some bold text.");
    assert_eq!(h.cursor().1, 2);
    assert!(h.editor.next_wakeup().is_none_or(|t| t > 10_000));
    h.keys("^M");
    assert_eq!(h.editor.cursor_position(), source);
    // Closed, changed, and opened again.
    h.keys("bp`Oh <Esc>bp");
    assert!(
        h.columns(32, 60).iter().any(|r| r.contains("Very Oh ")),
        "{:?}",
        h.columns(32, 60)
    );
}

#[test]
fn return_in_the_preview_goes_to_the_source() {
    let mut h = editing("r.md", DOC);
    h.keys("bp");
    // "bold" in the preview, at row 3.
    h.click(3, 37);
    h.keys("^M");
    // On "bold" in the source pane, which is current again.
    assert_eq!(h.cursor(), (7, 2));
    h.keys("`X<Esc>");
    assert!(h.text().contains("**Xbold**"), "{}", h.text());
}

#[test]
fn a_preview_can_t_be_changed() {
    let mut h = editing("r.md", DOC);
    h.keys("bp`y");
    assert_eq!(
        h.message(),
        "Enter goes to this place in the file; q or Esc closes the preview."
    );
    assert!(!h.screen().contains("xTitle"));
}

#[test]
fn only_languages_with_a_preview() {
    let mut h = editing("m.rs", "fn main() {}\n");
    h.keys("bp");
    assert_eq!(h.message(), "Rust has no preview.");
}

#[test]
fn the_preview_follows_the_cursor() {
    let long: String = (1..=30).map(|i| format!("Paragraph {i}.\n\n")).collect();
    let mut h = editing("r.md", &long);
    h.keys("bppp");
    assert!(h.columns(32, 60)[0].starts_with("Paragraph 1."));
    h.keys("^G59^M");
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
    h.keys("bp");
    h.keys("^Ob.md^Mbppp");
    let screen = h.screen();
    assert_eq!(previews_shown(&screen), 2, "{screen}");
    // Each follows its own source.
    h.keys("<Right><Right>`Big <Esc>");
    h.tick(zilch_core::preview::PAUSE);
    let right = h.columns(32, 60);
    assert!(right.contains(&"Big B".to_string()), "{right:?}");
    assert!(right.contains(&"A".to_string()), "{right:?}");
}

#[test]
fn a_session_keeps_previews() {
    let mut h = editing("r.md", DOC);
    h.keys("bp");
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
    n.git = h.git.clone();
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
    h.keys("bmmarkdown^Mbp");
    h.keys("pppd");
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
    h.keys("<A-#>2^Mwcb.txt^M");
    assert_eq!(h.text(), "b\n");
    let h = restarted(&h, &["r.txt", "b.txt"]);
    let mut h = restarted(&h, &["r.txt", "b.txt"]);
    assert_eq!(h.text(), "b\n");
    h.keys("<A-->");
    assert_eq!(h.rows()[..19], rows[..19]);
    h.keys("^M");
    assert!(h.text().starts_with("Line 1\n\n"), "{}", h.text());
    h.keys("bp");
    assert!(h.screen().contains("┴ R   Pre"), "{}", h.screen());
    // Its bold text and headings are still that.
    let mut h = editing("r.md", DOC);
    h.keys("bppppd");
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
        h.keys("bp");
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
    // A list in one that's spaced out has a blank line after it too.
    assert_eq!(
        laid_out("- a\n\n  - b\n  - c\n\n  more\n"),
        "• a||  ◦ b|  ◦ c||  more"
    );
    assert_eq!(laid_out("- a\n\n  - b\n- c\n"), "• a||  ◦ b||• c");
    assert_eq!(laid_out("- > q\n- ```\n  x\n  ```\n"), "• │ q||•     x");
}

/// Paragraphs of a line each in the source, some of three rows in a preview
/// beside it, with headings, whose rules make the preview longer.
fn uneven(n: usize) -> String {
    let long = "words ".repeat(12);
    let part = |i: usize| match i % 4 {
        0 => format!("# Part {i}\n\n"),
        1 => format!("Long {i} {long}\n\n"),
        _ => format!("Short {i}.\n\n"),
    };
    (1..=n).map(part).collect()
}

/// The line the cursor is on in the source is about straight across in the
/// preview, wherever the cursor goes.
#[test]
fn the_preview_scrolls_with_its_source() {
    let mut h = editing("r.md", &uneven(80));
    h.keys("bp");
    for _ in 0..12 {
        h.keys("pp7xj3<Right>");
        let (at, row) = (h.editor.cursor_position(), h.cursor().1);
        h.keys("pn");
        assert!(h.cursor().0 > 30);
        assert!(h.cursor().1.abs_diff(row) <= 2, "{row}: {}", h.screen());
        // Not moved in the preview, Enter goes back exactly.
        h.keys("^M");
        assert_eq!(h.editor.cursor_position(), at);
        h.keys("pn");
    }
    // Scrolled by itself, it stays there until the source's cursor moves.
    h.keys("pp");
    let right = h.columns(32, 60);
    h.mouse(zilch_core::MouseKind::ScrollDown, 3, 45);
    h.mouse(zilch_core::MouseKind::ScrollDown, 3, 45);
    let scrolled = h.columns(32, 60);
    assert_ne!(scrolled, right);
    h.tick(1000);
    assert_eq!(h.columns(32, 60), scrolled);
    h.keys("xj");
    let row = h.cursor().1;
    h.keys("pn");
    assert!(h.cursor().1.abs_diff(row) <= 2);
}

/// What's typed shows in the preview, above everything that was there and at
/// the end of a paragraph alike.
#[test]
fn what_is_typed_shows_in_the_preview() {
    let mut h = editing("r.md", &uneven(40));
    h.keys("bppp`^M^M^M<Up><Up><Up>");
    h.tick(1000);
    h.keys("First");
    h.tick(2000);
    h.tick(3000);
    assert_eq!(h.columns(32, 60)[0], "First");
    // On the last row of the window, a new paragraph.
    h.keys("<Esc>17xj<End>`^M^MLast");
    h.tick(4000);
    h.tick(5000);
    let row = h.cursor().1 as usize;
    let right = h.columns(32, 60);
    let at = right.iter().position(|r| r == "Last");
    assert!(at.is_some_and(|a| a.abs_diff(row) <= 2), "{right:?}");
}

/// On a blank line, the blank line in the source between the same two (it
/// went to the last character of the one before, the user's, 2026-12-28).
#[test]
fn return_on_a_blank_line_goes_to_the_blank_line_in_the_source() {
    let mut h = editing("r.md", DOC);
    h.keys("bp");
    // The blank line after "Some bold text."
    h.click(4, 32);
    h.keys("^M");
    assert_eq!(h.cursor(), (0, 3), "{}", h.screen());
}

/// A preview goes with the panes of its own window only: the same file in
/// another window, with a preview or not, moves nothing here.
#[test]
fn a_preview_follows_its_own_window_only() {
    let mut h = Harness::empty(60, 30);
    h.files.insert("r.md".into(), uneven(80).into_bytes());
    h.open("r.md");
    h.keys("bppp40xj");
    // The same file in a second window, with one pane, at the same place.
    h.keys("wbr.md^M");
    let bar = h.mode_line_rows()[0];
    let above = |h: &Harness| h.rows()[..bar].to_vec();
    let before = above(&h);
    assert!(before[0].contains('│'), "{before:?}");
    h.keys("60xj");
    assert_eq!(above(&h), before);
    // It has its own preview, though the first is still open, and that
    // follows it.
    h.keys("bp");
    assert_eq!(previews_shown(&h.screen()), 2);
    let row = h.cursor().1;
    h.keys("pp");
    assert!(h.cursor().1.abs_diff(row) <= 2);
    h.keys("20xk");
    let row = h.cursor().1;
    assert_eq!(above(&h), before);
    h.keys("pn");
    assert!(h.cursor().1.abs_diff(row) <= 2);
    // Enter goes back to its own window's source; the first's, to its own.
    h.keys("^M");
    assert_eq!(h.cursor(), (0, row));
    let below = h.rows()[bar + 1..28].to_vec();
    h.keys("<A-z>wnpn^M");
    assert!((h.cursor().1 as usize) < bar);
    h.keys("10xk");
    assert_eq!(h.rows()[bar + 1..28].to_vec(), below);
    // Closing one leaves the other.
    h.keys("bp");
    assert_eq!(previews_shown(&h.screen()), 1);
}

/// Typing in one window above what another's preview shows doesn't shift it.
#[test]
fn a_preview_keeps_its_place_as_another_window_types() {
    let mut h = Harness::empty(60, 30);
    h.files.insert("r.md".into(), uneven(80).into_bytes());
    h.open("r.md");
    h.keys("bppp60xj");
    h.keys("wbr.md^M");
    let bar = h.mode_line_rows()[0];
    let before = h.columns(32, 60)[..bar].to_vec();
    h.keys("90xk`");
    for i in 1..=12 {
        h.keys("Some more words, and a whole paragraph of them.^M^M");
        h.tick(i * 1000);
    }
    assert!(h.text().starts_with("Some more"));
    assert_eq!(h.columns(32, 60)[..bar].to_vec(), before);
}

/// A preview is about the current window only: a preview left alone in another,
/// its file's pane closed, neither follows this one nor is closed by it.
#[test]
fn xp_leaves_other_windows_previews_alone() {
    let mut h = Harness::empty(60, 30);
    h.files.insert("r.md".into(), uneven(80).into_bytes());
    h.open("r.md");
    h.keys("wbr.md^M");
    h.keys("<A-z>wpbppppd");
    // The preview alone, above; the file below, with none.
    let bar = h.mode_line_rows()[0];
    assert!(h.cursor().1 < bar as u16);
    let before = h.rows()[..bar].to_vec();
    assert!(!before[0].contains('│'), "{before:?}");
    h.keys("<A-z>wn40xj");
    assert_eq!(h.rows()[..bar], before);
    h.keys("bp");
    assert_eq!(h.rows()[..bar], before);
    assert_eq!(previews_shown(&h.screen()), 1);
    h.keys("bp");
    assert_eq!(previews_shown(&h.screen()), 0);
    assert_eq!(h.rows()[..bar], before);
}

/// On a screen too narrow for panes, the preview is a window below, which
/// goes with the one it was opened from.
#[test]
fn a_preview_in_a_window_of_its_own_goes_with_its_source() {
    let mut h = Harness::empty(30, 40);
    h.files.insert("r.md".into(), uneven(80).into_bytes());
    h.open("r.md");
    h.keys("bp");
    assert_eq!(h.mode_line_rows().len(), 2);
    h.keys("<A-z>wp40xj");
    let part = h.rows()[h.cursor().1 as usize].clone();
    // A window opened between them changes nothing.
    h.keys("wbother^M<A-z>wpxjxk");
    let last = h.mode_line_rows()[1];
    assert!(!part.is_empty());
    let words = part.trim_start_matches("# ").to_string();
    assert!(
        h.rows()[last..]
            .iter()
            .any(|r| words.starts_with(r) && !r.is_empty()),
        "{part}: {}",
        h.screen()
    );
    h.keys("bp");
    assert_eq!(h.mode_line_rows().len(), 2);
}

/// Two previews of a file of different widths have a buffer each; the extra
/// one is gone once it's closed.
#[test]
fn an_extra_preview_goes_when_its_closed() {
    let mut h = Harness::empty(60, 30);
    h.files.insert("r.md".into(), DOC.as_bytes().to_vec());
    h.open("r.md");
    let previews = |h: &mut Harness| {
        h.keys("^P");
        let n = h.screen().matches("preview").count();
        h.keys("q");
        n
    };
    // Split with its window, it shares the buffer.
    h.keys("bpwh");
    assert_eq!(previews_shown(&h.screen()), 2);
    assert_eq!(previews(&mut h), 1);
    // The file's pane closed below, that preview has the whole width.
    h.keys("pppd");
    assert_eq!(previews_shown(&h.screen()), 1);
    assert_eq!(previews(&mut h), 2);
    h.keys("pd");
    assert_eq!(h.mode_line_rows().len(), 1);
    assert_eq!(previews(&mut h), 1);
}

/// The wheel over the file scrolls its preview too, whichever window is
/// current; the cursor stays where it was in the preview if that's current.
#[test]
fn the_wheel_over_the_file_scrolls_its_preview() {
    use zilch_core::MouseKind::ScrollDown;
    let mut h = editing("r.md", &uneven(80));
    // In the preview.
    h.keys("bp");
    let first = h.columns(32, 60);
    h.mouse(ScrollDown, 3, 5);
    h.mouse(ScrollDown, 3, 5);
    let (left, right) = (h.columns(0, 30), h.columns(32, 60));
    assert_ne!(right, first);
    let part = |rows: &[String]| {
        let at = rows.iter().position(|r| r.contains("Short 6.")).unwrap();
        at as i32
    };
    assert!(
        (part(&left) - part(&right)).abs() <= 5,
        "{left:?} {right:?}"
    );
    assert!(h.cursor().0 >= 32, "still in the preview");
    // The preview's own wheel takes its cursor along, and the file follows
    // it; and it stays.
    h.tick(500);
    h.mouse(ScrollDown, 3, 45);
    h.mouse(ScrollDown, 3, 45);
    assert_ne!(h.columns(0, 30)[..18], left[..18]);
    let scrolled = (h.columns(0, 30), h.columns(32, 60));
    h.tick(1000);
    assert_eq!((h.columns(0, 30), h.columns(32, 60)), scrolled);
    // From another window.
    h.keys("wh<A-z>wnpp");
    h.files.insert("b.txt".into(), b"b\n".to_vec());
    h.keys("wcb.txt^M");
    let bar = h.mode_line_rows()[0];
    let current = h.cursor();
    let other = if current.1 as usize > bar {
        1
    } else {
        bar as u16 + 2
    };
    let before = h.rows();
    for _ in 0..4 {
        h.mouse(ScrollDown, other, 5);
    }
    assert_eq!(h.cursor(), current);
    let row = other as usize;
    let cut = |r: &str| r.chars().skip(32).collect::<String>();
    assert_ne!(cut(&h.rows()[row]), cut(&before[row]));
}

/// The right-hand pane's rows.
fn preview_rows(h: &Harness) -> Vec<String> {
    let row = |r: &String| r.chars().skip(32).collect::<String>().trim().to_string();
    // The text, not the mode line, which shows which pane is current.
    h.rows()[..18].iter().map(row).collect()
}

/// Laid out again on one page, for an edit, a preview keeps its place on the
/// others.
#[test]
fn a_preview_keeps_its_place_on_another_page() {
    let mut h = editing("r.md", &uneven(80));
    h.keys("bp<A-#>1^M<C-End>");
    let there = (preview_rows(&h), h.cursor());
    h.keys("<A-#>0^Mpp`New.<Esc>");
    h.tick(1000);
    assert!(preview_rows(&h)[0].contains("New."), "{}", h.screen());
    h.keys("<A-#>1^M");
    assert_eq!((preview_rows(&h), h.cursor()), there);
    // And over a restart.
    h.keys("<A-#>0^M");
    h.files.insert("r.md".into(), h.text().into_bytes());
    let mut n = restarted(&h, &["r.md"]);
    n.keys("<A-#>1^M");
    assert_eq!((preview_rows(&n), n.cursor()), there);
}

/// One scrolled is still there after a restart, and so is its source, which
/// followed it, partway into a paragraph.
#[test]
fn a_restored_preview_stays_where_it_was_scrolled() {
    use zilch_core::MouseKind::ScrollDown;
    let mut h = editing("r.md", &uneven(80));
    h.keys("bp");
    let start = preview_rows(&h);
    h.keys("pp");
    let unscrolled = h.columns(0, 30);
    for _ in 0..10 {
        h.mouse(ScrollDown, 3, 45);
    }
    // The source went with it.
    assert_ne!(preview_rows(&h), start);
    assert_ne!(h.columns(0, 30), unscrolled);
    // And then the source a little, into a paragraph.
    h.tick(1000);
    h.mouse(ScrollDown, 3, 5);
    h.mouse(ScrollDown, 3, 5);
    let file = h.columns(0, 30);
    assert!(file[0].starts_with("words"), "{}", h.screen());
    let (scrolled, cursor) = (preview_rows(&h), h.cursor());
    let mut n = restarted(&h, &["r.md"]);
    n.tick(1000);
    assert_eq!((preview_rows(&n), n.cursor()), (scrolled, cursor));
    assert_eq!(n.columns(0, 30), file);
}

/// A session's preview comes back at the same place in its file on a screen
/// of another width, where its lines are others.
#[test]
fn a_restored_preview_keeps_its_place_at_another_width() {
    let long = "Many words that go on and on over several rows of a narrow window. ";
    let text: String = (1..60)
        .map(|n| format!("Start{n} {}\n\n", long.repeat(3)))
        .collect();
    let mut h = editing("r.md", &text);
    h.keys("bp<C-End>150xk");
    // The last paragraph that starts on the screen.
    let last = |h: &Harness| -> usize {
        let right = |r: &String| r.split_once('│').map(|(_, r)| r.to_string());
        let rows = h.rows().iter().filter_map(right).collect::<Vec<_>>();
        let rows = rows[..19].join(" ");
        let (_, after) = rows.rsplit_once("Start").unwrap();
        after.split(' ').next().unwrap().parse().unwrap()
    };
    let before = last(&h);
    let session = h.editor.session().unwrap();
    let mut n = Harness::empty(150, 20);
    n.files.insert("r.md".into(), text.into_bytes());
    n.editor.restore_session(&session, false);
    n.service();
    n.tick(1000);
    assert!(
        (before..before + 6).contains(&last(&n)),
        "{before} {}",
        n.screen()
    );
    assert!(n.cursor().0 > 31, "in the preview");
}

/// Nor is one made of a file too big for it: laying out 100 MB took a
/// phone's memory, and the system with it.
#[test]
fn a_file_too_big_has_no_preview() {
    let text = "Words and more words.\n".repeat(700_000);
    let mut h = editing("huge.md", &text);
    h.keys("bp");
    assert_eq!(h.message(), "huge.md is too big to preview: over 15 MB.");
    // No pane for it: no divider, and the cursor still in the file.
    assert!(h.rows()[..5].iter().all(|r| !r.contains('│')));
    assert_eq!(h.cursor(), (0, 0));
}

/// One open closes once its file grows too big, before it's laid out
/// again.
#[test]
fn a_preview_closes_when_its_file_grows_too_big() {
    let mut h = editing("r.md", DOC);
    h.keys("bppp");
    assert!(h.rows()[0].contains('│'));
    h.paste(&"Words and more words.\n".repeat(700_000));
    assert_eq!(
        h.message(),
        "r.md is too big to preview now: over 15 MB, so its preview closed."
    );
    assert!(h.rows()[..5].iter().all(|r| !r.contains('│')));
}

/// New: the source follows the preview's cursor, as the preview follows
/// the source's: at the same place, straight across from it, give or take
/// an eighth of the window, the preview staying current (the user's,
/// 2026-12-28).
#[test]
fn the_source_follows_the_previews_cursor() {
    use zilch_core::MouseKind::{ScrollDown, ScrollUp};
    let long: String = (1..=60).map(|i| format!("Paragraph {i}.\n\n")).collect();
    let mut h = editing("r.md", &long);
    h.keys("bp");
    let across = |h: &Harness, text: &str| {
        let row = h.cursor().1 as usize;
        assert!(h.columns(32, 60)[row].starts_with(text), "{}", h.screen());
        let left = h.columns(0, 30);
        let at = left.iter().position(|r| r.starts_with(text));
        assert!(
            at.is_some_and(|at| at.abs_diff(row) <= 2),
            "{text}: {}",
            h.screen()
        );
        assert!(h.cursor().0 > 30, "still in the preview");
    };
    // By keys.
    h.keys("40xj");
    across(&h, "Paragraph 21.");
    // By a click.
    let row = h.cursor().1 - 4;
    h.click(row, 40);
    across(&h, "Paragraph 19.");
    // Scrolled, its cursor staying: the source scrolls to keep its own
    // across from it.
    let row = h.cursor().1;
    h.tick(1000);
    h.mouse(ScrollDown, 3, 45);
    h.mouse(ScrollDown, 3, 45);
    assert_eq!(h.cursor().1, row - 6);
    across(&h, "Paragraph 19.");
    // Return goes into the source, already there.
    h.keys("^M");
    let (col, row) = h.cursor();
    assert!(col < 30);
    assert!(h.columns(0, 30)[row as usize].starts_with("Paragraph 19."));
    // The wheel over the preview, with the source current: the source
    // scrolls with it.
    h.tick(1000);
    h.mouse(ScrollUp, 3, 45);
    h.mouse(ScrollUp, 3, 45);
    let (col, row) = h.cursor();
    assert!(col < 30);
    assert!(h.columns(0, 30)[row as usize].starts_with("Paragraph 19."));
    let right = h.columns(32, 60);
    let at = right.iter().position(|r| r.starts_with("Paragraph 19."));
    assert!(
        at.is_some_and(|at| at.abs_diff(row as usize) <= 2),
        "{}",
        h.screen()
    );
}

/// Return at the end of a line in the preview goes to the end of its line in
/// the source, not a character short of it; on an empty line, to the empty
/// line between the same two in the source (the user's, 2026-12-28).
#[test]
fn return_at_the_end_of_a_preview_line_goes_to_its_end() {
    let mut h = editing("r.md", "Paragraph 1.\n\n# A heading\n\nLast one\n");
    h.keys("bp<End>^M");
    assert_eq!(h.editor.cursor_position(), "Paragraph 1.".len());
    // Back into the preview, on the heading.
    let row = h
        .columns(32, 60)
        .iter()
        .position(|r| r.starts_with("A heading"));
    h.click(row.unwrap() as u16, 34);
    assert!(h.cursor().0 > 30);
    h.keys("<End>^M");
    assert_eq!(
        h.editor.cursor_position(),
        "Paragraph 1.\n\n# A heading".len()
    );
    // On an empty line: the empty line between them in the source.
    h.click(1, 34);
    assert!(h.cursor().0 > 30);
    h.keys("^M");
    assert_eq!(h.editor.cursor_position(), "Paragraph 1.\n".len());
}

/// New: a diff of a buffer with its file, beside it: every line, those taken
/// out put back with `- `, those added with `+ `; compared again when it's
/// saved (the user's, 2026-12-28).
#[test]
fn a_diff_shows_the_buffer_against_its_file() {
    let mut h = editing("a.txt", "one\ntwo\nthree\n");
    h.keys("<C-End>`four<Esc><C-Home>xj`2<Esc>");
    assert_eq!(h.text(), "one\n2two\nthree\nfour");
    // From the first line, so the diff starts at its own.
    h.keys("<C-Home>bdd");
    assert!(h.cursor().0 > 30, "in the diff: {}", h.screen());
    assert_eq!(
        h.columns(32, 60)[..5],
        ["  one", "- two", "+ 2two", "  three", "+ four"],
        "{}",
        h.screen()
    );
    // The marks in their colours, what's changed tinted.
    assert_eq!(styled_from(&h, 32, 1, Kind::Removed), "- ");
    assert_eq!(styled_from(&h, 32, 2, Kind::Added), "+ ");
    assert_eq!(tinted(&h, 32, 1, Tint::Removed), [("two".into(), None)]);
    assert_eq!(tinted(&h, 32, 2, Tint::Added), [("2two".into(), None)]);
    // Saved: the same as its file.
    h.keys("^M^S");
    assert_eq!(
        h.columns(32, 60)[..4],
        ["  one", "  2two", "  three", "  four"],
        "{}",
        h.screen()
    );
    // It closes as it opened.
    h.keys("bdd");
    assert!(!h.screen().contains("diff"), "{}", h.screen());
    // Not of a buffer with no file.
    let mut none = Harness::empty(60, 20);
    none.keys("bdd");
    assert!(
        none.screen().contains("has no file to compare with."),
        "{}",
        none.screen()
    );
}

/// A session brings a diff back as a diff.
#[test]
fn a_restored_diff_is_a_diff() {
    let mut h = editing("a.txt", "one\ntwo\n");
    h.keys("bdd");
    let mut n = restarted(&h, &["a.txt"]);
    n.tick(1000);
    assert_eq!(n.columns(32, 60)[..2], ["  one", "  two"], "{}", n.screen());
    assert!(n.screen().contains("┴ R   Dif"), "{}", n.screen());
}

/// A line changed but mostly alike shows once, `~ ` before it, the words
/// taken out struck through and those put in marked; the cursor goes with
/// it (the user's, 2026-12-28).
#[test]
fn a_changed_line_shows_once_with_its_changes() {
    let mut h = editing("a.rs", "let x = 12;\nend\n");
    // The file, as the diff reads it.
    h.files
        .insert("a.rs".into(), b"let x = 45;\nend\n".to_vec());
    h.keys("bdd");
    assert_eq!(
        h.columns(32, 60)[..2],
        ["~ let x = 4512;", "  end"],
        "{}",
        h.screen()
    );
    assert_eq!(styled_from(&h, 32, 0, Kind::Changed), "~ ");
    // In Rust's colours, a number, with the old one struck through.
    let number = Some(Kind::Number);
    assert_eq!(tinted(&h, 32, 0, Tint::Deleted), [("45".into(), number)]);
    assert_eq!(tinted(&h, 32, 0, Tint::Added), [("12".into(), number)]);
    assert_eq!(styled_from(&h, 32, 0, Kind::Keyword), "let");
    // From the source, the cursor on the ";" is on it in the diff.
    h.keys("^M<C-Home>");
    h.keys(&"<Right>".repeat(10));
    // Into the diff, its cursor where it followed to.
    h.keys("pn");
    let (col, row) = h.cursor();
    assert_eq!((col, row), (32 + 14, 0), "{}", h.screen());
}

/// `bdc` compares the buffer with another file: one not open as it is on
/// disk (the user's, 2026-12-28).
#[test]
fn a_buffer_compares_with_another_file() {
    let mut h = editing("a.txt", "one\ntwo\n");
    h.files.insert("b.txt".into(), b"one\n2\n".to_vec());
    h.keys("bdcb.txt\r");
    assert_eq!(
        h.columns(32, 60)[..3],
        ["  one", "- 2", "+ two"],
        "{}",
        h.screen()
    );
    // From the diff, another in its place.
    h.files
        .insert("c.txt".into(), b"one\ntwo\nthree\n".to_vec());
    h.keys("bdcc.txt\r");
    assert_eq!(
        h.columns(32, 60)[..3],
        ["  one", "  two", "- three"],
        "{}",
        h.screen()
    );
    assert_eq!(h.screen().matches('┴').count(), 1, "{}", h.screen());
    // Kept in the session, and made again.
    let mut n = restarted(&h, &["a.txt", "c.txt"]);
    n.tick(1000);
    assert_eq!(n.columns(32, 60)[2], "- three", "{}", n.screen());
    // A file that isn't there: no diff.
    h.keys("bdcnone.txt\r");
    assert!(
        h.message().contains("Can't read none.txt"),
        "{}",
        h.message()
    );
    assert_eq!(h.screen().matches('┴').count(), 0, "{}", h.screen());
}

/// A diff's mode line says what it's with: the other file or buffer, git's
/// commit, or the file as it's saved (the user's, 2026-12-29).
#[test]
fn a_diff_says_what_it_is_with() {
    let mut h = Harness::empty(100, 20);
    h.files.insert("a.txt".into(), b"one\n".to_vec());
    h.files.insert("b.txt".into(), b"two\n".to_vec());
    h.git.insert(("a.txt".into(), 2), b"zero\n".to_vec());
    h.open("a.txt");
    for (keys, name) in [
        ("bdd", "Diff with saved"),
        ("bdcb.txt\r", "Diff with b.txt"),
        ("bdg2\r", "Diff with HEAD~2"),
    ] {
        h.keys(keys);
        assert!(
            h.screen().contains(&format!("┴ R   {name} ")),
            "{keys}: {}",
            h.screen()
        );
        h.keys("q");
    }
    // Side by side too.
    h.keys("bdg2\rbdt");
    assert!(
        h.screen().contains("┴ R   Diff with HEAD~2 "),
        "{}",
        h.screen()
    );
    h.keys("q");
    // Another buffer, open in Zilch.
    h.open("b.txt");
    h.keys("bdca.txt\r");
    assert!(
        h.screen().contains("┴ R   Diff with a.txt "),
        "{}",
        h.screen()
    );
}

/// `bdg` compares the buffer with its file as git has it, a number of
/// commits back from HEAD, nothing typed being HEAD itself (the user's,
/// 2026-12-29).
#[test]
fn a_buffer_compares_with_git_s() {
    let mut h = editing("a.txt", "one\ntwo\n");
    h.git.insert(("a.txt".into(), 0), b"one\n".to_vec());
    h.git.insert(("a.txt".into(), 2), b"zero\none\n".to_vec());
    h.keys("bdg");
    assert!(
        h.screen().contains("commits back from HEAD (0):"),
        "{}",
        h.screen()
    );
    h.keys("\r");
    assert_eq!(h.columns(32, 60)[..2], ["  one", "+ two"], "{}", h.screen());
    // Named for the commit, in the buffer list.
    h.keys("^P");
    assert!(h.screen().contains("a.txt diff HEAD"), "{}", h.screen());
    h.keys("q");
    // Saved, it's still HEAD's.
    h.keys("^M^S");
    assert_eq!(h.columns(32, 60)[1], "+ two", "{}", h.screen());
    // From the diff, another in its place; HEAD~2 is as good as 2.
    h.keys("pnbdgHEAD~2\r");
    assert_eq!(
        h.columns(32, 60)[..3],
        ["- zero", "  one", "+ two"],
        "{}",
        h.screen()
    );
    assert_eq!(h.screen().matches('┴').count(), 1, "{}", h.screen());
    // Kept in the session, and made again.
    let mut n = restarted(&h, &["a.txt"]);
    n.tick(1000);
    assert_eq!(n.columns(32, 60)[0], "- zero", "{}", n.screen());
    // Not a number, or not in git: no diff.
    h.keys("bdgx\r");
    assert_eq!(h.message(), "x isn't a number of commits back.");
    h.keys("bdg5\r");
    assert!(
        h.message().contains("Can't read a.txt at HEAD~5"),
        "{}",
        h.message()
    );
    assert_eq!(h.screen().matches('┴').count(), 0, "{}", h.screen());
    // Not of a buffer with no file.
    let mut none = Harness::empty(60, 20);
    none.keys("bdg");
    assert!(
        none.screen().contains("has no file to compare with."),
        "{}",
        none.screen()
    );
}

/// A file open in Zilch is compared as it is, unsaved changes and all, and
/// again as it changes.
#[test]
fn a_buffer_compares_with_another_as_it_is() {
    let mut h = editing("b.txt", "one\n2\n");
    // Changed, not saved.
    h.keys("<C-End>`3<Esc>");
    h.files.insert("a.txt".into(), b"one\ntwo\n".to_vec());
    h.open("a.txt");
    h.keys("bdcb.txt\r");
    assert_eq!(
        h.columns(32, 60)[..4],
        ["  one", "- 2", "- 3", "+ two"],
        "{}",
        h.screen()
    );
    // b.txt changed again, in the window beside.
    h.keys("^Mwxb.txt\r<C-Home>xj`x<Esc>wxa.txt\r");
    h.tick(1000);
    assert_eq!(
        h.columns(32, 60)[..4],
        ["  one", "- x2", "- 3", "+ two"],
        "{}",
        h.screen()
    );
}

/// From a Markdown preview, `bdc` compares its file, beside the file.
#[test]
fn a_preview_compares_its_file() {
    let mut h = editing("a.md", "# A\n");
    h.files.insert("b.md".into(), b"# B\n".to_vec());
    h.keys("bp");
    assert!(h.screen().contains("┴ R   Pre"), "{}", h.screen());
    h.keys("bdcb.md\r");
    // Its file's diff, the preview still open; with no room beside the
    // file, in a window below.
    let screen = h.screen();
    assert!(screen.contains("~ # BA"), "{screen}");
    assert!(
        screen.contains(" R   Diff") && screen.contains("┴ Preview"),
        "{screen}"
    );
}

/// The text tinted in the left pane (the file, beside a diff) in row `row`.
fn tinted_left(h: &Harness, row: usize) -> String {
    (h.editor.render().rows[row].spans.iter())
        .filter(|s| matches!(s.style, Style::Diff(Tint::Added, _)) && s.col < 30)
        .map(|s| s.text.as_str())
        .collect()
}

/// Each row's change mark in column `col`: `g` green, `r` red, `y` yellow,
/// `m` the scroll marker, `.` none.
fn marks(h: &Harness, col: u16) -> String {
    let rows = h.editor.render().rows;
    let rows = &rows[..rows.len().saturating_sub(2)];
    (rows.iter())
        .map(|row| {
            let span = row.spans.iter().find(|s| {
                let width = s.text.chars().count() as u16;
                s.col <= col && col < s.col + width.max(1)
            });
            match span.map(|s| s.style) {
                Some(Style::ChangeMark(Tint::Added, _)) => 'g',
                Some(Style::ChangeMark(Tint::Removed, _)) => 'r',
                Some(Style::ChangeMark(Tint::Changed, _)) => 'y',
                Some(Style::ScrollMarker(_)) => 'm',
                _ => '.',
            }
        })
        .collect()
}

/// A hundred lines, the 20th changed, the 50th taken out, one put in
/// after the 80th; the file as it was.
fn changed_hundred() -> Harness {
    let line = |i: usize| format!("line {i}\n");
    let mut text = String::new();
    for i in 1..=100 {
        match i {
            20 => text.push_str("line 20 changed\n"),
            50 => {}
            80 => text.push_str("line 80\nput in\n"),
            _ => text.push_str(&line(i)),
        }
    }
    let mut h = editing("a.txt", &text);
    let file: String = (1..=100).map(line).collect();
    h.files.insert("a.txt".into(), file.into_bytes());
    h
}

/// New: where a diff's changes are in the whole file, in its pane's last
/// column, under the scroll marker; side by side, in the file's too (the
/// user's, 2026-12-29).
#[test]
fn the_last_column_marks_where_the_changes_are() {
    let mut h = changed_hundred();
    h.keys("bdd");
    // Inline: the diff's, yellow where a line changed, red where one was
    // taken out, green where one was put in; the file's, none.
    assert_eq!(marks(&h, 59), "mm.y....r.....g...", "{}", h.screen());
    assert_eq!(marks(&h, 29), "mm................");
    // Side by side, the file's too.
    h.keys("bdt");
    assert_eq!(marks(&h, 59), "mm.y....r.....g...", "{}", h.screen());
    assert_eq!(marks(&h, 29), "mm.y....r.....g...", "{}", h.screen());
    // The marker goes over them.
    h.keys("^M<C-End>");
    assert_eq!(marks(&h, 29), "...y....r.....g.mm", "{}", h.screen());
    // With the whole file on screen, none: the tints show.
    let mut small = editing("b.txt", "one\ntwo\n");
    small.files.insert("b.txt".into(), b"one\n".to_vec());
    small.keys("bdd");
    assert_eq!(marks(&small, 59), "..................");
}

/// `bdn` and `bdp` go to the next and the previous change, from the file
/// or the diff (the user's, 2026-12-29).
#[test]
fn keys_go_from_change_to_change() {
    let mut h = changed_hundred();
    h.keys("bdd^M");
    let line = |h: &Harness| {
        let at = h.editor.cursor_position();
        h.text().chars().take(at).filter(|&c| c == '\n').count()
    };
    assert_eq!(line(&h), 0);
    // From the file: the line changed, the line after the one taken out,
    // and the one put in.
    for want in [19, 49, 79] {
        h.keys("bdn");
        assert_eq!(line(&h), want, "{}", h.screen());
    }
    h.keys("bdn");
    assert_eq!(h.message(), "No more changes below.");
    assert_eq!(line(&h), 79);
    h.keys("bdp");
    assert_eq!(line(&h), 49);
    // A count goes that many.
    h.keys("2bdp");
    assert_eq!(h.message(), "No more changes above.");
    assert_eq!(line(&h), 19);
    // From the diff, by its own lines: the line taken out, shown there.
    h.keys("pnbdn");
    let at = h.editor.cursor_position();
    let rest: String = h.text().chars().skip(at).take(9).collect();
    assert_eq!(rest, "- line 50", "{}", h.screen());
    // Without a diff, it says how to open one.
    h.keys("bdd");
    h.keys("bdn");
    assert!(h.message().contains("no diff open"), "{}", h.message());
}

/// `bdt`: side by side, the file as it was beside the buffer, which shows
/// what it puts in (the user's, 2026-12-28).
#[test]
fn a_diff_side_by_side() {
    let mut h = editing("a.rs", "one\nlet x = 12;\nend\nnew\n");
    h.files
        .insert("a.rs".into(), b"one\nlet x = 45;\ngone\nend\n".to_vec());
    h.keys("bddbdt");
    assert_eq!(
        h.columns(32, 60)[..4],
        ["one", "let x = 45;", "gone", "end"],
        "{}",
        h.screen()
    );
    let number = Some(Kind::Number);
    assert_eq!(tinted(&h, 32, 1, Tint::Removed), [("45".into(), number)]);
    assert_eq!(tinted(&h, 32, 2, Tint::Removed), [("gone".into(), None)]);
    assert_eq!(tinted_left(&h, 1), "12");
    assert_eq!(tinted_left(&h, 3), "new");
    // Typed before "12": its tint moves with it, till laid out again.
    h.keys("^M<C-Home><Down>");
    h.keys(&"<Right>".repeat(8));
    h.keys("`9<Esc>");
    assert_eq!(h.text(), "one\nlet x = 912;\nend\nnew\n");
    h.tick(1000);
    assert_eq!(tinted_left(&h, 1), "912");
    // Kept in the session.
    let mut n = restarted(&h, &["a.rs"]);
    n.tick(1000);
    assert_eq!(n.columns(32, 60)[0], "one", "{}", n.screen());
    // From the file, inline again, its own tints gone.
    h.keys("bdt");
    assert_eq!(h.columns(32, 60)[0], "  one", "{}", h.screen());
    assert_eq!(tinted_left(&h, 3), "");
    // With the diff closed, it says so.
    h.keys("bdd");
    h.keys("bdt");
    assert!(h.message().contains("no diff open"), "{}", h.message());
}

/// Diffs of one file in two windows each have their own view, and each
/// window its own diff's green (the user's, 2026-12-29).
#[test]
fn diffs_of_one_file_in_two_windows_are_their_own() {
    let mut h = Harness::empty(60, 16);
    h.files
        .insert("a.txt".into(), b"one\ntwo\nthree\nfour\n".to_vec());
    h.open("a.txt");
    h.files
        .insert("a.txt".into(), b"one\n2\nthree\nfour\n".to_vec());
    h.files
        .insert("c.txt".into(), b"one\ntwo\nthree\n".to_vec());
    // A diff beside each window (`wh` goes to the lower), the upper side
    // by side.
    h.keys("whbdd^Mwnbdd^Mbdt");
    assert_eq!(h.columns(32, 60)[0], "one", "{}", h.screen());
    assert_eq!(h.columns(32, 60)[8], "  one", "{}", h.screen());
    assert_eq!(tinted_left(&h, 1), "two");
    assert_eq!(tinted_left(&h, 9), "", "inline: no green");
    // The lower with another file, side by side too: each its own green.
    h.keys("wnbdcc.txt\rbdt");
    assert_eq!(h.columns(32, 60)[8..11], ["one", "two", "three"]);
    assert_eq!(tinted_left(&h, 1), "two");
    assert_eq!(tinted_left(&h, 3), "");
    assert_eq!(tinted_left(&h, 9), "");
    assert_eq!(tinted_left(&h, 11), "four");
    // Kept in the session, each as it was.
    h.keys("wnbdt");
    let mut n = restarted(&h, &["a.txt", "c.txt"]);
    n.tick(1000);
    let screen = n.screen();
    assert!(
        screen.contains("│ one") && screen.contains("│   one"),
        "{screen}"
    );
}
