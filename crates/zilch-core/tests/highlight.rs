//! Syntax highlighting: the engines, and highlighting on the screen.
//!
//! Each engine's samples are checked with [`annotate`]: under each line of
//! the sample, a letter for the kind of each character.

mod harness;

use harness::Harness;
use std::rc::Rc;
use zilch_core::highlight::{Engine, engine_named};
use zilch_core::mappings::{BUILT_IN, parse};
use zilch_core::text::Text;
use zilch_core::undo::{Edit, Place, Replacements};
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
        Some(Kind::Strikethrough) => 'x',
        Some(Kind::Markup) => 'm',
        Some(Kind::Added) => '+',
        Some(Kind::Removed) => '-',
        Some(Kind::Changed) => '~',
    }
}

/// The engine named `name`, else the one the built-in mapping file
/// `name.map` sets up (the rules engine, with its rules).
fn engine(name: &str) -> Rc<dyn Engine> {
    if let Some(e) = engine_named(name) {
        return e;
    }
    let file = format!("{name}.map");
    let (_, src) = BUILT_IN
        .iter()
        .find(|(f, _)| *f == file)
        .expect("a mapping file");
    let (lang, warnings) = parse(&file, src);
    assert!(warnings.is_empty(), "{warnings:?}");
    lang.highlighter.expect("a highlighter")
}

/// `text` with, after each line, a line of the kinds of its characters.
fn annotate(engine_name: &str, text: &str) -> String {
    let kinds = engine(engine_name).highlight(text);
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

#[test]
fn rust() {
    check(
        "rust",
        r##"/* outer /* inner */ still */
#############################
#[derive(Debug)]
CCCCCCCCCCCCCCCC
pub fn parse<'a>(s: &'a str) -> Option<u32> {
kkk.kk.fffff.tt......tt.ttt.....tttttt.ttt...
    let c = '"'; // a quote
....kkk....."""..##########
    let r = r#"raw "x""#;
....kkk....."""""""""""".
    println!("{}\n", MAX_LEN + 0x1F + 2.5e3);
....ffffffff.""""""..CCCCCCC...0000...00000..
    Some(Vec::new().len() as u32)
....CCCC.ttt..fff...fff...kk.ttt.
}
.
"##,
    );
}

#[test]
fn go() {
    check(
        "go",
        r##"package main
kkkkkkk.....
// Sum adds.
############
func Sum(xs []int) int {
kkkk.fff......ttt..ttt..
	s := `raw
......""""
string`
"""""""
	return len(xs) + 0x10 + nil
.kkkkkk.fff.......0000...CCC
}
.
"##,
    );
}

#[test]
fn c() {
    check(
        "c",
        r##"#include <stdio.h>
kkkkkkkk."""""""""
#define MAX 10
kkkkkkk.....00
/* A
####
   comment. */
##############
static unsigned int f(char *s) {
kkkkkk.tttttttt.ttt.f.tttt......
    return printf("%d\n", 'x' + 1.5f) == EOF;
....kkkkkk.ffffff."""""".."""...0000.....CCC.
}
.
"##,
    );
}

#[test]
fn cpp() {
    check(
        "cpp",
        r##"#include <vector>
kkkkkkkk.""""""""
namespace z {
kkkkkkkkk....
template <typename T> class Box {
kkkkkkkk..kkkkkkkk....kkkkk......
    auto s = R"(raw " string)";
....kkkk.....""""""""""""""""".
    bool ok() const noexcept { return this != nullptr; }
....tttt.ff...kkkkk.kkkkkkkk...kkkkkk.kkkk....CCCCCCC...
};
..
}
.
"##,
    );
}

#[test]
fn javascript() {
    check(
        "javascript",
        r##"// A comment.
#############
export async function load(url) {
kkkkkk.kkkkk.kkkkkkkk.ffff.......
  const t = `line ${url}
..kkkkk.....""""""""""""
more`;
""""".
  return new Map([[1, "a"]]) ?? null;
..kkkkkk.kkk.ttt...0..""".......CCCC.
}
.
"##,
    );
}

#[test]
fn typescript() {
    check(
        "typescript",
        r##"@Component
CCCCCCCCCC
interface Point { x: number; y?: string }
kkkkkkkkk.ttttt......tttttt......tttttt..
const p: Point = { x: 1n, y: 'y' } satisfies Point;
kkkkk....ttttt........00....."""...kkkkkkkkk.ttttt.
"##,
    );
}

#[test]
fn python() {
    check(
        "python",
        r##"@dataclass
CCCCCCCCCC
class Point:
kkkkk.ttttt.
    """Docs
...."""""""
    over lines."""
""""""""""""""""""
    def norm(self, x: int = 0x1F) -> float:
....kkk.ffff.CCCC.....ttt...0000.....ttttt.
        return len(self.x) + 1.5j  # done
........kkkkkk.fff.CCCC......0000..######
"##,
    );
}

#[test]
fn swift() {
    check(
        "swift",
        r##"/* a /* nested */ comment */
############################
@MainActor
CCCCCCCCCC
struct Point {
kkkkkk.ttttt..
    let s = """
....kkk....."""
    multi
"""""""""
    """
"""""""
    func norm(_ x: Int) -> Double { return sqrt(Double(x)) * 2.0 }
....kkkk.ffff......ttt.....tttttt...kkkkkk.ffff.tttttt.......000..
}
.
#if DEBUG
kkk.ttttt
"##,
    );
}

#[test]
fn bash() {
    check(
        "bash",
        r##"#!/bin/bash
###########
greet() {
fffff....
  local name=${1:-world} # say hi
..fffff......CCCCCCCCCCC.########
  if [ "$name" != 'x' ]; then echo "Hi $name#1" $#; fi
..kk..."""""""...."""....kkkk.ffff."""""""""""".CC..kk
  return 0
..kkkkkk.0
}
.
"##,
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
    // Edits change it: the second line becomes a heading too, at once in a
    // file this small (until 2026-12-27 once typing paused, as it still is
    // in one of a million characters or more, the kinds until then moved
    // along).
    h.keys("<Down><Down>`## <Esc>");
    // Bold inside a heading is still bold: the innermost kind wins.
    assert_eq!(styled(&h, 2, Kind::Heading), "Some  text.");
    assert_eq!(styled(&h, 2, Kind::Strong), "bold");
    // A language without a highlighter: plain.
    h.keys("<C-A-b>mtext^M");
    assert_eq!(styled(&h, 0, Kind::Heading), "");
    h.keys("<C-A-b>mmarkdown^M");
    assert_eq!(styled(&h, 0, Kind::Heading), "Title");
}

#[test]
fn plain_text_is_plain() {
    let h = editing("notes.txt", "fn main() {}\n");
    let frame = h.editor.render();
    assert!(
        frame.rows[0].spans.iter().all(|s| s.style == Style::Text),
        "{:?}",
        frame.rows[0]
    );
}

#[test]
fn a_comment_opened_and_closed_changes_the_lines_after_it() {
    let mut h = editing("m.rs", "fn a() {}\nfn b() {}\nfn c() {}\n");
    assert_eq!(styled(&h, 2, Kind::Keyword), "fn");
    // Open a comment on the first line: the lines below are in it.
    h.keys("`/* <Esc>");
    assert_eq!(styled(&h, 2, Kind::Comment), "fn c() {}");
    assert_eq!(styled(&h, 2, Kind::Keyword), "");
    // Close it on the second.
    h.keys("<Down><End>`*/<Esc>");
    assert_eq!(styled(&h, 1, Kind::Comment), "fn b() {}*/");
    assert_eq!(styled(&h, 2, Kind::Keyword), "fn");
    assert_eq!(styled(&h, 2, Kind::Function), "c");
}

/// The highlighter after edits, line by line as drawing asks, gives what
/// the engine gives for the whole text.
#[test]
fn edits_keep_the_highlighter_right() {
    let engine = engine("python");
    let start = "x = 1\ns = \"\"\"a\nb\"\"\"\ndef f():\n    return 'q'  # c\n";
    let mut text = Text::new(start);
    let mut h = zilch_core::highlight::highlighter(&engine);
    h.replaced(&text);
    // Every quote on the second and third lines, and back again.
    let mut places = Replacements::default();
    let (old, new) = ("\"\"\"", "'");
    places.push(Place { gap: 10, old, new });
    places.push(Place { gap: 3, old, new });
    let replace = Edit::Replace {
        places: std::rc::Rc::new(places),
        undo: false,
    };
    let edits = [
        replace.clone(),
        replace.inverse(),
        Edit::Insert {
            at: 0,
            text: "\"\"\"".into(),
        },
        Edit::Delete {
            at: 0,
            text: "\"\"\"".into(),
        },
        Edit::Insert {
            at: 9,
            text: "'".into(),
        },
        Edit::Insert {
            at: 20,
            text: "\n# x\n".into(),
        },
        Edit::Delete {
            at: 6,
            text: "s = ".into(),
        },
    ];
    for edit in edits {
        match &edit {
            Edit::Insert { at, text: s } => text.insert(*at, s),
            Edit::Delete { at, text: s } => text.remove(*at..*at + s.chars().count()),
            Edit::Replace { places, undo } => text.replace_places(places.iter().map(|p| {
                let (old, new) = if *undo {
                    (p.new, p.old)
                } else {
                    (p.old, p.new)
                };
                (p.gap, old.chars().count(), new)
            })),
        }
        h.edited(&text, &edit);
        let all = engine.highlight(&text.to_string());
        // Asked for one line at a time, from the bottom up.
        let mut got = Vec::new();
        for line in (0..text.line_count()).rev() {
            let r = text.line_start(line)..text.line_start(line + 1);
            got.splice(0..0, h.kinds(&text, r));
        }
        let joined: Vec<_> = got.into_iter().fold(
            Vec::new(),
            |mut v: Vec<(std::ops::Range<usize>, Kind)>, (r, k)| {
                match v.last_mut() {
                    Some((last, lk)) if last.end == r.start && *lk == k => last.end = r.end,
                    _ => v.push((r, k)),
                }
                v
            },
        );
        assert_eq!(joined, all, "after {edit:?}: {:?}", text.to_string());
    }
}

#[test]
fn a_script_is_known_by_its_first_line() {
    let h = editing("deploy", "#!/usr/bin/env bash\necho hi\n");
    assert_eq!(styled(&h, 1, Kind::Function), "echo");
    let h = editing("tool", "#!/usr/bin/python3\nprint(1)\n");
    assert_eq!(styled(&h, 1, Kind::Function), "print");
}

#[test]
fn bad_rules_are_reported() {
    let (_, warnings) = parse(
        "x.map",
        "%language X\n%highlighter rules\n%match colour x\n%string \"\n%block_comment /* */ deep\n",
    );
    assert_eq!(
        warnings,
        [
            "x.map:3: %match: no kind is called \"colour\"",
            "x.map:4: %string needs an opening and a closing",
            "x.map:5: %block_comment: \"deep\" isn't multiline, raw or nested",
        ]
    );
    let (_, warnings) = parse("y.map", "%language Y\n%keywords if\n");
    assert_eq!(
        warnings,
        ["y.map: highlighting rules, but no %highlighter rules"]
    );
}

#[test]
fn code_blocks_in_a_preview_are_highlighted_in_their_language() {
    // Markdown is the only engine so far, so a Markdown code block shows it.
    let mut h = editing(
        "r.md",
        "Text.\n\n```markdown\n# Inside\n```\n\n```\nplain\n```\n",
    );
    h.keys("<C-A-b>p");
    // The preview is in a pane beside the source, which shows the same
    // lines.
    let rows = h.columns(32, 60);
    let styled = |row: usize, k: Kind| -> String {
        let spans = &h.editor.render().rows[row].spans;
        let theirs = spans
            .iter()
            .filter(|s| s.col > 30 && s.style == Style::Kind(k));
        theirs.map(|s| s.text.as_str()).collect()
    };
    let inside = rows.iter().position(|r| r.trim() == "# Inside").unwrap();
    assert_eq!(styled(inside, Kind::Heading), "Inside");
    let plain = rows.iter().position(|r| r.trim() == "plain").unwrap();
    assert_eq!(styled(plain, Kind::Code), "plain");
}

#[test]
fn a_session_keeps_the_highlighting_of_a_language_set_by_hand() {
    let mut h = editing("notes.txt", "# Notes\n");
    assert_eq!(styled(&h, 0, Kind::Heading), "");
    h.keys("<C-A-b>mmarkdown^M");
    assert_eq!(styled(&h, 0, Kind::Heading), "Notes");
    let s = h.editor.session().unwrap();
    let mut h2 = Harness::empty(60, 20);
    h2.files.insert("notes.txt".into(), b"# Notes\n".to_vec());
    h2.editor.restore_session(&s, false);
    h2.service();
    assert_eq!(styled(&h2, 0, Kind::Heading), "Notes");
}
