//! Milestone 4 (first part): pages, window status and sessions. Citations
//! are to the original on the `window-last` branch.

mod harness;

use harness::Harness;
use zilch_core::Session;

fn files(h: &mut Harness) {
    h.files.insert("a.txt".into(), b"apple\nalpha\n".to_vec());
    h.files.insert("b.txt".into(), b"banana\nbeta\n".to_vec());
}

/// 40 columns by 12 rows, editing a.txt.
fn two_files() -> Harness {
    let mut h = Harness::empty(40, 12);
    files(&mut h);
    h.open("a.txt");
    h
}

fn mode_lines(h: &Harness) -> Vec<(usize, String)> {
    h.rows()
        .into_iter()
        .enumerate()
        .filter(|(_, r)| r.contains("UTF-8"))
        .map(|(i, r)| (i, r.split_whitespace().next().unwrap_or("").to_string()))
        .collect()
}

// ---- Pages -----------------------------------------------------------------

#[test]
fn plus_and_minus_stop_at_the_ends() {
    // PAGE.RAT:111-139.
    let mut h = two_files();
    h.keys("+");
    assert_eq!(h.message(), "This is the last page!");
    h.keys("-");
    assert_eq!(h.message(), "This is the first page!");
    assert_eq!(h.bells, 2);
}

#[test]
fn a_new_page_copies_the_current_one() {
    // PAGE.RAT:8-30: a page that doesn't exist starts as a copy, with its
    // own cursors.
    let mut h = two_files();
    h.keys("wvb.txt^M");
    h.keys("#3^M");
    assert_eq!(h.message(), "Page 3");
    assert_eq!(mode_lines(&h), [(5, "a.txt".into()), (10, "b.txt".into())]);
    h.keys("jwo");
    assert_eq!(mode_lines(&h), [(10, "b.txt".into())]);
    h.keys("-");
    assert_eq!(h.message(), "Page 0");
    assert_eq!(mode_lines(&h), [(5, "a.txt".into()), (10, "b.txt".into())]);
    assert_eq!(h.cursor(), (0, 6));
    h.keys("+");
    assert_eq!(h.message(), "Page 3");
    assert_eq!(h.cursor(), (0, 1));
    // Edits show on every page.
    h.keys("`x`-");
    assert_eq!(h.rows()[7], "xbeta");
}

#[test]
fn negative_pages_are_skipped_by_plus_and_minus() {
    let mut h = two_files();
    h.keys("#-1^M");
    assert_eq!(h.message(), "Page -1");
    h.keys("+");
    assert_eq!(h.message(), "Page 0");
    h.keys("-");
    assert_eq!(h.message(), "This is the first page!");
    // An empty answer is page 0 (ho_ctoi).
    h.keys("#5^M#^M");
    assert_eq!(h.message(), "Page 0");
}

#[test]
fn the_buffer_list_returns_to_the_page() {
    let mut h = two_files();
    h.keys("#2^Mwcb.txt^Mwl");
    assert!(h.screen().contains("b.txt"));
    h.keys("^M");
    assert_eq!(mode_lines(&h), [(10, "b.txt".into())]);
    h.keys("%");
    assert!(h.message().ends_with("Page: 2"));
}

#[test]
fn window_status() {
    // WINDOW.RAT:321-357, with the line added and without the date.
    let mut h = two_files();
    h.keys("%");
    assert_eq!(
        h.message(),
        "Mod: N  Size: 12  Line: 1/3  Pos: 1 (0%)  Col: 1  Page: 0"
    );
    h.keys("jll`x`%");
    assert_eq!(
        h.message(),
        "Mod: Y  Size: 13  Line: 2/3  Pos: 10 (69%)  Col: 4  Page: 0"
    );
}

// ---- Sessions --------------------------------------------------------------

/// Saves the session as JSON and restores it into a new editor.
fn round_trip(h: &Harness, width: u16, height: u16) -> Harness {
    let session = h.editor.session().expect("a session");
    let json = serde_json::to_string_pretty(&session).unwrap();
    let back: Session = serde_json::from_str(&json).unwrap();
    assert_eq!(back, session);
    let mut n = Harness::empty(width, height);
    n.files = h.files.clone();
    n.editor.restore_session(&back, false);
    n.service();
    n
}

#[test]
fn a_session_restores_pages_windows_and_places() {
    let mut h = two_files();
    h.keys("j,ll.wvb.txt^Mjll=");
    h.keys("#1^Mwo");
    let mut n = round_trip(&h, 40, 12);
    // Page 1 is current, with b.txt alone.
    assert_eq!(mode_lines(&n), [(10, "b.txt".into())]);
    assert_eq!(n.cursor(), (2, 1));
    n.keys("%");
    assert!(n.message().ends_with("Page: 1"));
    // Page 0 as it was, b.txt's window current.
    n.keys("-");
    assert_eq!(mode_lines(&n), [(5, "a.txt".into()), (10, "b.txt".into())]);
    assert_eq!(n.cursor(), (2, 7));
    // The marks in a.txt, and the saved location in b.txt.
    n.keys("wp^D");
    assert_eq!(n.text(), "apple\npha\n");
    n.keys("wnt^");
    assert_eq!(n.cursor(), (2, 7));
}

#[test]
fn a_session_keeps_the_search_string_and_macros() {
    let mut h = two_files();
    h.keys("/ph^M[`-`j]xr1wvb.txt^M[ll]");
    let mut n = round_trip(&h, 40, 12);
    n.keys("wpt/^M");
    assert_eq!(n.cursor(), (4, 1));
    n.keys("tx1");
    assert_eq!(n.text(), "-apple\nalpha\n");
    n.keys("txm");
    assert_eq!(n.cursor(), (2, 0));
}

#[test]
fn macros_with_special_characters_survive() {
    let mut h = two_files();
    h.keys("[`#\\^<x>`]");
    let mut n = round_trip(&h, 40, 12);
    n.keys("txm");
    assert_eq!(n.text(), "#^<x>apple\nalpha\n");
}

#[test]
fn unread_pages_keep_their_places() {
    // A page never shown after restoring is saved as it was restored.
    let mut h = two_files();
    h.keys("#1^Mwcb.txt^Mjl-");
    let n = round_trip(&h, 40, 12);
    let again = n.editor.session().unwrap();
    assert_eq!(again, h.editor.session().unwrap());
    assert_eq!(again.pages[1].windows[0].cursor, [2, 2]);
}

#[test]
fn a_different_screen_equalizes_the_windows() {
    let mut h = two_files();
    h.keys("wvb.txt^M3we");
    let n = round_trip(&h, 40, 22);
    assert_eq!(
        mode_lines(&n).iter().map(|m| m.0).collect::<Vec<_>>(),
        [10, 20]
    );
}

#[test]
fn no_session_without_a_file() {
    let h = Harness::empty(40, 12);
    assert!(h.editor.session().is_none());
}

#[test]
fn a_session_with_a_missing_file_says_so() {
    let mut h = two_files();
    h.keys("wvb.txt^M");
    let session = h.editor.session().unwrap();
    let mut n = Harness::empty(40, 12);
    n.files.insert("a.txt".into(), b"apple\nalpha\n".to_vec());
    n.editor.restore_session(&session, false);
    n.service();
    assert_eq!(n.message(), "New file: b.txt");
}
