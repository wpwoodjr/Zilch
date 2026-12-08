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
| `%indent_step N` | Columns for `^E ^W ^B ^V` and templates (else 2) |
| `%indent_with tabs` or `spaces` | Tabs then spaces (the original), or spaces only |
| `%tab_stop N` | The first tab stop, a column counting from 1 |
| `%comment_column N` | Where `\{` goes, counting from 1 (else 41) |
| `%comment REGEX` | A comment line starts with this, after its indentation |
| `%attached REGEX` | So does a line that goes with the definition below it (attributes, decorators) |
| `%definition REGEX` | A definition: the line where a match ends. Several are allowed. `^` matches at the start of any line |
| `%not_definition REGEX` | Lines that aren't definitions after all |
| `%preview markdown` | `xp` shows a preview, laid out as Markdown |
| `%highlighter NAME` | The engine that highlights it: `markdown` (more to come) |

The value is the rest of the line, so a setting can't have a comment after
it. Regular expressions are as in Rust's `regex` crate. A definition is
matched across the whole text, so a class such as `[^;]` would run on into
the lines below: write `[^;\n]`.

`f` and `v` go to the previous or next definition, but first back over the
comment, attached and blank lines above it to the code before it: they stop
at the first non-blank line after that code, so a definition's comments
and attributes show with it.

## Templates

A template is a key, then spaces or tabs, then its text: what insert-mode
`\` and that key insert (in either case). The text is as typed in insert
mode, with these codes:

| Code | Meaning |
|---|---|
| `^I` | To the tab stop, or a space if already past it |
| `^M` | Return |
| `^E` `^W` | The tab stop a step in or out, and the line indented to it |
| `^P`text`^P` | Show text on the message line |
| `^[`xy | A stop: what follows is held back until the next Esc. x = `+` or `-` indents the line a step in or out, y = `+` or `-` then moves only the tab stop; `0` leaves either alone |
| `\`c | The character c as it is (not upper-cased by `w^`): `\^`, `\\` |
| `\`ddd | The character with that octal code: `\40` is a space |

Write a space at the end of a template as `\40`, as editors often remove
trailing spaces. Keys are written as in a bindings file: `\40` for Space,
`\#` for `#`, `\%` for `%`. Lines starting with `#` are comments.

Entry `[` is what `\[` inserts (a block), and `\{` goes to the comment
column before inserting entry `{`.
