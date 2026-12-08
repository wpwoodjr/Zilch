//! Syntax highlighting: the engines, and highlighting on the screen.
//!
//! Each engine's samples are checked with [`annotate`]: under each line of
//! the sample, a letter for the kind of each character.

mod harness;

use harness::Harness;
use zilch_core::highlight::engine_named;
use zilch_core::{Kind, Style};

/// A letter for each kind, `.` for none.
fn letter(k: Option<Kind>) -> char {
    match k {
        None => '.',
        Some(Kind::Keyword) => 'k',
        Some(Kind::Type) => 't',
        Some(Kind::Function) => 'f',
        Some(Kind::Comment) => '#',
        Some(Kind::String) => '"',
        Some(Kind::Number) => '0',
        Some(Kind::Constant) => 'C',
        Some(Kind::Operator) => 'o',
        Some(Kind::Punctuation) => 'p',
        Some(Kind::Heading) => 'H',
        Some(Kind::Emphasis) => 'e',
        Some(Kind::Strong) => 'S',
        Some(Kind::Code) => '`',
        Some(Kind::Link) => 'l',
        Some(Kind::Quote) => 'q',
        Some(Kind::Markup) => 'm',
    }
}

/// `text` with, after each line, a line of the kinds of its characters.
fn annotate(engine: &str, text: &str) -> String {
    let kinds = engine_named(engine).expect("an engine").highlight(text);
    let mut out = String::new();
    let mut pos = 0;
    for line in text.lines() {
        out.push_str(line);
        out.push('\n');
        for _ in line.chars() {
            let k = kinds
                .iter()
                .find(|(r, _)| r.contains(&pos))
                .map(|(_, k)| *k);
            out.push(letter(k));
            pos += 1;
        }
        out.push('\n');
        pos += 1;
    }
    out
}

/// Checks a sample: `expected` is the sample with its kinds lines.
fn check(engine: &str, expected: &str) {
    let text: String = expected
        .lines()
        .step_by(2)
        .map(|l| format!("{l}\n"))
        .collect();
    assert_eq!(annotate(engine, &text), expected, "engine {engine}");
}

#[test]
fn markdown() {
    check(
        "markdown",
        "\
# Title
mmHHHHH
Some **bold**, *it* and `code`.
.....mmSSSSmm..meem.....m````m.
- [link](http://x)
mmmllllmmmmmmmmmmm
> quote
mmqqqqq
",
    );
    check(
        "markdown",
        "\
```rust
mmmmmmm
let x = 1;
``````````
```
mmm
",
    );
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

fn editing(name: &str, text: &str) -> Harness {
    let mut h = Harness::empty(60, 20);
    h.files.insert(name.into(), text.as_bytes().to_vec());
    h.open(name);
    h
}

#[test]
fn a_markdown_file_is_highlighted() {
    let mut h = editing("r.md", "# Title\n\nSome **bold** text.\n");
    assert_eq!(styled(&h, 0, Kind::Heading), "Title");
    assert_eq!(styled(&h, 0, Kind::Markup), "# ");
    assert_eq!(styled(&h, 2, Kind::Strong), "bold");
    // Edits change it: the second line becomes a heading too.
    h.keys("jj`## ^[");
    // Bold inside a heading is still bold: the innermost kind wins.
    assert_eq!(styled(&h, 2, Kind::Heading), "Some  text.");
    assert_eq!(styled(&h, 2, Kind::Strong), "bold");
    // A language without a highlighter: plain.
    h.keys("wmtext^M");
    assert_eq!(styled(&h, 0, Kind::Heading), "");
    h.keys("wmmarkdown^M");
    assert_eq!(styled(&h, 0, Kind::Heading), "Title");
}

#[test]
fn other_files_are_plain_for_now() {
    let h = editing("m.rs", "fn main() {}\n");
    let frame = h.editor.render();
    assert!(
        frame.rows[0].spans.iter().all(|s| s.style == Style::Text),
        "{:?}",
        frame.rows[0]
    );
}

#[test]
fn code_blocks_in_a_preview_are_highlighted_in_their_language() {
    // Markdown is the only engine so far, so a Markdown code block shows it.
    let mut h = editing(
        "r.md",
        "Text.\n\n```markdown\n# Inside\n```\n\n```\nplain\n```\n",
    );
    h.keys("xp");
    let rows = h.rows();
    // The preview is below the source, which shows the same lines.
    let inside = rows.iter().rposition(|r| r.trim() == "# Inside").unwrap();
    assert_eq!(styled(&h, inside, Kind::Heading), "Inside");
    let plain = rows.iter().rposition(|r| r.trim() == "plain").unwrap();
    assert_eq!(styled(&h, plain, Kind::Code), "plain");
}

#[test]
fn a_session_keeps_the_highlighting_of_a_language_set_with_wm() {
    let mut h = editing("notes.txt", "# Notes\n");
    assert_eq!(styled(&h, 0, Kind::Heading), "");
    h.keys("wmmarkdown^M");
    assert_eq!(styled(&h, 0, Kind::Heading), "Notes");
    let s = h.editor.session().unwrap();
    let mut h2 = Harness::empty(60, 20);
    h2.files.insert("notes.txt".into(), b"# Notes\n".to_vec());
    h2.editor.restore_session(&s, false);
    h2.service();
    assert_eq!(styled(&h2, 0, Kind::Heading), "Notes");
}
