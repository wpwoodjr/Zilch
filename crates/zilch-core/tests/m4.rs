//! Milestone 4 (first part): pages, window status and sessions. Citations
//! are to the original on the `window-last` branch.

mod harness;

use harness::{Harness, without_buttons};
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
    let rows = h.rows();
    let name = |i: usize| {
        // Past a mode's indicator, `<R>` or `<C>`.
        let indicator = |w: &str| w.len() == 3 && w.starts_with('<') && w.ends_with('>');
        let mut words = rows[i].split_whitespace().filter(|w| !indicator(w));
        words.next().unwrap_or("").to_string()
    };
    h.mode_line_rows()
        .into_iter()
        .map(|i| (i, name(i)))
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

/// New: deleting the only window on a page deletes the page, if there's
/// another.
#[test]
fn deleting_the_last_window_deletes_the_page() {
    let mut h = Harness::new(80, 12, "one\n");
    h.keys("wca b c d<Enter>++wh");
    assert_eq!(h.mode_line_rows().len(), 2);
    h.keys("wdwd");
    assert_eq!(h.message(), "Page 2 is gone; this is page 1.");
    assert!(h.rows()[10].starts_with("b "), "{}", h.screen());
    // The other pages keep their numbers; the first goes to the next.
    h.keys("+");
    assert!(h.rows()[10].starts_with("d "), "{}", h.screen());
    h.keys("--wd");
    assert_eq!(h.message(), "Page 0 is gone; this is page 1.");
    // The buffers stay.
    h.keys("wl");
    for name in ["a", "b", "c", "d"] {
        assert!(
            h.screen().contains(&format!(" │ {name} ")),
            "{}",
            h.screen()
        );
    }
    h.keys("q");
    // A negative page only if there's no other; then there's nothing to go to.
    h.keys("#-1<Enter>#1<Enter>wd");
    assert_eq!(h.message(), "Page 1 is gone; this is page 3.");
    h.keys("wd");
    assert_eq!(h.message(), "Page 3 is gone; this is page -1.");
    h.keys("wd");
    assert_eq!(h.message(), "Can't delete window!");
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
    h.keys("q");
    assert_eq!(mode_lines(&h), [(10, "b.txt".into())]);
    h.keys("%");
    assert!(h.message().contains("Page: 2  "));
}

#[test]
fn window_status() {
    // WINDOW.RAT:321-357, with the line and the encoding added and without
    // the date.
    let mut h = two_files();
    h.keys("%");
    assert_eq!(
        h.message(),
        "Mod: N  Size: 12  Line: 1/3  Pos: 1 (0%)  Col: 1  Page: 0  UTF-8"
    );
    h.keys("jll`x`%");
    assert_eq!(
        h.message(),
        "Mod: Y  Size: 13  Line: 2/3  Pos: 10 (69%)  Col: 4  Page: 0  UTF-8"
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
    assert!(n.message().contains("Page: 1  "));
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

/// Squashed windows stay so, and open as high as they were, on a screen of
/// any size; and in sessions from before they could be, a smallest size of 1
/// was only where all windows started.
#[test]
fn a_session_keeps_windows_squashed() {
    use zilch_core::MouseKind::{Drag, Press, Release};
    let mut h = two_files();
    h.keys("wvb.txt^Mwvc.txt^Mwqw#wpwp");
    let names = |h: &Harness| mode_lines(h).iter().map(|m| m.0).collect::<Vec<_>>();
    assert_eq!(names(&h), [3, 7, 10]);
    h.mouse(Press, 3, 10);
    h.mouse(Drag, 10, 10);
    h.mouse(Release, 10, 10);
    assert_eq!(names(&h), [6, 7, 10], "c's is kept");
    let mut n = round_trip(&h, 40, 12);
    assert_eq!(names(&n), [6, 7, 10]);
    n.keys("wn");
    assert_eq!(names(&n), [3, 7, 10]);
    let mut n = round_trip(&h, 40, 24);
    let rows = names(&n);
    assert_eq!(rows[1], rows[0] + 1, "{rows:?}");
    assert_eq!(rows[2], 22);
    n.keys("wn");
    assert_eq!(names(&n), [rows[1] - 4, rows[1], 22]);

    let mut json = serde_json::to_value(h.editor.session().unwrap()).unwrap();
    let windows = json["pages"][0]["windows"].as_array_mut().unwrap();
    for (w, min) in windows.iter_mut().zip([4, 1, 1]) {
        let w = w.as_object_mut().unwrap();
        w.remove("smallest");
        w.insert("min_height".into(), min.into());
    }
    let old: Session = serde_json::from_value(json).unwrap();
    let mut n = Harness::empty(40, 12);
    n.files = h.files.clone();
    n.editor.restore_session(&old, false);
    n.service();
    let smallest = |h: &Harness| {
        let s = h.editor.session().unwrap();
        s.pages[0]
            .windows
            .iter()
            .map(|w| w.smallest)
            .collect::<Vec<_>>()
    };
    assert_eq!(smallest(&n), [4, 0, 0]);
    assert_eq!(smallest(&h), [0, 0, 2]);
}

/// The button of a window that was fitted still puts the sizes back, and the
/// others their first lines, unless the screen's another size.
#[test]
fn a_session_keeps_a_fit() {
    let mut h = Harness::empty(40, 24);
    for name in ["a.txt", "b.txt", "c.txt"] {
        let lines = (1..=60)
            .map(|n| format!("{name} {n}\n"))
            .collect::<String>();
        h.files.insert(name.into(), lines.into_bytes());
    }
    // b.txt has twelve lines, so the others shrink, but aren't squashed.
    let short = b"b\nb\nb\nb\nb\nb\nb\nb\nb\nb\nb\nb".to_vec();
    h.files.insert("b.txt".into(), short);
    let group = ["a.txt", "b.txt", "c.txt"].map(String::from).to_vec();
    h.editor.open_file_groups(&[group], false);
    h.service();
    // The cursors low in their windows, so that c.txt's scrolls as it shrinks.
    h.keys("jjjjjj");
    h.keys("wnwnjjjjj");
    h.keys("wp");
    let before = h.screen();
    let windows_before = h.rows()[..23].to_vec();
    let bars = h.mode_line_rows();
    h.keys("wf");
    let fitted = h.screen();
    assert_ne!(h.mode_line_rows(), bars);
    let c = h.mode_line_rows()[1] + 1;
    assert_eq!(h.rows()[c], "c.txt 6", "it scrolled");
    let click = |h: &mut Harness, symbol: char| {
        let row = h.mode_line_rows()[1];
        let bar = h.rows()[row].clone();
        let col = bar.chars().position(|c| c == symbol);
        h.click(row as u16, col.expect(&bar) as u16);
    };

    let mut n = round_trip(&h, 40, 24);
    assert_eq!(n.screen(), fitted);
    // Saved again as it was, and from another page, with its own fit, which
    // is put back by itself.
    let mut n2 = round_trip(&n, 40, 24);
    click(&mut n, '-');
    assert_eq!(n.screen(), before);
    n2.keys("#1^M");
    // The copy of a page has its fit too, to put back by itself.
    click(&mut n2, '-');
    assert_eq!(n2.rows()[..23], windows_before);
    n2.keys("wqwnwf");
    let there = n2.mode_line_rows();
    let mut n2 = round_trip(&n2, 40, 24);
    n2.keys("wf");
    assert_eq!(n2.mode_line_rows(), there);
    n2.keys("-");
    click(&mut n2, '-');
    assert_eq!(n2.rows()[..23], windows_before);
    n2.keys("+");
    assert_eq!(n2.mode_line_rows(), there);
    let row = there[2];
    let col = n2.rows()[row].chars().position(|c| c == '-').unwrap();
    n2.click(row as u16, col as u16);
    assert_eq!(n2.mode_line_rows(), [7, 15, 22]);

    // Another size of screen, or a size changed since: nothing to put back.
    let n = round_trip(&h, 40, 30);
    assert!(n.editor.session().unwrap().pages[0].fitted.is_none());
    h.keys("we");
    let s = h.editor.session().unwrap();
    assert!(s.pages[0].fitted.is_none());

    // One that can't be right isn't used.
    h.keys("wqwf");
    let mut s = h.editor.session().unwrap();
    let fit = s.pages[0].fitted.as_mut().unwrap();
    fit.before[0] += 5;
    let mut n = Harness::empty(40, 24);
    n.files = h.files.clone();
    n.editor.restore_session(&s, false);
    n.service();
    assert!(n.editor.session().unwrap().pages[0].fitted.is_none());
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

/// What's been taken from windows is kept, for when there are lines free, or
/// the screen's larger next time.
#[test]
fn a_session_keeps_what_was_taken_from_windows() {
    use zilch_core::MouseKind::{Drag, Press, Release};
    let rows = |h: &Harness| h.mode_line_rows();
    let mut h = two_files();
    h.keys("wvb.txt^Mwvc.txt^Mwqwpwp");
    assert_eq!(rows(&h), [3, 7, 10]);
    h.mouse(Press, 3, 10);
    h.mouse(Drag, 9, 10);
    h.mouse(Release, 9, 10);
    assert_eq!(rows(&h), [8, 9, 10]);
    let mut n = round_trip(&round_trip(&h, 40, 12), 40, 12);
    assert_eq!(rows(&n), [8, 9, 10]);
    n.keys("5ws");
    assert_eq!(rows(&n), [3, 8, 10]);

    // Saved on a smaller screen: as before that, on the one they were on.
    h.keys("wq");
    h.editor.handle_resize(40, 7);
    h.service();
    assert_eq!(rows(&h).len(), 3);
    assert_ne!(rows(&h), [3, 7, 10]);
    assert_eq!(rows(&round_trip(&h, 40, 12)), [3, 7, 10]);
    // On one larger than that, all the same height.
    assert_eq!(rows(&round_trip(&h, 40, 25)), [7, 15, 23]);

    // Restored on a smaller one, the highest give up their lines, and have
    // them back when it grows.
    h.editor.handle_resize(40, 24);
    h.keys("wq");
    h.mouse(Press, 7, 10);
    h.mouse(Drag, 11, 10);
    h.mouse(Release, 11, 10);
    assert_eq!(rows(&h), [11, 15, 22]);
    let mut n = round_trip(&h, 40, 14);
    let small = rows(&n);
    assert_eq!(small, [4, 8, 12]);
    n.editor.handle_resize(40, 24);
    n.service();
    assert_eq!(rows(&n), [11, 15, 22]);
}

/// Closing either of two neighbours onto the same file joins them, with what
/// they owe the windows squeezed to open it, who have it back when the last
/// closes; after a restart too.
#[test]
fn closing_half_of_a_split_window_joins_it() {
    let restarts: [fn(Harness) -> Harness; 2] = [|h| h, |h| round_trip(&h, 40, 16)];
    for restart in restarts {
        for other in ["", "wp"] {
            let mut h = Harness::empty(40, 16);
            // Long enough not to have blank rows, which aren't given back.
            for name in ["a.txt", "b.txt", "c.txt"] {
                h.files
                    .insert(name.into(), harness::numbered_lines(40).into_bytes());
            }
            h.open("a.txt");
            // The last too low to split, so the one above is squeezed.
            h.keys("wvb.txt^M5ws");
            let before = h.mode_line_rows();
            assert_eq!(before, [12, 14]);
            h.keys("wvc.txt^M");
            let opened = h.mode_line_rows();
            assert_eq!(opened, [10, 12, 14]);
            h.keys("3wewh");
            assert_eq!(h.mode_line_rows().len(), 4);
            h.keys(other);
            let mut h = restart(h);
            h.keys("wd");
            assert_eq!(h.mode_line_rows(), [8, 9, 14], "{other}");
            let mut h = restart(h);
            h.keys("wd");
            assert_eq!(h.mode_line_rows(), before, "{other}");
        }
    }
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

// ---- Macro files and start-up keys -------------------------------------------

#[test]
fn write_and_get_macro_files() {
    // KEY1.BND:257-286: a file named becomes the default.
    let mut h = two_files();
    h.keys("[l]xwm.json^M");
    assert_eq!(h.message(), "Wrote macros to m.json");
    let json = String::from_utf8(h.files["m.json"].clone()).unwrap();
    assert!(json.contains("\"keys\": \"l\""));
    h.keys("[ll]txm");
    assert_eq!(h.cursor(), (2, 0));
    h.keys("xg^M");
    assert_eq!(h.message(), "Read macros from m.json");
    h.keys("txm");
    assert_eq!(h.cursor(), (1, 0));
}

#[test]
fn macro_file_errors() {
    let mut h = two_files();
    h.keys("xw^M");
    assert_eq!(h.message(), "No macro file.");
    h.keys("xgnone.json^M");
    assert_eq!(h.message(), "Can't read none.json");
    h.keys("[xgnone.json^M");
    assert_eq!(h.message(), "You can't read macros while defining a macro!");
    h.files.insert("bad.json".into(), b"{".to_vec());
    h.keys("xgbad.json^M");
    assert!(h.message().starts_with("Can't read bad.json: "));
}

#[test]
fn the_macro_file_is_read_at_start_up() {
    let mut h = two_files();
    h.editor.set_macro_file("macros.json");
    h.editor.read_macro_file();
    h.service();
    assert_eq!(h.message(), "");
    h.files.insert(
        "macros.json".into(),
        br#"{"version": 1, "macros": {"0": [{"keys": "jl"}]}}"#.to_vec(),
    );
    h.editor.read_macro_file();
    h.service();
    h.keys("xm");
    assert_eq!(h.cursor(), (1, 1));
}

#[test]
fn start_up_keys() {
    // EDIT.RAT:371-388, written in bindings-file notation.
    let mut h = two_files();
    // As in bindings files, a space is written \40; others separate keys.
    h.editor.run_keys("j  # down a line\n` h i \\40 ^[\n");
    h.service();
    assert_eq!(h.text(), "apple\nhi alpha\n");
}

// ---- The calculator ----------------------------------------------------------

fn calc_line(h: &Harness) -> String {
    h.rows().last().unwrap().trim_end().to_string()
}

#[test]
fn calculator_rpn() {
    // CALC.BND; WOOD/NEW.DOC:352-372.
    let mut h = two_files();
    h.keys("xc");
    assert_eq!(calc_line(&h), "Calc>  0");
    assert_eq!(h.cursor(), (8, 11));
    h.keys("12^M3+");
    assert_eq!(calc_line(&h), "Calc>  15");
    h.keys("2*");
    assert_eq!(calc_line(&h), "Calc>  30");
    h.keys("4/");
    assert_eq!(calc_line(&h), "Calc>  7.5");
    // Enter twice lifts twice: 2 Enter Enter * squares.
    h.keys("c2^M^M**");
    assert_eq!(calc_line(&h), "Calc>  8");
    h.keys("1.5~");
    assert_eq!(calc_line(&h), "Calc>  -1.5");
    h.keys("i");
    assert_eq!(calc_line(&h), "Calc>  -0.666666666667");
    // Memory, swap and roll.
    h.keys("c7s");
    assert_eq!(calc_line(&h), "Calc>* 7");
    h.keys("c1^M2w-");
    assert_eq!(calc_line(&h), "Calc>* 1");
    h.keys("m+");
    assert_eq!(calc_line(&h), "Calc>* 8");
    h.keys("c1^M2^M3^M4r");
    assert_eq!(calc_line(&h), "Calc>* 3");
    h.keys("rrr");
    assert_eq!(calc_line(&h), "Calc>* 4");
}

#[test]
fn calculator_errors_and_exit() {
    let mut h = two_files();
    h.keys("xc5^M0/");
    assert_eq!(calc_line(&h), "Calc>  Error - clear");
    h.keys("1+");
    assert_eq!(calc_line(&h), "Calc>  Error - clear");
    h.keys("c");
    assert_eq!(calc_line(&h), "Calc>  0");
    // The registers are kept until Zilch exits; text is untouched.
    h.keys("42^Q");
    assert_eq!(h.text(), "apple\nalpha\n");
    h.keys("j");
    assert_eq!(h.cursor(), (0, 1));
    h.keys("xc");
    assert_eq!(calc_line(&h), "Calc>  42");
    h.keys("0i^[");
    assert_eq!(h.message(), "");
    h.keys("xc");
    assert_eq!(calc_line(&h), "Calc>  0");
}

// ---- Shell commands ----------------------------------------------------------

use zilch_core::Response;

fn output(h: &mut Harness, text: &str) {
    let id = h.commands.last().unwrap().0;
    h.editor.handle_response(Response::CommandOutput {
        id,
        text: text.into(),
    });
    h.service();
}

fn finished(h: &mut Harness, status: Option<i32>) {
    let id = h.commands.last().unwrap().0;
    h.editor.handle_response(Response::CommandFinished {
        id,
        result: Ok(status),
    });
    h.service();
}

fn log_text(h: &Harness) -> Vec<String> {
    // The log's rows are above its mode line, below the previous one.
    let rows = h.rows();
    let end = rows.iter().position(|r| r.contains("Session log")).unwrap();
    let bars = h.mode_line_rows();
    let start = bars.iter().rfind(|&&i| i < end).map_or(0, |i| i + 1);
    rows[start..end]
        .iter()
        .map(|r| r.trim_end().to_string())
        .collect()
}

#[test]
fn a_command_s_output_goes_to_the_session_log() {
    // DCL.RAT:54-114: "$ cmd", then the output, in a pop-up window; the
    // cursor goes back to where it was while the command runs.
    let mut h = two_files();
    h.keys("jxdclls -1^M");
    assert_eq!(h.commands.last().unwrap().1, "ls -1");
    assert!(mode_lines(&h).iter().any(|(_, l)| l == "Session"));
    assert_eq!(h.cursor(), (0, 1));
    output(&mut h, "a.txt\r\nb.txt\n");
    output(&mut h, "c.txt");
    finished(&mut h, Some(0));
    assert_eq!(&log_text(&h)[..4], ["$ ls -1", "a.txt", "b.txt", "c.txt"]);
    assert_eq!(h.message(), "");
    // Typing goes to the file, not the log.
    h.keys("xdclfalse^M");
    finished(&mut h, Some(1));
    assert_eq!(h.message(), "The command ended with status 1.");
    // The log window shows the latest command at its top.
    assert_eq!(log_text(&h)[0], "$ false");
    // The log is unmodified, and the window is reused.
    h.keys("wl");
    assert!(h.screen().contains("Session log │"));
    h.keys("q");
    assert_eq!(mode_lines(&h).len(), 2);
}

#[test]
fn one_command_at_a_time_and_c_stops_it() {
    let mut h = two_files();
    h.keys("xdclsleep 9^M");
    h.keys("xdclls^M");
    assert_eq!(h.message(), "A command is still running; ^C stops it.");
    assert_eq!(h.commands.len(), 1);
    h.keys("^C");
    assert_eq!(h.stopped, [h.commands[0].0]);
    finished(&mut h, None);
    assert_eq!(h.message(), "The command was stopped.");
    // ^C with nothing running does nothing special.
    h.keys("^C");
    assert_eq!(h.stopped.len(), 1);
}

#[test]
fn a_window_at_the_end_of_the_log_follows_the_output() {
    let mut h = two_files();
    h.keys("xdclyes^M");
    output(&mut h, "y\n");
    // Into the log window, to its end.
    h.keys("wnjj");
    output(&mut h, "y\ny\n");
    h.keys("%");
    assert!(h.message().contains("Line: 5/5"), "{}", h.message());
    // One not at the end stays put.
    h.keys("t");
    output(&mut h, "y\n");
    h.keys("%");
    assert!(h.message().contains("Line: 1/6"), "{}", h.message());
}

/// New: the log starts in readonly mode, and stays in the one it's put in.
#[test]
fn the_log_is_readonly_until_the_user_says_otherwise() {
    // From the log, `^J` in `new` closes it, and again asks for a command.
    for (set, run, again, edit) in [
        ("og-zilch", "x$", "x$", "xv"),
        ("default", "xdcl", "xdcl", "xv"),
        ("new", "^J", "^J^J", "<A-N><C-A-f>r"),
    ] {
        let mut h = two_files();
        let source = zilch_core::md_bindings::built_in(set).unwrap();
        h.editor.load_markdown_bindings(set, source);
        let bar = |h: &Harness| {
            let rows = h.rows();
            let row = rows.iter().find(|r| r.contains("Session log"));
            row.unwrap().trim_end().to_string()
        };
        // With no command, the cursor is left in the log.
        h.keys(&format!("{run}^M"));
        output(&mut h, "one\n");
        finished(&mut h, Some(0));
        assert!(bar(&h).starts_with("<R> Session log"), "{set}: {}", bar(&h));
        h.keys("<Delete>");
        assert_eq!(&log_text(&h)[..2], ["$", "one"], "{set}");
        // It can be run again from there.
        h.keys(&format!("{again}ls^M"));
        assert_eq!(h.commands.last().unwrap().1, "ls", "{set}");
        output(&mut h, "two\n");
        finished(&mut h, Some(0));
        assert_eq!(&log_text(&h)[..2], ["$ ls", "two"], "{set}");
        h.keys(edit);
        // In new, to control mode.
        let bar_now = bar(&h);
        let name = bar_now.trim_start_matches("<C> ");
        assert!(name.starts_with("Session log"), "{set}: {}", bar(&h));
        h.keys("<Delete>");
        assert!(!log_text(&h).contains(&"$ ls".into()), "{set}");
        h.keys(&format!("{again}ls^M"));
        finished(&mut h, Some(0));
        assert!(!bar(&h).contains("<R>"), "{set}: {}", bar(&h));
    }
}

/// An editor that can have a shell in the Session log, with the keys `set`,
/// and that shell started.
fn with_shell(set: &str) -> Harness {
    let mut h = two_files();
    let source = zilch_core::md_bindings::built_in(set).unwrap();
    h.editor.load_markdown_bindings(set, source);
    h.editor.set_shell_in_log(true);
    h.keys(if set == "new" { "^J" } else { "x$" });
    wrote(&mut h, "$ ");
    h
}

fn wrote_hidden(h: &mut Harness, text: &str, hidden: bool) {
    let id = h.log_shell.unwrap();
    h.editor.handle_response(Response::ShellOutput {
        id,
        text: text.into(),
        hidden,
    });
    h.service();
}

fn wrote(h: &mut Harness, text: &str) {
    wrote_hidden(h, text, false);
}

/// The log's lines, to the last that isn't empty.
fn log_lines(h: &Harness) -> Vec<String> {
    let mut lines = log_text(h);
    let last = lines.iter().rposition(|l| !l.is_empty());
    lines.truncate(last.map_or(0, |i| i + 1));
    lines
}

fn row(h: &Harness) -> String {
    let (_, y) = h.cursor();
    h.rows()[y as usize].trim_end().to_string()
}

/// New: `x$` goes to the Session log, where a shell is running.
#[test]
fn a_shell_runs_in_the_session_log() {
    for set in ["new", "default"] {
        let mut h = with_shell(set);
        assert_eq!(row(&h), "$", "{set}");
        h.keys("ls -l");
        assert_eq!(row(&h), "$ ls -l", "{set}");
        assert!(h.sent.is_empty());
        h.keys("^M");
        assert_eq!(h.sent, ["ls -l\n"], "{set}");
        // It stays until the shell repeats it, and isn't there twice.
        assert_eq!(row(&h), "$ ls -l", "{set}");
        wrote(&mut h, "ls -l\r\na\r\nb\r\n$ ");
        assert_eq!(log_lines(&h), ["$ ls -l", "a", "b", "$"], "{set}");
        assert_eq!((h.cursor().0, row(&h)), (2, "$".into()), "{set}");
        // Typed while a command runs: after what it writes.
        h.keys("sleep 1^M");
        wrote(&mut h, "sleep 1\r\n");
        h.keys("ec");
        wrote(&mut h, "more\r\n$ ");
        h.keys("ho");
        assert_eq!(row(&h), "$ echo", "{set}");
        h.keys("^M");
        assert_eq!(h.sent.last().unwrap(), "echo\n", "{set}");
        assert_eq!(h.commands.len(), 0, "{set}");
    }
}

/// What the shell wrote can't be changed, and typing there goes to the end.
#[test]
fn only_what_is_typed_for_the_shell_can_be_changed() {
    let mut h = with_shell("new");
    h.keys("ls^M");
    wrote(&mut h, "ls\r\na b\r\n$ ");
    h.keys("<Backspace>");
    assert_eq!(
        h.message(),
        "What's in the log already can't be changed while its shell runs."
    );
    h.keys("<C-Home><Delete>^Xx");
    assert_eq!(log_lines(&h), ["$ ls", "a b", "$ x"]);
    // Home, and deleting back to the start of the line, stop after the
    // prompt.
    h.keys("y<Home>");
    assert_eq!(h.cursor().0, 2);
    h.keys("w");
    assert_eq!(row(&h), "$ wxy");
    // At the prompt itself, typing is after it.
    h.keys("<Left><Left><Left>-");
    assert_eq!(row(&h), "$ -wxy");
    // Over a selection with some of the output in it: it stays.
    h.keys("<C-Home><S-C-End>!");
    assert_eq!(log_lines(&h), ["$ ls", "a b", "$ -wxy!"]);
    // Undo goes back to what the shell last wrote, and no further.
    for _ in 0..9 {
        h.keys("^Z");
    }
    assert_eq!(log_lines(&h), ["$ ls", "a b", "$"]);
    // A line cut elsewhere and pasted goes after the prompt, to be run by
    // Return.
    h.keys("<A-P>^X<A-N>^V");
    assert!(log_lines(&h)[2].starts_with("$ a"), "{:?}", log_lines(&h));
}

/// Return on an earlier command puts it after the prompt, to run again.
#[test]
fn return_on_an_earlier_command_copies_it() {
    let mut h = with_shell("new");
    h.keys("cargo build^M");
    wrote(&mut h, "cargo build\r\nok\r\n$ ");
    h.keys("x<C-Home>^M");
    assert_eq!(row(&h), "$ cargo build");
    assert_eq!(h.sent.len(), 1);
    h.keys("^M");
    assert_eq!(h.sent[1], "cargo build\n");
    wrote(&mut h, "cargo build\r\nok\r\n$ ");
    // On a line that isn't one, to the end.
    h.keys("<C-Home><Down>^M");
    assert_eq!((row(&h), h.sent.len()), ("$".into(), 2));
}

/// `^C` in the log is the shell's, but copies what's selected; elsewhere it
/// copies.
#[test]
fn c_in_the_log_goes_to_the_shell() {
    let mut h = with_shell("new");
    h.keys("foo^C");
    assert_eq!(h.sent, ["\x03"]);
    wrote(&mut h, "^C\r\n$ ");
    assert_eq!(log_lines(&h), ["$ foo^C", "$"]);
    h.keys("bar<S-Left><S-Left>^C");
    assert_eq!(h.clipboard.as_deref(), Some("ar"));
    assert_eq!(h.sent.len(), 1);
    h.keys("<C-Home><A-P>^C");
    assert_eq!(h.sent.len(), 1, "{}", h.message());
    assert_ne!(h.clipboard.as_deref(), Some("ar"));
}

/// A password is asked for on the message line, where it isn't shown.
#[test]
fn a_password_is_not_shown() {
    let mut h = with_shell("new");
    h.keys("sudo ls^M");
    wrote(&mut h, "sudo ls\r\n");
    wrote_hidden(&mut h, "[sudo] password: ", true);
    h.keys("pw1");
    let last = |h: &Harness| h.rows().last().unwrap().trim_end().to_string();
    assert_eq!(last(&h), "[sudo] password: •••");
    h.keys("^M");
    assert_eq!(h.sent.last().unwrap(), "pw1\n");
    // Wrong: asked again, though it never stopped hiding.
    wrote_hidden(&mut h, "\r\n", true);
    assert_eq!(last(&h), "");
    wrote_hidden(&mut h, "Sorry.\r\n[sudo] password: ", true);
    assert_eq!(last(&h), "[sudo] password:");
    // What was typed isn't there to recall; Esc stops what asked.
    h.keys("<Up>");
    assert!(!last(&h).contains('•'), "{}", last(&h));
    h.keys("<Esc>");
    assert_eq!(h.sent.last().unwrap(), "\x03");
    wrote(&mut h, "\r\n$ ");
    assert!(!h.screen().contains("pw1"));
    // It gave up waiting: what's typed next isn't a password.
    wrote_hidden(&mut h, "Again: ", true);
    h.keys("pw2");
    wrote(&mut h, "\r\nTimed out\r\n$ ");
    h.keys("ls");
    assert_eq!(row(&h), "$ ls");
    assert!(!h.screen().contains("pw2"));
}

fn shell_ended(h: &mut Harness) {
    let id = h.log_shell.unwrap();
    h.editor.handle_response(Response::CommandFinished {
        id,
        result: Ok(Some(0)),
    });
    h.service();
}

/// If its window was fitted, the others have their sizes back, as before the
/// log opened.
#[test]
fn a_fitted_log_gives_back_its_lines() {
    let mut h = Harness::empty(40, 24);
    for name in ["a.txt", "b.txt", "c.txt"] {
        let text = "line\n".repeat(60).into_bytes();
        h.files.insert(name.into(), text);
    }
    let group = ["a.txt", "b.txt", "c.txt"].map(String::from).to_vec();
    h.editor.open_file_groups(&[group], false);
    h.service();
    let source = zilch_core::md_bindings::built_in("new").unwrap();
    h.editor.load_markdown_bindings("new", source);
    h.editor.set_shell_in_log(true);
    h.keys("<A-N>");
    let (before, cursor) = (h.mode_line_rows(), h.cursor());
    h.keys("^J");
    wrote(&mut h, &"output\r\n".repeat(50));
    wrote(&mut h, "$ ");
    let opened = h.mode_line_rows();
    h.keys("<C-A-w>f<C-Home><C-A-w>f<C-End>");
    assert_ne!(h.mode_line_rows(), opened, "{}", h.screen());
    h.keys("exit^M");
    shell_ended(&mut h);
    assert_eq!((h.mode_line_rows(), h.cursor()), (before, cursor));
}

/// When the shell ends, its window closes, as any would; the log
/// is readonly again, and unmodified; `x$` starts another.
#[test]
fn the_log_closes_when_its_shell_ends() {
    let mut h = with_shell("new");
    h.keys("ls");
    let bar = |h: &Harness| {
        let rows = h.rows();
        let bar = rows.iter().find(|r| r.contains("Session log")).unwrap();
        bar.trim_end().to_string()
    };
    assert!(!bar(&h).contains('*'), "{}", bar(&h));
    h.keys("<Backspace><Backspace>exit^M");
    let first = h.log_shell.unwrap();
    wrote(&mut h, "exit\r\n");
    shell_ended(&mut h);
    assert_eq!(
        h.message(),
        "The shell has ended; its output is in the Session log."
    );
    assert_eq!(mode_lines(&h), [(10, "a.txt".into())]);
    assert_eq!(h.cursor(), (0, 0));
    // It's in the buffer it went back to that keys go to.
    h.keys("<Esc>z");
    assert!(h.rows()[0].starts_with('z'));
    h.keys("^P");
    let rows = h.rows();
    let listed = rows.iter().find(|r| r.contains("Session log")).unwrap();
    assert!(listed.contains("R │ Session"), "{listed}");
    h.keys("q");
    h.keys("^J");
    assert_ne!(h.log_shell, Some(first));
    wrote(&mut h, "$ ");
    h.keys("a");
    assert_eq!(log_lines(&h), ["$ exit", "$ a"]);
    // From another window, back to it; it's the same shell.
    let second = h.log_shell;
    h.keys("<A-P>^Jb");
    assert_eq!(h.log_shell, second);
    assert_eq!(row(&h), "$ ab");
}

/// Visiting the log starts a shell, where there's a key for one.
#[test]
fn visiting_the_log_starts_a_shell() {
    let editor = |set: &str| {
        let mut h = two_files();
        let source = zilch_core::md_bindings::built_in(set).unwrap();
        h.editor.load_markdown_bindings(set, source);
        h.editor.set_shell_in_log(true);
        h
    };
    let names = |h: &Harness| -> Vec<String> { mode_lines(h).into_iter().map(|l| l.1).collect() };

    // By name, in a new window.
    let mut h = editor("new");
    h.keys("<C-A-w>b\"Session log\"^M");
    assert_eq!(names(&h), ["a.txt", "Session"]);
    wrote(&mut h, "$ ");
    h.keys("exit^M");
    shell_ended(&mut h);
    assert_eq!(names(&h), ["a.txt"]);
    // In place of the file in a window, which closes all the same.
    h.log_shell = None;
    h.keys("<C-A-w>h<C-A-w>xSession log^M");
    assert!(h.log_shell.is_some());
    assert_eq!(names(&h), ["a.txt", "Session"]);
    h.keys("exit^M");
    shell_ended(&mut h);
    assert_eq!(names(&h), ["a.txt"]);
    // In the only one, which can't: the log stays, to read.
    h.log_shell = None;
    h.keys("<C-A-w>xSession log^M");
    assert_eq!(names(&h), ["Session"]);
    h.keys("exit^M");
    shell_ended(&mut h);
    assert_eq!(names(&h), ["Session"]);
    assert_eq!(h.message(), "The shell has ended; ^J starts another.");
    h.keys("<C-A-w>xa.txt^M");

    // From the buffer list.
    h.log_shell = None;
    h.keys("^P");
    assert!(h.log_shell.is_none());
    h.keys("<C-Home><Down><Down><Down>^M");
    assert!(h.log_shell.is_some(), "{}", h.screen());
    h.keys("exit^M");
    shell_ended(&mut h);
    assert_eq!(names(&h), ["a.txt"]);

    // Not by moving into the window of one that failed.
    let mut h = with_shell("new");
    wrote(&mut h, "failed");
    shell_ended(&mut h);
    h.log_shell = None;
    h.keys("<A-N><A-N>");
    assert!(h.log_shell.is_none());

    // Nor in og-zilch, whose log is for reading.
    let mut h = editor("og-zilch");
    h.keys("wb\"Session log\"^M");
    assert!(h.screen().contains("Session log"));
    assert!(h.log_shell.is_none());
}

/// A session's log comes back empty: its shell starts when the cursor goes
/// there, not before.
#[test]
fn a_restored_log_starts_its_shell_when_visited() {
    let h = {
        let mut h = with_shell("new");
        h.keys("ls^M<A-P>");
        h
    };
    let session = h.editor.session().unwrap();
    let restored = |session: &Session| {
        let mut n = Harness::empty(40, 12);
        files(&mut n);
        let source = zilch_core::md_bindings::built_in("new").unwrap();
        n.editor.load_markdown_bindings("new", source);
        n.editor.set_shell_in_log(true);
        n.editor.restore_session(session, false);
        n.service();
        n
    };
    let mut n = restored(&session);
    assert_eq!(mode_lines(&n).len(), 2);
    assert!(n.log_shell.is_none());
    n.keys("<Down>");
    assert!(n.log_shell.is_none());
    n.keys("<A-N>");
    assert!(n.log_shell.is_some());
    wrote(&mut n, "$ ");
    n.keys("ls^M");
    assert_eq!(n.sent, ["ls\n"]);
    n.keys("exit^M");
    shell_ended(&mut n);
    assert_eq!(mode_lines(&n), [(10, "a.txt".into())]);
    // With the cursor in it already, at once.
    let mut h = h;
    h.keys("<A-N>");
    let n = restored(&h.editor.session().unwrap());
    assert!(n.log_shell.is_some());
}

/// Up and Down at the prompt go through the commands sent, as in a terminal.
#[test]
fn up_and_down_recall_commands() {
    for set in ["new", "default"] {
        let mut h = with_shell(set);
        for c in ["ls", "cargo test", "ls -l", "ls -l"] {
            h.keys(&format!("{}^M", c.replace('-', "\\-")));
            wrote(&mut h, &format!("{c}\r\nout\r\n$ "));
        }
        let typed = |h: &mut Harness, keys: &str| {
            h.keys(keys);
            row(h)[1..].trim_start().to_string()
        };
        // The same one twice in a row is there once.
        assert_eq!(typed(&mut h, "<Up>"), "ls -l", "{set}");
        assert_eq!(typed(&mut h, "<Up>"), "cargo test", "{set}");
        assert_eq!(typed(&mut h, "<Up><Up><Up>"), "ls", "{set}");
        assert_eq!(typed(&mut h, "<Down>"), "cargo test", "{set}");
        assert_eq!(typed(&mut h, "<Down><Down>"), "", "{set}");
        assert_eq!(typed(&mut h, "<Down>"), "", "{set}");
        // Those that start with what's typed, which comes back.
        assert_eq!(typed(&mut h, "ca<Up>"), "cargo test", "{set}");
        assert_eq!(typed(&mut h, "<Down>"), "ca", "{set}");
        // One changed is what's typed now.
        h.keys("<Up>x");
        assert_eq!(typed(&mut h, "<Up>"), "cargo testx", "{set}");
        // Up in the log, they move.
        h.keys("<PageUp>");
        let before = h.cursor().1;
        h.keys("<Down>");
        assert_eq!(h.cursor().1, before + 1, "{set}");
    }
}

/// As from any window that closes, to its neighbour; the only one doesn't
/// close. One whose shell ends by itself stays, with what it said.
#[test]
fn closing_the_log_goes_to_its_neighbour() {
    let mut h = with_shell("new");
    h.keys("<A-P>^Ob.txt^M");
    let bars = mode_lines(&h);
    h.keys("^Jexit^M");
    shell_ended(&mut h);
    let left: Vec<_> = mode_lines(&h).into_iter().map(|(_, n)| n).collect();
    assert_eq!((bars.len(), left.len()), (3, 2), "{left:?}");
    h.keys("<Esc>z");
    let rows = h.rows();
    let bar = |r: &String| {
        r.trim_start_matches("<C> ")
            .trim_start_matches("<I> ")
            .starts_with("b.txt *")
    };
    let b = rows.iter().position(bar).unwrap();
    assert!(rows[..b].iter().any(|r| r.starts_with('z')), "{rows:?}");

    let mut h = with_shell("new");
    h.keys("<A-P><C-A-p>d");
    assert_eq!(mode_lines(&h).len(), 1);
    h.keys("exit^M");
    shell_ended(&mut h);
    assert_eq!(mode_lines(&h), [(10, "Session".into())]);

    let mut h = with_shell("new");
    wrote(&mut h, "no such terminal");
    shell_ended(&mut h);
    assert_eq!(h.message(), "The shell has ended.");
    assert_eq!(log_lines(&h), ["$ no such terminal"]);
}

/// `^J` in `new`: to the log and back, the shell going on meanwhile.
#[test]
fn ctrl_j_goes_to_the_log_and_back() {
    let names = |h: &Harness| -> Vec<String> { mode_lines(h).into_iter().map(|l| l.1).collect() };
    let mut h = with_shell("new");
    let shell = h.log_shell;
    h.keys("ls^Mec^J");
    assert_eq!((names(&h), h.cursor()), (vec!["a.txt".into()], (0, 0)));
    wrote(&mut h, "ls\r\na\r\n$ ");
    h.keys("^J");
    assert_eq!((h.log_shell, row(&h)), (shell, "$ ec".into()));
    // Back to the window it was gone to from, not the log's neighbour.
    h.keys("^J^Ob.txt^M^J");
    assert_eq!(names(&h), ["a.txt", "b.txt", "Session"]);
    h.keys("^J<A-P>^J^J<Esc>z");
    assert_eq!(names(&h), ["a.txt", "b.txt"]);
    assert!(h.rows()[0].starts_with('z'), "{}", h.screen());
    // Alone on its page it stays, and the page with it.
    let mut h = with_shell("new");
    h.keys("<C-A-w>o<A-#>1^M<C-A-w>xa.txt^M^J");
    assert_eq!(names(&h), ["a.txt", "Session"]);
    h.keys("<A-#>0^M^J");
    assert_eq!(names(&h), ["Session"]);
    let only = "The Session log is the only window on this page.";
    assert_eq!(h.message(), only);
    h.keys("<A-#>1^M^J");
    assert_eq!(names(&h), ["a.txt"]);
    // As the only window there is too, and starts another shell.
    let mut h = with_shell("new");
    h.keys("ec<C-A-w>o^J");
    assert_eq!(
        (names(&h), row(&h)),
        (vec!["Session".into()], "$ ec".into())
    );
    h.keys("<Backspace><Backspace>exit^M");
    let old = h.log_shell;
    shell_ended(&mut h);
    assert_eq!(h.message(), "The shell has ended; ^J starts another.");
    h.keys("^J");
    assert_ne!(h.log_shell, old);
}

/// The shell's last line stays at the bottom of the window once the text
/// reaches it, as in a terminal, whatever size the window is.
#[test]
fn the_prompt_stays_at_the_bottom() {
    let mut h = with_shell("new");
    let bar = |h: &Harness| {
        let rows = h.rows();
        rows.iter().position(|r| r.contains("Session log")).unwrap() as u16
    };
    // At first it's at the top.
    assert_eq!(log_text(&h)[0], "$");
    for n in 1..20 {
        h.keys("x^M");
        wrote(&mut h, &format!("x\r\n{n}\r\n$ "));
    }
    assert_eq!(h.cursor().1 + 1, bar(&h));
    h.keys("<C-A-w>f");
    assert_eq!((h.cursor().1 + 1, row(&h)), (bar(&h), "$".into()));
    h.keys("<C-A-w>=");
    assert_eq!(h.cursor().1 + 1, bar(&h));
    h.keys("<C-Home>");
    assert!(h.cursor().1 + 1 < bar(&h));
    h.keys("^J^J");
    assert_eq!((h.cursor().1 + 1, row(&h)), (bar(&h), "$".into()));
}

/// A window showing the output stays where it is, as does the shell's line
/// when it's written over.
#[test]
fn progress_is_written_over() {
    let mut h = with_shell("new");
    h.keys("get^M");
    wrote(&mut h, "get\r\n 10%");
    wrote(&mut h, "\r 50%");
    wrote(&mut h, "\r100%\r");
    wrote(&mut h, "\n$ ");
    assert_eq!(log_lines(&h), ["$ get", "100%", "$"]);
    h.keys("<C-Home><Right>");
    let before = h.cursor();
    wrote(&mut h, "x\r\n$ ");
    assert_eq!(h.cursor(), before);
}

#[test]
fn dcl_starts_a_shell() {
    let mut h = two_files();
    h.keys("dcl");
    assert_eq!(h.shells, 1);
    assert!(h.commands.is_empty());
    assert!(!mode_lines(&h).iter().any(|(_, l)| l == "Session"));
}

#[test]
fn dollar_keys() {
    let mut h = two_files();
    h.keys("$");
    assert_eq!(h.shells, 1);
    h.keys("x$echo hi^M");
    assert_eq!(h.commands.last().unwrap().1, "echo hi");
}

#[test]
fn an_empty_command_logs_a_shell() {
    // DCL.RAT:84-107: the shell's output goes to the Session log, and the
    // cursor is left there.
    let mut h = two_files();
    h.keys("xdcl^M");
    assert_eq!(h.shells, 1);
    assert_eq!(h.commands.len(), 1);
    output(&mut h, "$ hello\n$ ");
    finished(&mut h, Some(0));
    assert_eq!(&log_text(&h)[..3], ["$", "$ hello", "$"]);
    h.keys("%");
    assert!(h.message().contains("Line: 1/4"), "{}", h.message());
    h.keys("j");
    assert_eq!(h.rows()[h.cursor().1 as usize].trim_end(), "$ hello");
}

/// New: the buffer list marks a buffer in readonly mode `R`, beside `M`;
/// and a session restores a file in readonly mode in it.
#[test]
fn readonly_files_are_listed_and_restored() {
    let mut h = two_files();
    h.keys("`y`xvwvb.txt^M");
    h.keys("wl");
    let rows = h.rows();
    assert!(rows.iter().any(|r| r.starts_with("MR │ a.txt")), "{rows:?}");
    assert!(rows.iter().any(|r| r.starts_with("   │ b.txt")), "{rows:?}");
    assert!(h.screen().contains("R: in readonly mode."));
    // M always first and R second: alone, R stays in the second place.
    h.keys("qwpxvwl");
    let rows = h.rows();
    assert!(rows.iter().any(|r| r.starts_with("M  │ a.txt")), "{rows:?}");
    h.keys("qwnxvwl");
    let rows = h.rows();
    assert!(
        rows.iter().any(|r| r.starts_with("\u{a0}R │ b.txt")),
        "{rows:?}"
    );
    // a.txt back in readonly mode, b.txt out of it, for the session.
    h.keys("qxvwpxvwn");
    let mut n = round_trip(&h, 40, 12);
    n.keys("wp");
    assert!(
        n.rows().iter().any(|r| r.starts_with("<R> a.txt")),
        "{:?}",
        n.rows()
    );
    n.keys("`");
    assert_eq!(n.message(), "` isn't bound to anything.");
    // Leaving readonly goes back to control mode.
    n.keys("xv`z`");
    assert_eq!(n.text(), "azpple\nalpha\n");
}

/// New: `--readonly` (`set_readonly_files`). Files that exist start in
/// readonly mode, named at the start or visited; a new file doesn't; and
/// a session's files keep the mode they were left in.
#[test]
fn readonly_files_start_so_when_asked() {
    let mut h = Harness::empty(40, 12);
    h.editor.set_readonly_files(true);
    files(&mut h);
    h.files.insert("c.txt".into(), b"cherry\n".to_vec());
    h.editor
        .open_file_groups(&[vec!["a.txt".into(), "b.txt".into()]], false);
    h.service();
    let marked = |h: &Harness, name: &str| {
        h.rows()
            .iter()
            .any(|r| r.starts_with(&format!("<R> {name}")))
    };
    assert!(marked(&h, "a.txt") && marked(&h, "b.txt"), "{:?}", h.rows());
    h.keys("`");
    assert_eq!(h.message(), "` isn't bound to anything.");
    // b.txt taken out of readonly mode, for the session.
    h.keys("wnxv`z`");
    assert_eq!(h.text(), "zbanana\nbeta\n");
    // Visited: an existing file starts readonly; a new one doesn't.
    h.keys("wpwvc.txt^M");
    assert!(marked(&h, "c.txt"), "{:?}", h.rows());
    h.keys("wvnew.txt^M");
    assert_eq!(h.message(), "New file: new.txt");
    h.keys("`n`");
    assert_eq!(h.text(), "n");
    h.keys("wva.txt^M");
    // The session's files as they were left, whatever the setting.
    let session = h.editor.session().unwrap();
    let mut n = Harness::empty(40, 12);
    n.editor.set_readonly_files(true);
    n.files = h.files.clone();
    n.editor.restore_session(&session, false);
    n.service();
    assert!(marked(&n, "a.txt"), "{:?}", n.rows());
    assert!(
        n.rows().iter().any(|r| r.starts_with("b.txt")),
        "{:?}",
        n.rows()
    );
    // Without it, nothing starts readonly.
    let mut o = Harness::empty(40, 12);
    files(&mut o);
    o.open("a.txt");
    assert!(
        o.rows().iter().any(|r| r.starts_with("a.txt")),
        "{:?}",
        o.rows()
    );
}

/// With `--readonly`, the buffer list marks what isn't readonly, `W`.
/// Without it, a file from a session with it, not visited yet, is `R`, but
/// whether it's readonly is decided when it's read, by whether it exists;
/// the session leaves that undecided too. One that was read stays as it
/// was, even if it's gone.
#[test]
fn unvisited_files_are_undecided() {
    let start = |readonly: bool| {
        let mut h = Harness::empty(70, 14);
        h.editor.set_readonly_files(readonly);
        files(&mut h);
        h.editor
            .open_file_groups(&[vec!["a.txt".into()], vec!["b.txt".into()]], false);
        h.service();
        h
    };
    let marks = |h: &mut Harness| {
        h.keys("wl");
        let rows = h.rows();
        h.keys("q");
        let marks = ["a.txt", "b.txt"].map(|n| {
            let row = rows.iter().find(|r| r.contains(&format!("│ {n}")));
            row.and_then(|r| r.split(" │").next()).unwrap().to_string()
        });
        marks.map(|m| m.trim().to_string())
    };
    assert_eq!(marks(&mut start(false)), ["", ""]);
    let mut h = start(true);
    assert_eq!(marks(&mut h), ["", ""]);
    assert!(!h.screen().contains("R: in readonly"));
    h.keys("xv");
    assert_eq!(marks(&mut h), ["W", ""]);
    h.keys("`x`");
    assert_eq!(marks(&mut h), ["MW", ""]);
    h.keys("wcnew.txt^M");
    assert_eq!(marks(&mut h), ["MW", ""]);
    h.keys("wl");
    let rows = h.rows();
    assert!(
        rows.iter().any(|r| r.starts_with("\u{a0}W │ new.txt")),
        "{rows:?}"
    );
    assert!(h.screen().contains("W: writable"), "{}", h.screen());
    let h = start(true);

    // Restored without `--readonly`, and decided when read.
    let restored = |from: &Harness, names: &[&str]| {
        let mut n = Harness::empty(70, 14);
        files(&mut n);
        n.files.retain(|f, _| names.contains(&f.as_str()));
        n.editor
            .restore_session(&from.editor.session().unwrap(), false);
        n.service();
        n
    };
    let n = restored(&h, &["a.txt"]);
    // Left unread again, it's still undecided.
    let mut n = restored(&n, &["a.txt"]);
    assert_eq!(marks(&mut n), ["R", "R"]);
    n.keys("+");
    assert_eq!(n.message(), "New file: b.txt");
    assert_eq!(marks(&mut n), ["R", ""]);
    let mut n = restored(&h, &["a.txt", "b.txt"]);
    n.keys("+");
    assert_eq!(n.text(), "banana\nbeta\n");
    assert_eq!(marks(&mut n), ["R", "R"]);
    // Read in that session, so it's readonly though it's gone; and before
    // it's read, known to be.
    n.keys("-");
    let mut o = restored(&n, &["a.txt"]);
    assert_eq!(marks(&mut o), ["R", "R"]);
    o.keys("+");
    assert_eq!(marks(&mut o), ["R", "R"]);
}

/// New: Space pages down in readonly mode, as in `less`, in every set.
#[test]
fn space_pages_down_in_readonly_mode() {
    for (set, readonly) in [("og-zilch", "xv"), ("default", "xv"), ("new", "<C-A-f>r")] {
        let source = zilch_core::md_bindings::built_in(set).unwrap();
        let text = harness::numbered_lines(100);
        let by = |keys: &str| {
            let mut h = Harness::new(40, 12, &text);
            h.editor.load_markdown_bindings(set, source);
            h.keys(readonly);
            h.keys(keys);
            assert_eq!(h.text(), text, "{set}");
            assert_eq!(h.message(), "", "{set}");
            (h.rows(), h.cursor())
        };
        let paged = by("<PageDown><PageDown>");
        assert_ne!(paged, by(""), "{set}");
        assert_eq!(by("<Space><Space>"), paged, "{set}");
        // Shift+Space pages up, where the terminal tells it from Space.
        let back = by("<PageDown><PageDown><PageUp>");
        assert_ne!(back, paged, "{set}");
        assert_eq!(by("<Space><Space><S-Space>"), back, "{set}");
    }
}

/// New: Shift+Space types a space wherever Space does, so a slip of Shift
/// while typing capitals still types it.
#[test]
fn shift_space_types_a_space() {
    for (set, keys) in [
        ("og-zilch", "`A<S-Space>B`<S-Space>C`~<S-Space>"),
        ("default", "`A<S-Space>B`<S-Space>C`~<S-Space>"),
        ("new", "<Esc>A<S-Space>B<Home>"),
    ] {
        let source = zilch_core::md_bindings::built_in(set).unwrap();
        let mut h = Harness::new(40, 12, "xy\n");
        h.editor.load_markdown_bindings(set, source);
        h.keys(keys);
        // In overstrike mode it types over the `x`.
        let want = if set == "new" { "A Bxy\n" } else { "A B C y\n" };
        assert_eq!(h.text(), want, "{set}: {}", h.message());
        assert_eq!(h.message(), "", "{set}");
    }
    // At a prompt, and in query replace, where Space replaces.
    let mut h = Harness::new(40, 12, "a.b a.b\n");
    h.keys("/a<S-Space>b");
    assert!(h.rows().last().unwrap().ends_with("a b"), "{:?}", h.rows());
    h.keys("^G");
    h.keys("ca.b<Enter>c<Enter><S-Space><S-Space>");
    assert_eq!(h.text(), "c c\n");
}

/// A file restored in readonly mode shows `<R>` at once, and leaving it
/// goes back to the map it came from, as saved.
#[test]
fn a_restored_readonly_file_shows_it_and_goes_back_where_it_came_from() {
    let mut h = two_files();
    h.keys("xv");
    let session = h.editor.session().unwrap();
    assert_eq!(session.buffers[0].previous_map.as_deref(), Some("control"));
    let mut n = round_trip(&h, 40, 12);
    assert!(
        n.rows().iter().any(|r| r.starts_with("<R> a.txt")),
        "{:?}",
        n.rows()
    );
    n.keys("xv`z`");
    assert_eq!(n.text(), "zapple\nalpha\n");
}

/// New: every window's mode line shows its buffer's map, not only the
/// current window's.
#[test]
fn every_window_shows_its_buffer_s_map() {
    let mut h = two_files();
    h.keys("xvwvb.txt^M");
    let rows = h.rows();
    assert_eq!(
        (without_buttons(&rows[5]), without_buttons(&rows[10])),
        ("<R> a.txt", "b.txt")
    );
}

/// New: a file opened from the buffer list or help, to look at, is beside
/// it; the keys that close the list do so from the list, not the file, where
/// they're the file's. Return goes back from both, as in the original.
#[test]
fn a_file_beside_the_buffer_list_has_its_own_keys() {
    let start = |set: &str, show: &str| {
        let mut h = Harness::empty(70, 16);
        let source = zilch_core::md_bindings::built_in(set).unwrap();
        h.editor.load_markdown_bindings(set, source);
        h.editor.set_readonly_files(true);
        files(&mut h);
        h.open("a.txt");
        h.keys(show);
        h
    };
    let windows = |h: &Harness| h.mode_line_rows().len();
    let shown = |h: &Harness| h.rows().iter().any(|r| r.starts_with("<R> b.txt"));
    for (set, show, open, change, next) in [
        ("og-zilch", "wl", "wv", "wc", "wn"),
        ("default", "?", "wv", "wc", "wn"),
        ("new", "^P", "^O", "<C-A-w>c", "<A-N>"),
    ] {
        let mut h = start(set, show);
        h.keys(&format!("{open}^Ub.txt^M"));
        assert_eq!(windows(&h), 2, "{set} {}", h.screen());
        assert!(shown(&h) && windows(&h) == 2, "{set} {}", h.screen());
        // q in the file exits, as in less.
        let mut e = start(set, show);
        e.keys(&format!("{open}^Ub.txt^Mq"));
        assert!(e.exited, "{set} {}", e.screen());
        // From the list or help, back to the windows behind.
        h.keys(&format!("{next}q"));
        assert!(!shown(&h) && windows(&h) == 1, "{set} {}", h.screen());
        assert!(h.rows().iter().any(|r| r.starts_with("<R> a.txt")));
        // Return in the file.
        let mut h = start(set, show);
        h.keys(&format!("{open}^Ub.txt^M^M"));
        assert_eq!(shown(&h), set == "new", "{set} {}", h.screen());
        assert!(!h.exited);
        // In the list's place, where there are keys for that, the file's
        // `q` goes back, as nothing else would.
        let mut h = start(set, show);
        h.keys(change);
        if set != "og-zilch" {
            // `wc` isn't one of the list's or help's keys in `new` or
            // `default`.
            let m = h.message();
            let said =
                m.ends_with(" isn't bound to anything.") || m.starts_with("Can't be changed;");
            assert!(said, "{set}: {m}");
            continue;
        }
        h.keys("^Ub.txt^M");
        assert!(shown(&h) && windows(&h) == 1, "{set} {}", h.screen());
        h.keys("q");
        assert!(!shown(&h) && windows(&h) == 1, "{set} {}", h.screen());
    }
}

/// New: the `×` of the buffer list or help closes it, and so does that of a
/// file that has taken its place; a file's beside it closes only the file's
/// window, whichever the cursor's in.
#[test]
fn the_close_button_closes_the_buffer_list() {
    for (set, show, open) in [
        ("og-zilch", "wl", "wv"),
        ("default", "?", "wv"),
        ("new", "^P", "^O"),
    ] {
        let start = || {
            let mut h = Harness::empty(70, 16);
            let source = zilch_core::md_bindings::built_in(set).unwrap();
            h.editor.load_markdown_bindings(set, source);
            files(&mut h);
            h.open("a.txt");
            h.keys(show);
            h
        };
        let close = |h: &mut Harness, window: usize| {
            let row = h.mode_line_rows()[window];
            let col = h.rows()[row].chars().position(|c| c == '×').unwrap();
            h.click(row as u16, col as u16);
        };
        let alone = |h: &Harness| {
            let bar = h.rows()[14].clone();
            bar.trim_start_matches("<C> ").starts_with("a.txt") && h.text() == "apple\nalpha\n"
        };
        let mut h = start();
        close(&mut h, 0);
        assert!(alone(&h), "{set} {}", h.screen());
        // The file beside it, then the list; then the list from the file.
        let mut h = start();
        h.keys(&format!("{open}^Ub.txt^M"));
        close(&mut h, 1);
        assert!(!alone(&h) && h.mode_line_rows().len() == 1, "{set}");
        h.keys(&format!("{open}^Ub.txt^M"));
        close(&mut h, 0);
        assert!(alone(&h), "{set} {}", h.screen());
        assert_eq!(h.mode_line_rows().len(), 1, "{set}");
    }
}

/// In the buffer list, the menus have only what makes sense there.
#[test]
fn the_buffer_list_has_its_own_menu() {
    let menu = |show: &str, key: &str| {
        let mut h = Harness::empty(90, 34);
        let source = zilch_core::md_bindings::built_in("new").unwrap();
        h.editor.load_markdown_bindings("new", source);
        h.editor.set_readonly_files(true);
        files(&mut h);
        h.open("a.txt");
        h.keys(show);
        h.tick(1000);
        h.keys(key);
        h.tick(5000);
        h.screen()
    };
    for (key, kept, dropped) in [(
        "<C-A-z>",
        ["calculator", "Macros"],
        ["List the buffers", "to go to one"],
    )] {
        let (file, list) = (menu("", key), menu("^P", key));
        for text in kept {
            assert!(file.contains(text) && list.contains(text), "{text} {list}");
        }
        for text in dropped {
            assert!(file.contains(text), "{text} {file}");
            assert!(!list.contains(text), "{text} {list}");
        }
    }
}

/// New: leaving the buffer list says which page it's on, when there are
/// several.
#[test]
fn leaving_the_list_says_the_page() {
    let mut h = Harness::new(80, 20, "aaa\n");
    h.files.insert("b.txt".into(), b"bbb\n".to_vec());
    h.keys("wl\r");
    assert_eq!(h.message(), "");
    h.keys("wvb.txt\r#1\r");
    h.keys("wlq");
    assert_eq!(h.message(), "Page 1");
    // Going to a buffer on another page: that one.
    h.keys("wvc.txt\rwl");
    let at = h
        .rows()
        .iter()
        .position(|r| r.contains("│ b.txt "))
        .unwrap();
    h.click(at as u16, 8);
    h.keys("\r");
    assert_eq!((h.message(), h.text()), ("Page 1".into(), "bbb\n".into()));
    h.keys("#0\rwl");
    let at = h
        .rows()
        .iter()
        .position(|r| r.contains("│ c.txt "))
        .unwrap();
    h.click(at as u16, 8);
    h.keys("\r");
    assert_eq!((h.message(), h.text()), ("Page 1".into(), "".into()));
}

/// New: Alt+` goes to the Session log and its shell, and back, in `new`
/// (beside `^J`) and `default`, in each of its modes.
#[test]
fn alt_backquote_toggles_the_log() {
    for (set, typing) in [("new", ""), ("default", "`"), ("default", "")] {
        let mut h = two_files();
        let source = zilch_core::md_bindings::built_in(set).unwrap();
        h.editor.load_markdown_bindings(set, source);
        h.editor.set_shell_in_log(true);
        h.keys(typing);
        h.keys("<A-`>");
        assert!(h.log_shell.is_some(), "{set} {typing:?}");
        wrote(&mut h, "$ ");
        let log = |h: &Harness| h.screen().contains("Session log");
        assert!(log(&h), "{set} {typing:?}: {}", h.screen());
        h.keys("<A-`>");
        assert!(!log(&h), "{set} {typing:?}: {}", h.screen());
        assert_eq!(h.text(), "apple\nalpha\n");
    }
}
