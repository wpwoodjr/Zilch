# Mapping files

Each file describes one language for Zilch: which files it's for, how to
indent, what `f` and `v` stop at, and the templates that insert-mode `\`
and a key insert (architecture-plan.md section 3.11). Zilch has these built
in; a file in `~/.config/zilch/maps/` (`%APPDATA%\zilch\maps\` on Windows)
with the same `%language` replaces one, and others add languages.

## Settings

| Setting | Meaning |
|---|---|
| `%language NAME` | The name `wm` takes |
| `%extensions rs ...` | File name extensions, in any case |
| `%first_line REGEX` | A file with no known extension is this language if its first line matches (`^#!.*\bpython`) |
| `%indent_step N` | Columns for `^E ^W ^B ^V` and templates (else 2) |
| `%indent_with tabs` or `spaces` | Tabs then spaces (the original), or spaces only |
| `%indent_after REGEX` | A line whose text up to the cursor matches this (`[{(\[][ \t]*$`) has the next line indented a step more by Return in `default`, and so does Tab there; not if the match starts in a comment or a string |
| `%comment_column N` | Where `\{` goes, counting from 1 (else 41) |
| `%comment REGEX` | A comment line starts with this, after its indentation |
| `%comment_with OPEN [CLOSE]` | What `toggle_comment` puts before a line, and after it (`//`, `<!-- -->`) |
| `%attached REGEX` | So does a line that goes with the definition below it (attributes, decorators) |
| `%definition REGEX` | A definition: the line where a match ends. Several are allowed. `^` matches at the start of any line |
| `%not_definition REGEX` | Lines that aren't definitions after all |
| `%wrap on` or `off` | Long lines go on over more rows (else they're cut off, the cursor's line sliding sideways); `wu` changes it for a buffer |
| `%wrap_indent REGEX` | After a wrapped line's indentation, what its later rows start under too: a list marker |
| `%brackets ()[]{}` | The pairs `goto_opening_bracket` and `goto_closing_bracket` go by, each opening then closing (else these) |
| `%preview markdown` | `xp` shows a preview, laid out as Markdown |
| `%highlighter NAME` | The engine that highlights it: `markdown`, or `rules` for the rules below |

The value is the rest of the line, so a setting can't have a comment after
it. Regular expressions are as in Rust's `regex` crate. A definition is
matched across the whole text, so a class such as `[^;]` would run on into
the lines below: write `[^;\n]`.

`f` and `v` go to the previous or next definition, but first back over the
comment, attached and blank lines above it to the code before it: they stop
at the first non-blank line after that code, so a definition's comments
and attributes show with it.

## Highlighting rules

With `%highlighter rules`, these settings say how the language's text is
coloured. Each can be given more than once.

| Setting | Meaning |
|---|---|
| `%keywords WORD ...` | Words that are keywords |
| `%types WORD ...` | Words that are types |
| `%constants WORD ...` | Words that are constants (`true`, `None`) |
| `%functions WORD ...` | Words that are built-in functions or commands |
| `%line_comment OPEN ...` | A comment from this to the end of the line |
| `%block_comment OPEN CLOSE [nested]` | A comment between these, over any number of lines; `nested`: an opening inside needs its own close |
| `%string OPEN CLOSE [multiline] [raw]` | A string between these. `\` takes the next character as it is, unless `raw`; it ends with its line unless `multiline` |
| `%match KINDS REGEX` | Text the pattern matches is of that kind. With groups in the pattern, each group takes the kind in the same place in a list (`keyword,string`), and the rest of the match is as if unmatched |

Kinds are `keyword`, `type`, `function`, `comment`, `string`, `number`,
`constant`, `operator` and `punctuation`; the terminal chooses how each
looks. Comments, strings and patterns are found left to right: whichever
starts first wins, and of those starting at the same place, strings and
block comments (the longest opening first), then line comments, then
patterns in the order written. An opening that starts with a letter (`r"`)
must start a word. A listed word keeps its kind inside a pattern's match,
so `if (` isn't a function call. The rest of the text is coloured only
where it's a listed word.

A pattern is matched within a line, so `^` is the start of the line. Only
multi-line comments and strings carry on to the next line: Zilch keeps
where each line starts, so after an edit only the lines from there on, as
far as the screen, are looked at again.

## Templates

A template is a key, then spaces or tabs, then its text: what insert-mode
`\` and that key insert (in either case). The text is as typed in insert
mode, with these codes. A template starts from its line's indentation:
where its text starts if there's text before the cursor, else where Tab
would go (or the cursor, if further).

| Code | Meaning |
|---|---|
| `^I` | To the template's indentation, or a space if already past it |
| `^M` | Return |
| `^E` `^W` | The template's indentation a step in or out, and the line indented to it |
| `^P`text`^P` | Show text on the message line |
| `^[`xy | A stop: what follows is held back until the next Esc. x = `+` or `-` indents the line a step in or out, y = `+` or `-` then moves only the template's indentation; `0` leaves either alone |
| `\`c | The character c as it is (not upper-cased by `w^`): `\^`, `\\` |
| `\`ddd | The character with that octal code: `\40` is a space |

Write a space at the end of a template as `\40`, as editors often remove
trailing spaces. Keys are written as in a bindings file: `\40` for Space,
`\#` for `#`, `\%` for `%`. Lines starting with `#` are comments.

Entry `[` is what `\[` inserts (a block), and `\{` goes to the comment
column before inserting entry `{`.
