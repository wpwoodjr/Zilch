//! Milestone 3: windows, buffers, the buffer list, help and the start-up
//! layout. Citations are to the original on the `window-last` branch.

mod harness;

use harness::Harness;

/// 40 columns by 12 rows: 11 rows for windows and mode lines, then the
/// message line.
fn two_files() -> Harness {
    let mut h = Harness::empty(40, 12);
    h.files.insert("a.txt".into(), b"apple\nalpha\n".to_vec());
    h.files.insert("b.txt".into(), b"banana\nbeta\n".to_vec());
    h.open("a.txt");
    h
}

/// The rows holding mode lines.
fn mode_lines(h: &Harness) -> Vec<(usize, String)> {
    let rows = h.rows();
    // Past a mode's indicator, `<C>`.
    let name = |i: usize| {
        let mut words = rows[i]
            .split_whitespace()
            .skip_while(|w| w.starts_with('<'));
        words.next().unwrap_or("").to_string()
    };
    h.mode_line_rows()
        .into_iter()
        .map(|i| (i, name(i)))
        .collect()
}

#[test]
fn split_window() {
    // WINDOW.RAT:8-31: the old window keeps s/2 lines, the copy below gets
    // (s-1)/2 and becomes current.
    let mut h = two_files();
    h.keys("xj");
    h.keys("wh");
    assert_eq!(mode_lines(&h), [(5, "a.txt".into()), (10, "a.txt".into())]);
    assert_eq!(h.cursor(), (0, 7));
    // Typing in one shows in both.
    h.keys("`X<Esc>");
    assert_eq!(h.rows()[1], "Xalpha");
    assert_eq!(h.rows()[7], "Xalpha");
}

/// New: a window too low to split has lines from the others, as for a new
/// window (`WINDOW.RAT:87-94`); closing either half gives them back.
#[test]
fn a_low_window_splits_with_lines_from_the_others() {
    for lines in [2, 1] {
        for above in ["", "wpwp"] {
            for other in ["", "wp"] {
                let mut h = Harness::empty(40, 24);
                for name in ["a.txt", "b.txt", "c.txt"] {
                    h.files
                        .insert(name.into(), harness::numbered_lines(40).into_bytes());
                }
                h.open("a.txt");
                h.keys("wvb.txt^Mwvc.txt^Mwq");
                h.keys(above);
                while current_height(&h) > lines {
                    h.keys("<A-S>");
                }
                let before = h.mode_line_rows();
                h.keys("wh");
                assert_eq!(h.message(), "", "{before:?}");
                assert_eq!(h.mode_line_rows().len(), 4);
                assert_eq!(current_height(&h), 1);
                h.keys(other);
                h.keys("pd");
                assert_eq!(h.mode_line_rows(), before, "{lines} {above} {other}");
            }
        }
    }
    // No room for another at all.
    let mut h = Harness::new(40, 8, "x\n");
    h.keys("whwhwhwh");
    assert_eq!(h.message(), "Can't split window!");
}

/// How many lines the window with the cursor has.
fn current_height(h: &Harness) -> usize {
    let row = h.cursor().1 as usize;
    let bars = h.mode_line_rows();
    let i = bars.iter().position(|&b| b > row).unwrap();
    bars[i] - if i == 0 { 0 } else { bars[i - 1] + 1 }
}

#[test]
fn visit_and_change_files() {
    let mut h = two_files();
    h.keys("^Ob.txt^M");
    assert_eq!(mode_lines(&h), [(5, "a.txt".into()), (10, "b.txt".into())]);
    assert_eq!(h.text(), "banana\nbeta\n");
    // wc: the current window shows another file; the old buffer stays.
    h.keys("xjwcnew.txt^M");
    assert_eq!(h.message(), "New file: new.txt");
    assert_eq!(mode_lines(&h)[1].1, "new.txt");
    // wx returns to b.txt where its cursor was (BUFFER.RAT:18-29).
    h.keys("wxb.txt^M");
    assert_eq!(mode_lines(&h)[1].1, "b.txt");
    assert_eq!(h.cursor(), (0, 7));
    // A file already in a buffer isn't read again.
    h.keys("`!<Esc><A-P>wca.txt^M");
    assert_eq!(h.text(), "apple\nalpha\n");
}

#[test]
fn visit_buffer_makes_an_empty_one() {
    let mut h = two_files();
    h.keys("wbnotes^M");
    assert_eq!(mode_lines(&h)[1].1, "notes");
    h.keys("`hi<Esc><A-P>");
    h.keys("wxnotes^M");
    assert_eq!(h.text(), "hi");
}

#[test]
fn next_previous_and_delete_windows() {
    let mut h = two_files();
    h.keys("^Ob.txt^M");
    h.keys("<A-N>");
    assert_eq!(h.text(), "apple\nalpha\n");
    h.keys("<A-N>");
    assert_eq!(h.text(), "banana\nbeta\n");
    h.keys("<A-P>");
    assert_eq!(h.text(), "apple\nalpha\n");
    // WINDOW.RAT:203-228: deleting the top window makes the next current,
    // with the lines.
    h.keys("pd");
    assert_eq!(mode_lines(&h), [(10, "b.txt".into())]);
    h.keys("pd");
    assert_eq!(h.message(), "Can't delete window!");
    // wo leaves only the current window.
    h.keys("^Ob.txtj^Mwh");
    h.keys("wo");
    assert_eq!(mode_lines(&h).len(), 1);
}

#[test]
fn enlarge_shrink_and_equalize() {
    let mut h = two_files();
    h.keys("<A-E>");
    assert_eq!(h.message(), "Can't enlarge window!");
    assert_eq!(h.bells, 0);
    h.keys("<A-S>");
    assert_eq!(h.message(), "Can't shrink window!");
    h.keys("wh");
    // WINDOW.RAT:117-181: from the window below, else above.
    h.keys("2<A-E>");
    assert_eq!(mode_lines(&h), [(3, "a.txt".into()), (10, "a.txt".into())]);
    h.keys("<A-S>");
    assert_eq!(mode_lines(&h), [(4, "a.txt".into()), (10, "a.txt".into())]);
    // And from the window menu, as the original's we and ws.
    h.keys("we");
    assert_eq!(mode_lines(&h), [(3, "a.txt".into()), (10, "a.txt".into())]);
    h.keys("ws");
    assert_eq!(mode_lines(&h), [(4, "a.txt".into()), (10, "a.txt".into())]);
    // WINDOW.RAT:283-297: spare lines go to the top windows.
    h.keys("whwq");
    assert_eq!(
        mode_lines(&h).iter().map(|m| m.0).collect::<Vec<_>>(),
        [3, 7, 10]
    );
}

#[test]
fn minimum_size_is_kept_when_others_grow() {
    let mut h = two_files();
    h.keys("whw#");
    assert_eq!(h.message(), "Window size will not be pushed below 4 lines.");
    h.keys("wp<A-E>");
    assert_eq!(h.message(), "Can't enlarge window!");
}

#[test]
fn fill_window_fits_the_end_of_the_file() {
    let mut h = two_files();
    h.keys("wh<A-P>wf");
    // Three lines: the two and the empty one after the last newline.
    assert_eq!(mode_lines(&h), [(3, "a.txt".into()), (10, "a.txt".into())]);
}

#[test]
fn buffer_list() {
    // BUFFER.RAT:355-444: files first, then other buffers; M for modified;
    // the page showing each, * for the current window"s.
    let mut h = Harness::empty(80, 12);
    h.files.insert("a.txt".into(), b"apple\nalpha\n".to_vec());
    h.files.insert("b.txt".into(), b"banana\nbeta\n".to_vec());
    h.open("a.txt");
    h.keys("^Ob.txt^M`x<Esc>wbnotes^M");
    h.keys("^P");
    let rows = h.rows();
    // A table now (Markdown, laid out), with the original's M and * (and R,
    // new, for readonly mode); the
    // current window's buffer is also in bold.
    // New: its lines, and its encoding.
    assert_eq!(
        rows[0],
        "MR │ Name  │ Language │ Size │ Pages │ Lines │ Encoding │ File"
    );
    assert_eq!(
        rows[2],
        "   │ a.txt │ Text     │   12 │ 0     │     2 │ UTF-8    │ a.txt"
    );
    assert_eq!(
        rows[3],
        "M  │ b.txt │ Text     │   13 │ 0     │     2 │ UTF-8    │ b.txt"
    );
    assert_eq!(
        rows[4],
        "   │ notes │ Text     │    0 │ 0*    │     0 │ UTF-8    │"
    );
    let bold: String = h.editor.render().rows[4]
        .spans
        .iter()
        .filter(|s| s.style == zilch_core::Style::Kind(zilch_core::Kind::Strong))
        .map(|s| s.text.as_str())
        .collect();
    assert_eq!(bold, "notes");
    assert_eq!(
        h.message(),
        "Enter goes to that buffer; q or Esc closes the list; ^F searches it."
    );
    assert!(
        h.rows()[10].starts_with("Buffer list"),
        "{:?}",
        h.rows()[10]
    );
    // Not again from itself, as help from help (from help, it switches).
    h.keys("^P");
    assert_eq!(h.message(), "Can't enter Buffer list!");
    // q goes back to the windows as they were (Enter, in the original).
    h.keys("q");
    assert!(!h.exited);
    assert_eq!(h.rows()[0], "apple");
    assert_eq!(h.text(), "");
    assert_eq!(h.message(), "");
}

#[test]
fn help_keeps_its_place() {
    let mut h = two_files();
    // The original's ^Q, which leaves help and the buffer list, and in a
    // file saves them all and exits.
    h.bind_markdown(
        "%mode readonly view\n\n| | |\n|---|---|\n\
         | {{leave_view_or_write_all_and_exit <F5>}} | |\n\
         %mode control\n\
         | {{write_all_modified_files_and_exit <F5>}} | |\n",
    );
    h.keys("<F1>");
    assert!(h.rows()[0].contains("Zilch keys"));
    assert_eq!(h.message(), "q, Esc or Enter closes help; ^F searches it.");
    h.keys("^FKeyboard macros<Esc>^M");
    assert_eq!(h.text(), "apple\nalpha\n");
    h.keys("<F1>");
    assert!(h.screen().contains("Keyboard macros"));
    assert!(!h.screen().contains("Zilch keys"));
    // The original's ^Q goes back too, without writing or exiting.
    h.keys("<F5>");
    assert!(!h.exited);
    assert_eq!(h.text(), "apple\nalpha\n");
    // And from a file beside the buffer list (the original showed it in
    // the list's window, with wc, which default's list leaves out).
    h.keys("^P^O^Ua.txt^M");
    assert_eq!(h.mode_line_rows().len(), 2);
    h.keys("<F5>");
    assert!(!h.exited);
    h.keys("<F5>");
    assert!(h.exited);
}

#[test]
fn write_to_a_new_name() {
    // FILEIO.RAT:121-150: the buffer takes the new file's name.
    let mut h = two_files();
    h.keys("`x<Esc>bac.txt^M");
    assert_eq!(h.files["c.txt"], b"xapple\nalpha\n");
    assert_eq!(h.files["a.txt"], b"apple\nalpha\n");
    assert_eq!(mode_lines(&h)[0].1, "c.txt");
    h.keys("`y<Esc>^S");
    assert_eq!(h.files["c.txt"], b"xyapple\nalpha\n");
    h.keys("ba^M");
    assert_eq!(h.message(), "Aborted.");
    h.keys("`z<Esc>ba^U^M");
    assert_eq!(h.message(), "Aborted.");
}

#[test]
fn read_and_insert_files() {
    let mut h = two_files();
    h.bind(&["delete_text <F5>"]);
    // Reading a file replaces the text; the buffer is modified, and undo brings it back.
    h.keys("bob.txt^M");
    assert_eq!(h.text(), "banana\nbeta\n");
    assert!(
        h.rows()[10].starts_with("<C> a.txt *"),
        "{:?}",
        h.rows()[10]
    );
    h.keys("^Z");
    assert_eq!(h.text(), "apple\nalpha\n");
    // Inserting a file puts it at the cursor between the marks (FILEIO.RAT:78-96).
    h.keys("xjbib.txt^M");
    assert_eq!(h.text(), "apple\nbanana\nbeta\nalpha\n");
    assert_eq!(h.cursor(), (0, 1));
    h.keys("<F5>");
    assert_eq!(h.text(), "apple\nalpha\n");
    h.keys("bonone.txt^M");
    assert_eq!(h.message(), "Can't read none.txt");
}

#[test]
fn start_up_layout() {
    // Commas share the screen; a space starts a page. The windows are made
    // equal and the top one is current (EDIT.RAT:146-165, with spaces and
    // commas swapped).
    let mut h = Harness::empty(40, 12);
    h.files.insert("a.txt".into(), b"a\n".to_vec());
    h.files.insert("b.txt".into(), b"b\n".to_vec());
    h.files.insert("c.txt".into(), b"c\n".to_vec());
    h.editor.open_file_groups(
        &[vec!["a.txt".into(), "b.txt".into()], vec!["c.txt".into()]],
        false,
    );
    h.service();
    assert_eq!(mode_lines(&h), [(5, "a.txt".into()), (10, "b.txt".into())]);
    assert_eq!(h.text(), "a\n");
    assert_eq!(
        h.message(),
        "Opened 3 files on 2 pages; + and - (or Alt++ and Alt+-, or Alt+Page Down and Alt+Page Up) go through them."
    );
    h.keys("<A-+>");
    assert_eq!(h.message(), "Page 1");
    assert_eq!(mode_lines(&h), [(10, "c.txt".into())]);
    assert_eq!(h.text(), "c\n");
}

/// The start-up message names the page keys of the set in use.
#[test]
fn the_start_up_message_names_the_page_keys() {
    let mut h = Harness::empty(40, 12);
    for f in ["a", "b", "c"] {
        h.files
            .insert(format!("{f}.txt"), format!("{f}\n").into_bytes());
    }
    h.editor
        .open_file_groups(&[vec!["a.txt".into()], vec!["c.txt".into()]], false);
    h.service();
    assert_eq!(
        h.message(),
        "Opened 2 files on 2 pages; + and - (or Alt++ and Alt+-, or Alt+Page Down and Alt+Page Up) go through them."
    );
}

#[test]
fn start_up_windows_get_four_lines() {
    // 10 rows: room for two windows of 4 lines and a mode line.
    let mut h = Harness::empty(40, 11);
    for f in ["a", "b", "c", "d"] {
        h.files
            .insert(format!("{f}.txt"), format!("{f}\n").into_bytes());
    }
    h.editor
        .open_files(&["a.txt", "b.txt", "c.txt", "d.txt"].map(String::from));
    h.service();
    assert_eq!(mode_lines(&h), [(4, "a.txt".into()), (9, "b.txt".into())]);
    assert_eq!(
        h.message(),
        "Opened 4 files on 2 pages; + and - (or Alt++ and Alt+-, or Alt+Page Down and Alt+Page Up) go through them."
    );
    // Windows that don't fit go on the next page (BUFFER.RAT:43-63).
    h.keys("<A-+>");
    assert_eq!(mode_lines(&h), [(4, "c.txt".into()), (9, "d.txt".into())]);
}

/// `--window-lines`: how many files share a page, at start-up and when
/// visiting a file, where the windows beside the current one keep their
/// lines.
#[test]
fn window_lines_say_how_many_files_share_a_page() {
    let names: Vec<String> = (b'a'..=b'n').map(|c| (c as char).to_string()).collect();
    for (lines, per_page) in [(1, 11), (2, 7), (3, 5), (5, 3), (10, 2), (22, 1), (500, 1)] {
        let mut h = Harness::empty(80, 24);
        h.editor.set_window_lines(lines);
        h.editor.open_files(&names);
        h.service();
        let bars = h.mode_line_rows();
        assert_eq!(
            (bars.len(), *bars.last().unwrap()),
            (per_page, 22),
            "{lines}"
        );
        h.keys("<A-+>");
        assert_eq!(
            h.mode_line_rows().len(),
            per_page.min(14 - per_page),
            "{lines}"
        );
    }
    // (12 rows, with the one it's beside.)
    for (lines, new) in [(1, 5), (2, 3), (3, 2), (5, 1), (10, 1)] {
        let mut h = Harness::empty(80, 24);
        h.editor.set_window_lines(lines);
        h.keys("wh<A-P>^O^U");
        h.paste(&names.join(","));
        h.keys("<Enter>");
        let bars = h.mode_line_rows();
        assert_eq!(bars.len(), new + 2, "{lines}");
        assert_eq!(bars[new..], [11, 22], "{lines}");
        assert!(
            bars.windows(2).all(|b| b[1] - b[0] > 1),
            "{lines}: {bars:?}"
        );
        // One alone halves the window.
        let mut h = Harness::empty(80, 24);
        h.editor.set_window_lines(lines);
        h.keys("^O^Ua^M");
        assert_eq!(h.mode_line_rows(), [11, 22]);
    }
}

#[test]
fn files_without_windows_are_read_when_shown() {
    // BUFFER.RAT bu_ready: read when first shown.
    let mut h = Harness::empty(80, 12);
    h.files.insert("a.txt".into(), b"a\n".to_vec());
    h.files.insert("b.txt".into(), b"b\n".to_vec());
    h.editor
        .open_file_groups(&[vec!["a.txt".into()], vec!["b.txt".into()]], false);
    h.service();
    // Changed on disk before its page is shown: the new text is what"s read.
    h.files.insert("b.txt".into(), b"newer\n".to_vec());
    h.keys("^P");
    // Not read yet: no size.
    assert!(
        h.rows()[3].starts_with("   │ b.txt │ Text     │      │ 1"),
        "{:?}",
        h.rows()
    );
    h.keys("q<A-+>");
    assert_eq!(h.text(), "newer\n");
}

#[test]
fn a_folder_is_not_a_file() {
    let mut h = two_files();
    h.folders.push("dir".into());
    h.keys("^Odir^M");
    assert_eq!(h.message(), "dir is a folder, not a file.");
    assert_eq!(mode_lines(&h), [(10, "a.txt".into())]);
    h.keys("wcdir^M");
    assert_eq!(h.message(), "dir is a folder, not a file.");
    assert_eq!(mode_lines(&h), [(10, "a.txt".into())]);
    h.keys("^P");
    assert!(!h.screen().contains("dir"));
    h.keys("qbodir^M");
    assert_eq!(h.message(), "dir is a folder, not a file.");
    h.keys("bidir^M");
    assert_eq!(h.message(), "dir is a folder, not a file.");
    assert_eq!(h.text(), "apple\nalpha\n");
}

#[test]
fn a_folder_alone_leaves_an_empty_buffer() {
    let mut h = Harness::empty(40, 12);
    h.folders.push("dir".into());
    h.open("dir");
    assert_eq!(h.message(), "dir is a folder, not a file.");
    assert_eq!(mode_lines(&h), [(10, "main".into())]);
}

#[test]
fn same_names_are_numbered() {
    let mut h = Harness::empty(40, 12);
    h.files.insert("one/x.txt".into(), b"1\n".to_vec());
    h.files.insert("two/x.txt".into(), b"2\n".to_vec());
    h.editor
        .open_files(&["one/x.txt".to_string(), "two/x.txt".to_string()]);
    h.service();
    assert_eq!(
        mode_lines(&h),
        [(5, "x.txt".into()), (10, "x.txt<2>".into())]
    );
    assert_eq!(h.message(), "Opened 2 files.");
}

/// Case counts in buffers' names, as in files', but not on Windows.
#[test]
fn names_differing_in_case_are_two_buffers() {
    let names = |h: &Harness| mode_lines(h).into_iter().map(|m| m.1).collect::<Vec<_>>();
    let start = |folder: &str| {
        let mut h = Harness::empty(40, 12);
        h.editor.set_current_folder(folder);
        h.files.insert("one/abc".into(), b"1\n".to_vec());
        h.files.insert("two/ABC".into(), b"2\n".to_vec());
        h.editor.open_files(&["one/abc".into(), "two/ABC".into()]);
        h.service();
        h
    };
    let mut h = start("/home/me");
    assert_eq!(names(&h), ["abc", "ABC"]);
    h.keys("wxABC^M");
    assert_eq!(h.text(), "2\n");
    h.keys("wxabc^M");
    assert_eq!(h.text(), "1\n");
    // Saved under a name that differs only in case, it takes it.
    h.keys("ba^Uone/Abc^M");
    assert_eq!(names(&h), ["Abc", "ABC"]);
    h.keys("ba^Uone/ABC^M");
    assert_eq!(names(&h), ["ABC<2>", "ABC"]);

    let mut h = start("C:\\me");
    assert_eq!(names(&h), ["abc", "ABC<2>"]);
    h.keys("wxABC^M");
    assert_eq!(h.text(), "1\n");
}

#[test]
fn a_smaller_screen_drops_windows_that_dont_fit() {
    let mut h = two_files();
    h.keys("whwh");
    assert_eq!(mode_lines(&h).len(), 3);
    // Five rows: room for three mode lines and a line; four, for one less.
    h.editor.handle_resize(40, 6);
    assert_eq!(mode_lines(&h).len(), 3);
    h.editor.handle_resize(40, 4);
    assert_eq!(mode_lines(&h).len(), 2);
    h.editor.handle_resize(40, 12);
    assert_eq!(mode_lines(&h).last().unwrap().0, 10);
}

/// New: one question for all of them, with no answer by default (the
/// original asked about the current one, then whether to abandon the rest:
/// EDIT.RAT:187-217).
#[test]
fn exit_asks_about_all_the_modified_files() {
    let both = || {
        let mut h = two_files();
        h.keys("`x<Esc>^Ob.txt^M`y<Esc>^Q");
        assert_eq!(h.rows()[11], "Save 2 files before exiting [y/n]?");
        h
    };
    let mut h = both();
    // Return, or anything but yes or no, asks again; ^G or Esc stays.
    h.keys("^M");
    assert_eq!(h.rows()[11], "Save 2 files before exiting [y/n]?");
    h.keys("what^M");
    assert_eq!(h.rows()[11], "Save 2 files before exiting [y/n]?");
    h.keys("y<Esc>");
    assert!(!h.exited);
    assert_eq!(h.files["a.txt"], b"apple\nalpha\n");
    h.keys("^Qy^M");
    assert!(h.exited);
    assert_eq!(h.files["a.txt"], b"xapple\nalpha\n");
    assert_eq!(h.files["b.txt"], b"ybanana\nbeta\n");
    let mut h = both();
    h.keys("No^M");
    assert!(h.exited);
    assert_eq!(h.files["a.txt"], b"apple\nalpha\n");
    assert_eq!(h.files["b.txt"], b"banana\nbeta\n");
}

/// The current file isn't modified but another is: the same question, by
/// its name.
#[test]
fn exit_asks_about_another_modified_file() {
    let mut h = two_files();
    h.keys("`x<Esc>^Ob.txt^M^Q");
    assert_eq!(h.rows()[11], "Save a.txt before exiting [y/n]?");
    h.keys("y^M");
    assert!(h.exited);
    assert_eq!(h.files["a.txt"], b"xapple\nalpha\n");
}

/// The current buffer, with no file, is asked its name before the rest are
/// saved; aborting that stays in Zilch with nothing lost.
#[test]
fn exit_saves_a_buffer_with_no_file_too() {
    let mut h = two_files();
    h.keys("`x<Esc>wbnotes^M`z<Esc>^Q");
    assert_eq!(h.rows()[11], "Save 2 files before exiting [y/n]?");
    h.keys("y^M");
    assert_eq!(h.rows()[11], "Write buffer notes to file: ./");
    h.keys("<Esc>");
    assert!(!h.exited);
    h.keys("^Qy^Mn.txt^M");
    assert!(h.exited);
    assert_eq!(h.files["n.txt"], b"z");
    assert_eq!(h.files["a.txt"], b"xapple\nalpha\n");
}

#[test]
fn the_buffer_list_shows_every_page() {
    let mut h = two_files();
    h.keys("<A-#>3^M^Ob.txt^M<A-#>2^M");
    h.keys("^P");
    let rows = h.rows();
    assert!(
        rows[2].starts_with("   │ a.txt │ Text     │   12 │ 0, 2, 3"),
        "{rows:?}"
    );
    // The current window's buffer: * after this page.
    assert!(
        rows[3].starts_with("   │ b.txt │ Text     │   12 │ 2*, 3"),
        "{rows:?}"
    );
    assert!(rows.join(" ").contains("This is page 2."), "{rows:?}");
}

/// New: Return in the buffer list goes to the window showing the buffer on
/// its line, or opens it in a new one below, as `wb` does (the original only
/// closed the list). The cursor starts on the buffer edited before this one.
#[test]
fn return_in_the_buffer_list_opens_a_buffer() {
    let mut h = Harness::empty(80, 14);
    for (name, text) in [("a.txt", "apple\n"), ("b.txt", "banana\n"), ("c.txt", "")] {
        h.files.insert(name.into(), text.as_bytes().to_vec());
    }
    h.open("a.txt");
    h.keys("wcb.txt^Mwcc.txt^M^P");
    assert_eq!(h.cursor().1, 3, "on b.txt, the one before");
    h.keys("^M");
    assert!(!h.exited);
    let names: Vec<_> = mode_lines(&h).into_iter().map(|m| m.1).collect();
    assert_eq!(names, ["c.txt", "b.txt"], "below, and current");
    assert_eq!(h.text(), "banana\n");
    // Showing already: to its window, and back, with no new one.
    for text in ["", "banana\n"] {
        h.keys("^P^M");
        assert_eq!(h.text(), text);
        assert_eq!(mode_lines(&h).len(), 2);
    }
    // Another line: a.txt isn't showing.
    h.keys("^P<Up><Up>^M");
    assert_eq!(h.text(), "apple\n");
    assert_eq!(mode_lines(&h).len(), 3);
    // Off the buffers, it says so; q changes nothing.
    h.keys("wo^P<Up><Up><Up>^M");
    assert_eq!(h.message(), "There's no buffer on this line.");
    h.keys("q");
    assert_eq!(mode_lines(&h).len(), 1);
}

/// A buffer showing on another page: Return in the list goes to that page
/// and its window; on this page as well, to the one here.
#[test]
fn the_buffer_list_goes_to_a_buffer_s_page() {
    let mut h = two_files();
    h.bind(&["display_window_status <F5>"]);
    h.files.insert("c.txt".into(), b"cherry\n".to_vec());
    // Page 2 has b.txt and c.txt, c.txt current; page 0 only a.txt.
    h.keys("<A-#>2^Mwcb.txt^M^Oc.txt^M<A-#>0^M");
    assert_eq!(mode_lines(&h).len(), 1);
    h.keys("^P<Up>^M");
    assert_eq!(h.message(), "Page 2");
    assert_eq!(h.text(), "banana\nbeta\n");
    let names: Vec<_> = mode_lines(&h).into_iter().map(|m| m.1).collect();
    assert_eq!(names, ["b.txt", "c.txt"], "no new window");
    // On page 0 too now: the window here, with the page as it was.
    h.keys("<A-#>0^M^Ob.txt^M<A-P>^P^M");
    assert_eq!(h.text(), "banana\nbeta\n");
    h.keys("<F5>");
    assert!(h.message().contains("Page: 0  "), "{}", h.message());
    assert_eq!(mode_lines(&h).len(), 2);
}

/// A name cut off by the screen's width, or with Markdown's characters in
/// it, opens the right buffer.
#[test]
fn the_buffer_list_opens_odd_names() {
    let mut h = Harness::empty(24, 14);
    for name in ["a|b*.txt", "│ - x.txt"] {
        h.files.insert(name.into(), name.as_bytes().to_vec());
    }
    h.open("a|b*.txt");
    h.keys("wc\"│ - x.txt\"^M^P^M");
    assert_eq!(h.text(), "a|b*.txt");
    h.keys("wo^P^M");
    assert_eq!(h.text(), "│ - x.txt");
}
