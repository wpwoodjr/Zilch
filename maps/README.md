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
| `%blocks_by_indentation` | A block ends where its indentation does, with nothing to close it (Python): where Tab would go after a block is only as deep as a line can be, so a template on a blank line starts at the cursor, not there (Return and Shift+Tab choose) |
| `%indent_after REGEX` | A line whose text up to the cursor matches this (`[{(\[][ \t]*$`) has the next line indented a step more by Return in `default`, and so does Tab there; not if the match starts in a comment or a string |
| `%comment_column N` | Where a comment after text goes, counting from 1 (else 41) |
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

A template is a key, then spaces or tabs, then its first line: what
insert-mode `\` and that key insert (in either case). Lines under it that
start with a space go on it, with any blank lines between them, so it's
written as it will look:

```
i       if {{}} {
            {{}}
        }
f       for {{item}} in {{iter}} {
            {{}}
        }
r       return {{}}
```

- `{{}}` is a field, and `{{text}}` one with placeholder text. The whole
  template goes in at once, the cursor in its first field; Tab goes to the
  next, Shift+Tab back, and past the last, to the template's end. Going to
  a field selects what's in it, so typing replaces a placeholder. Esc, or
  moving out of the template, ends it. A field at the very end, last, is
  just where the cursor goes. A template put in another's field is still
  in that field when Tab goes past its last, and the next Tab goes on;
  Tab from a blank line at the end of a field with text before it (the
  line after a Python block) takes the line out.
- Each line is as many steps in (`%indent_step` columns, tabs counting to
  the next multiple of 8) as it's indented past the first line's text; the
  template starts from the line's indentation: where its text starts if
  there's text before the cursor or after it (the cursor going there),
  else where Tab would go, or the cursor if further (with
  `%blocks_by_indentation`, the cursor's column). Text after the
  cursor goes on the line after a template of lines, at its indentation,
  or, where the last line is a field alone (Python's), after that field.
- After text, a space goes first, except after a space or an opening
  bracket, or before what carries on (`:` `;` `,` `.` and closing
  brackets), or a template that starts with a space of its own (`\40:=`).
- A field alone on its line is the body: lines selected when `\` is typed
  go there, a step in, and part of a line in the first field; a
  selection over more than one line, whole or not, is taken as whole
  lines. A template
  with no body over one whole line takes its text in the first field;
  over several, it's refused. A comment over lines comments each, as
  `toggle_comment` does; over part of a line it goes around it, as the
  first `%block_comment` (or a `%comment_with` with a closing), or if the
  language has neither, comments the line.
- A field the cursor has just come to, selected or empty, is a block
  (an empty one drawn as a space selected): Delete or Backspace takes it
  out, what's in it and the field, leaving what's around it, so the
  cursor is where something else can go (`if  {`), and Tab goes past it. Once it's typed in, they
  delete characters as ever.
- `\`c is the character c as it is (not upper-cased by `w^`): `\{`,
  `\\`; `\`ddd the character with that octal code. Spaces at a line's end
  are dropped, as editors drop them: `\40` for one.

Keys are written as in a bindings file: `\40` for Space, `\#` for `#`,
`\%` for `%`. Lines starting with `#` are comments.

By convention, in every language, entry `{` is a block and `/` a
comment. A template whose first line starts as the language's comments
do (`%comment`) is a comment: after text it goes at the line's end, at
the comment column (`%comment_column`, or a space past it); on a blank
line at the indent, as any template; before a line's text, on a line of
its own above it.
