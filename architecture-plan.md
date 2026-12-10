# Zilch redevelopment: architecture and implementation plan

Status: **M4 done**; M5 in progress (mouse, Markdown preview, syntax highlighting with a Markdown engine and a rules engine for the other languages, wrapping, line numbers, and bindings files in Markdown that are their own help, done; modes per buffer, readonly mode, pasting through the bindings and mouse events as keys done; selection in progress, with selecting by keys and the mouse done). The original on the `window-last` branch is the authority on behaviour: the Ratfor source, and the user documentation (`ZILCH.DOC`, the help text `ZHELP`, and the release notes `WOOD/NEW.DOC` and `WOOD/ZREL.DOC`). See `initial-assessment.md` for the analysis of the original. Citations such as `KEY1.BND:80` refer to files on `window-last`.

## 1. Goals and decisions so far

| Topic | Decision |
|---|---|
| Language | Rust (latest stable via `rustup`) |
| Structure | One UI-free **core** library, with separate front ends |
| Front ends | **Terminal first**; web later (core compiled to WebAssembly + thin TypeScript UI) |
| Key bindings | Keep `.BND` files, loaded at start-up (no compile step). Commands are built into Rust; files bind keys to commands and define macros. Scripting may come later. |
| Text | Unicode (UTF-8) throughout |
| Legacy 8-bit files | Must round-trip byte-for-byte. Windows-1252 by default, Latin-1 as the alternative; other 8-bit encodings (CP437, DEC MCS) only if a file needs them |
| ASCII fast path | Only if measurement shows a real gain |
| Undo / redo | In the first version. **`^Z` undo, `^Y` redo** in every mode (also Ctrl-Shift-Z where the terminal can report it) |
| "Get out now" | Moves from `^Z` to **`^Q`**: leaves insert/overstrike mode without popping mappings; in control mode, writes all modified files and exits (section 8) |
| Esc and `` ` `` | Both enter and leave insert and overstrike modes, as in the original (`ZILCH.DOC` 2.1-2.2; `WOOD/NEW.DOC` item 19.7). In insert mode and prompts, `` \` `` types a literal backtick. |
| Checkpoints | Next to the file, named **`.~FILENAME`** (`notes.txt` → `.~notes.txt`). **Timer-based**: a buffer changed since its last checkpoint is checkpointed once the interval (default 30 s) has passed, at the next short pause in typing. Also written in emergencies (crash, hang-up, termination). Deleted after a successful save; read back with `--recover`. `!` checkpoints now; `n!` sets the interval in seconds. |
| Hang-up / terminal loss | **Write checkpoints and save the session**, then exit, as the release notes describe (`WOOD/ZREL.DOC` item 6). (The code in `KEY1.BND:38` also wrote every modified file under its real name.) |
| Cross-lines | **On by default** (deleting and word movement cross line boundaries); `--no-cross-lines` turns it off |
| Insert-mode screen behaviour | **Kept as in the original** for now: while inserting, the rest of the line is shown on the row below, starting at the cursor's column, so a blank row opens under the cursor (`INSERT.RAT:9-48`, the behaviour on terminals that could insert lines). The original did this by changing the text; here only the screen changes, so undo, saving and checkpoints never see it. |
| Kill and Save buffers | **As in the original** for now: each kill replaces `kill`, each `s`/`^E` replaces `Save` (section 3.10). Accumulating kills is on the later-review list. |
| `^C`, `^X`, `^V` | **Terminal:** original meanings kept (`^C` interrupt, `^V` exdent, `^X` unused); an optional `cua` bindings set binds `^C`/`^X`/`^V` to copy/cut/paste (`s`/`^E`/`^A`), with interrupt on `^G`. **Web:** `^C`/`^X`/`^V` by default, as browsers expect. |
| System clipboard | `s` and `^E` also copy to the system clipboard; pasting from the system clipboard inserts at the cursor (section 3.10) |
| Search | As in the original: case-insensitive, literal, no wrap-around. Regular expressions later. |
| Arrow and page keys | As in the original: arrows move like `h j k l` (in overstrike, Up and Down keep the column); Page Up and Page Down are the VT keyboard's Prev Screen and Next Screen (`wty`, `wtn`), which always move a whole screen. **New:** Home and End go to the start and end of the line. |
| Other VT keys | **F1-F4** act as the VT keyboard's PF1-PF4 (PC terminals send the same codes): search again backward, search again forward, delete previous word, delete next word. **Insert** is Insert Here: enter insert mode, and switch between insert and overstrike. **Delete** is Remove: delete the next character. Not carried over: the numeric keypad (most laptops lack one), F11-F13 (terminals often take F11), and the Help key (`?` remains). |
| Licence | New code dual-licensed **MIT OR Apache-2.0** (Rust convention). The original source on the `window-*` branches keeps its Apache 2.0 licence. |
| Syntax highlighting | Behind a `Highlighter` interface so engines can be tried and swapped (section 3.8): a Markdown engine now, then one driven by the mapping files, then perhaps tree-sitter to compare; LSP after that |
| File versioning | Later |

## 2. Repository layout

```
Cargo.toml                 workspace
crates/
  zilch-core/              library: no terminal, DOM or OS dependencies
  zilch-term/              binary `zilch`: terminal front end (crossterm)
  zilch-web/               later: wasm-bindgen wrapper + TypeScript UI
bindings/
  og-zilch.md              the original's keys, and their help (built in)
  reference.md             every command that can be bound (built in)
  README.md                writing a bindings file
docs/                      behaviour notes per command, with Ratfor references
LICENSE-MIT, LICENSE-APACHE
```

## 3. Core architecture

### 3.1 Event-driven, never blocking

The original reads keys inside commands (for example, a prompt loops until Return). A web front end can't block, so the core is a state machine that only reacts to events:

```rust
editor.handle_key(key)            // a key, in canonical form (section 3.7)
editor.handle_paste(text)         // bracketed paste: the <Paste> key, its text for its command
editor.handle_text(text)          // text committed by an input method: typed, not pasted
editor.handle_resize(w, h)        // screen size; layout and scrolling depend on it
editor.handle_response(response)  // the result of an earlier request (section 3.9)
editor.handle_tick(now_ms)        // a timer the editor asked for has come due
editor.render() -> Frame          // pure: styled rows + cursor; easy to snapshot-test
editor.take_requests()            // -> file reads/writes, wildcard expansion, clipboard, shell, exit, bell
editor.next_wakeup()              // -> when to call handle_tick next, if at all
```

- **Waiting states are data, not callbacks.** A prompt ("Save file [y]?", a file name, a search string) or an outstanding file read is stored as an enum describing what to do next, holding only IDs (buffer, window), which are re-checked when it resumes. Data can be compared in tests, saved in sessions and cancelled when its buffer is killed. Multi-step commands (exit → a save prompt per modified buffer → a failed write → another prompt) are a resumable `Task` enum stepped by events.
- **Input waits while a request is outstanding.** Typed keys and queued macro keys are held until the response arrives, so a macro can't run ahead of a file read on the web. The terminal front end uses the same queue, so this path is exercised from M0.
- **An undo group belongs to the command**, and stays open while the command waits for a response.
- **Macros and repeat counts** feed keys back through the same queue (the old push-back buffer). Because prompts are states, macros that answer prompts work naturally.
- **Errors stop everything pending**, as in the original: the repeat count, the rest of a running macro and any type-ahead (`KEY1.BND:69-71`, `MESSAGE.RAT:102-116`). "Repeat a macro until the search fails" depends on this. Errors ring the bell.
- **Interrupt:** a key (originally `^C`, `IOBUFFER.RAT:82-104`) stops repeats and macros. Long repeats run in slices so the interrupt key is seen between them.
- **Type-ahead before redrawing,** as in the original, whose `sc_update` returned while input was waiting (`UPDATE.RAT:120`): the terminal draws only when everything waiting (keys, pastes, mouse events) has been handled, and macros and repeats aren't drawn between their slices. So a burst, such as dragging past a window's edge, can't leave the screen, and the timer-driven scrolling, behind the input.
- **No OS access and no clock in the core.** Time is passed in as milliseconds. `clippy.toml` forbids `Instant`, `SystemTime`, `std::fs`, `std::process`, `std::thread` and `std::env` in `zilch-core`, as these compile for WebAssembly but fail or panic when run there.
- **Paths are opaque values** supplied by the front end, which also works out `.~FILE` names and expands wildcards, so Unix, Windows and web path rules stay out of the core.

### 3.2 Modules

| Module | Responsibility | Original |
|---|---|---|
| `text` | Rope storage (`ropey` 1.6; the only module that touches it), line lookup, grapheme and display-width helpers | `TEXT`, gap buffer |
| `encoding` | Detect, decode and encode: UTF-8 (with BOM preserved), Windows-1252, Latin-1; line endings | — |
| `buffer` | Name, path, text, encoding, line-ending style, positions (marks and window cursors), language mode, indent, case flag, undo history, save point | `BUFFER` |
| `edit` | **The single choke point for every change**: `Buffer::apply(change)` updates text, all positions, the undo log, modified state, and (later) highlighting and LSP | — |
| `undo` | Per-buffer log of edit groups; linear undo/redo | new |
| `window` | Buffer, height, IDs of its cursor and top-of-window positions; movement helpers (`find_bol`, `find_eol`, `goto_column`, hug column) | `WINDOW`, `EDFUNC` |
| `page` | A set of windows; page switching | `PAGE` |
| `keys` | Canonical key type (section 3.7) | — |
| `bindings` | `.BND` parser; per-mode key tables with multi-key prefixes; macros | `BIND`, `makebind` |
| `dispatch` | Mode, pending prefix, repeat count, input queue, undo grouping, error handling | `ky_edit` |
| `commands` | Registry of named commands (`next_character`, `goto_last_lines_of_file`, …). Each command owns its count rule. | `KEY1.BND` bodies, `EDFUNC`, `INSERT`, … |
| `prompt` | Prompt line editing and recall | `PROMPT`, `PROMPT.BND` |
| `search` | Search forward/reverse, query replace (CHANGE mode) | `SEARCH`, `CHANGE.BND` |
| `region` | Marks, the `kill` and `Save` buffers, saved location, clipboard | `REGION`, `MARK` |
| `mappings` | Language templates (section 3.11) | `MAPPINGS` |
| `screen` | Builds a `Frame`: window rows, mode lines, message/prompt line, semantic styles | `SCREEN` |
| `requests` | Requests to and responses from the front end | `FILEIO`, `DCL` |
| `checkpoint` | Timer-driven checkpoints and recovery | `CHECKP` |

### 3.3 Data model

- The whole editor has a **single owner** (`Editor`). Commands are plain functions that take `&mut Editor`.
- **Buffers, windows and pages live in tables and refer to each other by ID** (the `slotmap` library), never by pointers between objects. This is the original's numbered memory-pool design (`me_mem`), and it avoids the thing Rust makes hardest: objects that point back at each other. Generation-checked IDs make a stale ID harmless.
- **Every position lives in its buffer:** marks 1 and 2, the saved location, and each window's cursor and top-of-window. Windows hold the IDs of their positions. An edit therefore only needs the buffer it changes, and undo can restore cursors directly.

### 3.4 Text, Unicode and encodings

- **Storage:** each buffer's text is a rope: `ropey` 1.6 (stable, character-indexed), built with `default-features = false, features = ["simd"]` so that **only LF ends a line**. (Its default also counts lone `\r`, form feed and U+0085 as line breaks, which would break the mixed-line-ending rule below. `ropey` 2 is in beta and byte-indexed; keeping `ropey` inside the `text` module keeps a later move possible.)
- **Positions** are character indices, as in the original (dot, marks, top of window). They're converted only at boundaries: tree-sitter counts bytes, and language servers count UTF-16 units by default.
- **Characters are what users see:** cursor movement steps over whole grapheme clusters (accents, emoji, flags), using `unicode-segmentation`'s `GraphemeCursor` over the rope's chunks. A position left inside a cluster by an edit is snapped to the cluster's start when used. **Columns** use display width per cluster (`unicode-width`; CJK = 2, combining marks = 0), with tabs and control characters handled first.
- **Files** are detected on read:
  - Valid UTF-8 is read as UTF-8; a BOM is remembered and written back.
  - Anything else is treated as 8-bit, decoded as Windows-1252 by default. A command switches a buffer to Latin-1.
  - Uniform CRLF files are stored with LF and written back as CRLF. Files with **mixed** line endings keep their `\r` characters as text, so nothing changes on save.
  - Whether the file ended with a newline is remembered.
- **Encoding tables are our own**, not `encoding_rs` (which maps "Latin-1" to Windows-1252). Latin-1 needs no table (byte *n* = U+00*n*). Windows-1252 differs in 32 places (0x80–0x9F); its five undefined bytes decode to the same-numbered C1 characters so that they round-trip.
- **Saving an 8-bit file** containing characters its encoding can't represent: warn and offer to convert the file to UTF-8. Never change it silently.
- **Round-trip guarantee:** property tests check that `encode(decode(bytes)) == bytes` for every supported encoding.
- **Pasted text** has CRLF and lone CR converted to LF (terminals send pasted line breaks as CR).
- The encoding is shown on the mode line.

### 3.5 Undo and redo

- **Groups:** each top-level command is one group, including its repeat count (`5^D` undoes in one step). An insert-mode session is one group **per line**: Return starts a new group, so undo never discards more than the current line's typing. A macro run is one group.
- `^Z` pressed in insert mode closes the open group first, then undoes it.
- Each group records its edits (position, removed text, inserted text) plus positions before and after.
- **A log of edits, not snapshots.** Snapshots would be simpler with a rope, but the log records exactly what changed, which tree-sitter and language servers need to update incrementally, including after an undo.
- **Linear history:** a new edit after an undo discards the redo history. An undo tree can come later.
- **Save point:** undoing or redoing back to the last-saved state clears "modified".

### 3.6 Bindings files

A bindings file is Markdown, and is its own help (`md_bindings.rs`, `tests/md_bindings.rs`; for users, `bindings/README.md`).

- **Built-in sets**, compiled in: `default` (`bindings/default.md`), which Zilch starts with, and `og-zilch` (`bindings/og-zilch.md`: the original's keys, below, and help's text), which the test harness uses, as the tests type the original's keys. `og-zilch` is finished: it changes only to fix something that doesn't match the original, so new commands get keys in `default` alone. For now `default` is a copy of `og-zilch` with `^S` for `write_current_buffer` in control and insert modes in place of control mode's `^T`; it's to become a new default that won't use control, insert and overstrike modes (section 11).
- **Which set is used:** `--bindings NAME|FILE` (a built-in set by name, else a file); else `~/.config/zilch/zilch.md` if it exists; else `default`.
- **One file, complete:** no `%include`. To make your own, copy a built-in set and change it. That includes prompts, query replace and the calculator: there's no fallback to built-in keys (considered, and left out as more to explain than copying the sections). A file with no prompt keys is an error, as Zilch enters prompts by itself (even `exit` can ask); one that binds `query_replace_string` or `enter_calc_mode` without keys for that mode is too.
- **Placeholders:** `{{command keys…}}` binds the keys to the command, and help shows them in its place; `{{command keys…\|Label}}` shows the label instead, for keys that read badly (`\40-~ <NonASCII>` as "Any character"). One command per placeholder; several keys are separated by spaces (`\40` is the space key). `{{macro KEYS = KEYS TYPED}}` is a keyboard macro, whose row needs its own description.
- **Key notation, kept from the original:** `^X`, `\177`, `\40`, `\c` for `c` itself, letters matching either case unless escaped, ranges `a-z`, sequences (`wv`, `xdcl`). **New:** named keys such as `<Up>`, `<F1>`, and keys held with modifiers, `<S-Up>`, `<C-Left>`, `<A-x>`, `<C-S-z>` (section 3.7).
- **`%mode NAME|N`** lines set the key map for the placeholders after them, by name or by the original's number (`BIND.SYM:3-9`: 0 control, 1 insert, 2 overstrike, 3 prompt, 4 change, 6 calc, and 7–9 free for a user's own key maps; **new:** 5, the original's sequence editor, is `readonly`). **New:** a line can name several maps (`%mode control readonly`), binding the rows after it in each and showing them once in help; a key bound twice is checked map by map, and the error names the map. The first map named is the one new buffers start in (not prompt, change or calc, which Zilch enters by itself: an error); `og-zilch` starts with `%mode control`. They aren't shown in help. Nothing in a fenced code block is read, so a file can show examples.
- **Descriptions:** `bindings/reference.md` lists every bindable command once (every built-in command, `udk_N`, `udk_replace_N`, `mode_N`), `| \`command\` | description |` under headings, descriptions never naming keys, grouped by what the commands do rather than by mode (any command can be bound in any key map; only prompts, query replace and the calculator have commands of their own). It's compiled in. A row in a bindings file whose description cell is empty takes the command's description from it; a row of several commands, only one they share (`udk_1` to `udk_9`).
- **Help (`?`)** is the file loaded, laid out as a preview: first an "Errors" section if there are any (also listed at exit); then the file's text, keys as written and empty descriptions filled in; then "Unbound commands", every command the file doesn't bind, by name, with its description, under the reference's headings.
- **A key bound twice:** the later row wins, as in the original; the earlier row loses that key in help (and is left out if it has none left), and the clash is reported under Errors. So is a key that begins a longer binding, which can never be reached. Except for a key from a range: a later row can take it without an error (it drops out of the range), as the original's files bind every key to type itself and then give some their own jobs (`pr_self_insert \1-\177`, then `^M`). Unknown commands, modes, directives and key names (`<Escape>`) are errors too. A key written twice for the same command is shown once.
- **Every command is available by name**, including those the original left unbound (`self_insert`, `open_line`, `delete_next_character`, `kill_to_end_of_line`, `beginning_of_line`, `end_of_line`, `goto_end_of_file`, `message`, `increment_page`, `null_operation`, `delete_next_window`, …; `KEY1.BND:476-558`), so personalities such as Wood's `EMACS`, `EDT` and `TRY` sets can be rebuilt by hand. **Except the `in_` twins:** the original's `in_previous_character`, `in_next_character`, `in_previous_line`, `in_next_line`, `in_previous_word`, `in_next_word`, `in_newline` and `in_delete_previous_character` wrapped the plain commands in insert-display bookkeeping (`KEY1.BND:372-400`, `INSERT.RAT:89-101,149-173`); here the screen is drawn from the buffer each time, so they did the same as the plain ones and are gone: insert mode binds `previous_character` and the rest.
- **The original's `.BND` files don't load:** no Ratfor code bodies, `%include`, `macro_N`/`macro_x` with indented bodies, or `%keypad`, `%restart`, `%alternate_escape`.
- **Tests:** `reference.md` lists every command exactly once; each built-in set loads without errors; the README's example, added to `og-zilch`, works. `tests/fixtures/small.md` and `small-user.md` are a two-mode set and a user's changed copy of it. When `og-zilch.md` replaced `default.bnd`, a test compared the two key for key (1,378 bindings, macros by what they type).
- **Modes per buffer (new):** each buffer has its own key map, `Buffer::mode`, kept when it's left; prompts, query replace and the calculator stay global, and a buffer's map is taken up again after them. Moving to another window, or another buffer in the same window, by key or mouse, sends `<LeaveWindow>` in the map left (run in the window left, if it's still there showing that buffer) and then `<EnterWindow>` in the new buffer's map; unbound, they do nothing (`Editor::check_focus`, after each input and before the next). `og-zilch` binds `<LeaveWindow>` to `exit_insert_mode_without_popping_mappings` in insert mode and `exit_overstrike_mode` in overstrike mode, since the original's window commands were control-mode keys: a mouse click mustn't carry insert mode into another window.
- **Readonly mode (new):** map 5, for looking without changing. Help, previews and the buffer list start in it if the file has it, else in the start map; `exit_readonly_mode` refuses there. `enter_readonly_mode` puts a buffer in it, and `exit_readonly_mode` returns it to the start map. Its protection is its keys: it binds no editing commands and no `<Paste>`. `default` has a readonly section (moving, searching, marks and `save_text`, window and page movement, `exit` to leave views); `og-zilch` has none, so its views stay in control mode.
- **Pasting (new):** a paste from the system is the `<Paste>` key, its text kept for its command: `paste` (insert, as one undo step), `paste_over` (overstrike), `pr_paste` (prompts, without line breaks). Unbound, it says so. `og-zilch` binds it in insert and overstrike modes and at prompts, not in control mode, where typed text would be commands.
- **`og-zilch`** = the original standard set (`KEY1`, `KEY2`, `PROMPT`, `CHANGE`, `CALC`) with the deviations listed in section 8. Standard Zilch also loaded the VT keys from `WOOD/VT.BND` through `WOOD/ZBIND.BND`; the release notes say they were "merged with the default keys" (`WOOD/ZREL.DOC` item 8). Its `^C` escape handling isn't needed.

### 3.7 Keys: one canonical form

Bindings must mean the same thing in every front end, so front ends convert keys to Zilch's form before the core sees them:

- **Control-key equivalences are kept**, as Zilch relies on them: Tab = `^I`, Enter = `^M`, Esc = `^[`, Backspace = Rubout (`\177`). Terminals already send these codes; browsers and terminals using the kitty keyboard protocol report them as distinct keys, so those front ends fold them back.
- **Alt+key is a key of its own** (`<A-x>`; **new**: it was Esc followed by the key, as the original saw it, which only made Alt+X do "Esc, then `x`" in `og-zilch`, which binds no Esc sequences). Typing Esc and then a key very quickly can still look like Alt+key, as in every terminal editor. Ctrl+Alt+key is *not* a modifier key: on Windows, AltGr characters (such as `@` on a German keyboard) arrive as Ctrl+Alt.
- **Named keys** (arrows, function keys) stay named.
- **Modifiers with named keys** (new): Shift, Ctrl and Alt with arrows, Home, End, Page Up and Down, Insert, Delete and function keys are `Key::Mod` (`<S-Up>`, `<C-S-Left>`); most terminals report them (`ESC [1;2A`). With characters: Alt (`<A-x>`), and Ctrl+Shift with a letter (`<C-S-z>`) only where the front end can tell it from Ctrl+letter; Ctrl alone is the control character and Shift alone the other case. Event keys (`<Paste>`) take no modifiers.

### 3.8 Screen model (as in the original, except where noted)

- Windows are stacked vertically. Each has its text rows plus a **mode line** (reverse video in the original; **new:** on a dark grey, colour 238 of the 256 (#444444) where the terminal says it has them by `TERM` or `COLORTERM`, else the theme's grey, since a terminal without them ignores or misreads the code) showing the buffer name, prefixed `<I> ` in insert mode and `<O> ` in overstrike (`KEY1.BND:362-366`). **New:** the encoding and a modified flag. (The original showed "modified" only in the buffer list and `%` status.)
- The bottom row is the **message / prompt line**.
- **Long lines** (`rows.rs`): in the original, truncated, with `$` in the last column and the cursor clamped to it. **New:** a buffer either wraps or doesn't, as its language's `%wrap` says (Markdown and text wrap), toggled with `wu` and kept in the session. A wrapped line goes on over more rows, broken after the last space that fits (else where the row is full), the later rows starting under its indentation and anything `%wrap_indent` matches after it (a list marker, `>`), unless that's more than half the row. In a buffer that doesn't wrap, lines are cut off with `$` as before, but the current window's cursor line slides sideways, half a row at a time, when the cursor would leave it, with a `$` at its left edge too; tab stops keep to the line's own columns. Both `$` markers are a dark `$` on a soft yellow (colour 186 of the 256, else the theme's dark yellow), unlike any syntax colour. The slide is kept with the window and changes only when the cursor leaves what's shown, so moving or clicking within the line never moves it; moving to another long line keeps it if the cursor is shown there. A wide character that would cross the `$` column is replaced by padding. Moving up and down (`j k i u`), scrolling and paging go by rows, so they step through a wrapped line; a window's top can be any row, so a line taller than the window can be scrolled through. Each line's rows are worked out once per change and kept (a 129 KB line, `testfiles/long-line.txt`: under 1 ms a key to move, about 7 ms to type). Previews never wrap: they're laid out to the width already, and a table too wide is better cut off than broken.
- **Line numbers** (new, `wk`, on to start with and kept in the session): a column at the left of each window, at least three digits and a space, dim; only a line's first row shows its number. Previews, help and the buffer list have none.
- **Control characters** display as `^X`; DEL as `\177` (`SCREEN.RAT:153-173`). **New:** other characters that can't be shown safely (C1 controls U+0080–U+009F, bidi overrides, a mid-file U+FEFF, unassigned code points) display as an escape such as `<U+0085>`. Raw C1 characters are never sent to the terminal, because some terminals treat U+009B as the start of a control sequence.
- **Tabs** stop every 8 columns.
- **Scrolling:** `j k u i ^J ^K` scroll one line when the cursor would leave the window (`EDFUNC.RAT:51-127`); `g b y n t e` place the text explicitly (`EDFUNC.RAT:129-291`); any other jump off screen recentres the window, placing the cursor line `(height-1)/2` rows from the top (`SCREEN.RAT:128-137`). Scroll adjustment happens at the end of each event.
- **Insert-mode display** as in the original (section 1).
- **Prompts** use the message line, with the cursor on it.
- A `Frame` is rows of styled spans plus a cursor position.
- **Styles describe meaning, not colour:** "mode line", "message", "selected", and `Kind(k)` for text of a kind. Each front end maps them to what its display supports (16, 256 or 24-bit colour in a terminal; CSS on the web), so themes live in the front ends. The terminal's table uses the theme's own 16 colours, so it follows the theme, until colour themes (section 10) replace it.
- **Kinds** (`screen::Kind`) are one vocabulary for everything that styles text: keyword, type, function, comment, string, number, constant, operator and punctuation for code; heading, emphasis, strong, code, link, quote and markup for documents. Every highlighting engine reports these same kinds, so engines can be swapped without changing drawing or themes. Drawing asks `Editor::kinds_in` for the kinds of the visible text, from one of two sources: styles stored with a buffer (`Buffer::styles`, sorted ranges, cleared by any edit), for text Zilch makes (previews, help, the buffer list); else the buffer's highlighter.
- **Syntax highlighting** (new; `highlight.rs`) goes through one interface so engines can be tried and swapped. An `Engine` gives the kinds of a whole text; previews use that for fenced code blocks, in the language the fence names (by name or extension). A `Highlighter` is an engine at work on one buffer: `Buffer::apply_edit` tells it of every edit (with the text removed or added, as tree-sitter would need), `set_text` of a replaced text, and drawing asks it for the kinds of the visible range. By default (`Whole`) it runs the engine over the whole text again when next asked after an edit; an engine can supply its own incremental highlighter instead. It sits in a `RefCell` in the buffer, since drawing only reads the editor. A language chooses its engine with `%highlighter NAME` in its mapping file. Engines: **`markdown`**, which shares one `pulldown-cmark` parse with the preview: a preview gets the parse from its source's highlighter (`Highlighter::markdown`), which takes its kinds from the same parse, so a change is parsed once for both; the highlighter keeps only the kinds, not the parse, so memory between changes stays small (opening a preview, or a resize with one open, parses again); the markup (`#`, `**`, backticks, brackets and link targets, bullets, `>`, fences, table bars) is the `markup` kind, drawn dim, and the text inside takes the kind of what it's in, the innermost winning (about 1.3 ms for a 47 KB file after each edit). **`rules`** (`rules.rs`), for the other languages: mapping-file settings list keywords, types, constants and built-in functions, comment and string delimiters (multi-line, raw, nested), and `%match KINDS REGEX` patterns (numbers, function names, attributes); `maps/README.md` describes them. The delimiters and patterns become one regular expression, matched left to right within a line; listed words keep their kind inside a pattern's match. Only a multi-line comment or string carries on to the next line, so its highlighter keeps the state at the start of each line: an edit drops the states after its line, and drawing works out only what's on the screen (about 0.15 ms for a screenful after an edit in a 62 KB Rust file). Embedded languages in the source window (a code block's own language) are for later. One test file (`tests/highlight.rs`) checks every engine against samples annotated with the kind of each character.
- **Previews** (new; `markdown.rs`, `preview.rs`): `xp` opens a read-only window below the current one showing its buffer laid out for reading, for languages whose mapping file says `%preview markdown`; `xp` again (in either window) closes it. The layout (`markdown::layout`, using `pulldown-cmark`) wraps paragraphs to the screen width less one, takes the markup away and keeps its meaning as kinds, gives lists bullets or numbers, block quotes a bar, code blocks an indent, H1 and H2 a rule, and lines tables up. Each character of a preview knows the source character it came from, so: the preview is laid out again after any edit to its source or a change of width, keeping its windows at the same places in the source; while the cursor is in the source, the preview's cursor follows it (scrolling when it leaves the window); and Return (or a double-click) in a preview goes to the same place in the source, in a window showing it, else in the preview's window. Each source has its own preview buffer (`NAME preview`), so any number can be open. Edits to a preview are refused ("NAME preview can't be changed."). A session keeps a preview window as `"preview": FILE`, and rebuilds it. **Help** is a preview too, of the bindings file loaded (section 3.6): its key lists are tables with an empty header row, which the layout shows as plain columns (tables with a header get bars and a rule), and a table too wide for the window narrows its widest columns, down to their longest words, and wraps their cells; if even that can't fit, its widest columns narrow further, breaking words, but not below ten columns; past that, the table is left whole and cut off at the edge. So help fits any width, is read-only, and keeps its place between visits; Return leaves it as before. Keys are shown as the file writes them, `or` between them, and runs that count up in their last key as a range (`0`–`9`). `zilch --help` prints the built-in bindings' help. **The buffer list** (`wl`) is a preview too, of a Markdown table made afresh each time: Name, Language, Size, Pages and File, files first. As in the original, an `M` column marks changed buffers and a `*` after this page's number marks the current window's buffer, whose name is also in bold; Pages lists every page showing the buffer, not only the first; a line under the table explains these and gives the current page. Names and paths are escaped, so no character in them is taken as Markdown; long paths wrap in the File column. Return leaves it, as in the original, without picking a buffer. (The original's `INTERFACE.RAT` ran a formatter over a buffer into another buffer, once, as editable text.)
- **Mouse** (new; the original's terminals had none): the front end reports the buttons (press, drag, release), the wheel and the modifiers held, by row and column, and the core, which knows the layout, maps them to a window and text position, following the same row layout as drawing (including the insert-mode split line). Each is an event key that the bindings bind (`mouse.rs`): `<Click>`, `<DoubleClick>`, `<TripleClick>` (presses in the same place within 0.5 s), `<MiddleClick>`, `<RightClick>`, `<Drag>` (each cell the pointer reaches with the left button held after a press, and again every 50 ms while it's held after a drag across text, through `Editor::next_wakeup`, so dragging past an edge keeps scrolling without moving; a release somewhere new is a last drag; a terminal may not report letting go beyond its edge, so the next move with no button held ends the drag as a release where it last was), `<Release>` (the button let go after a press), `<WheelUp>`, `<WheelDown>`, on text, or after `ModeLine` or `MessageLine` (`<ModeLineDrag>`), with `S-`, `C-`, `A-` if held. They're looked up in the current mode, without the message for an unbound key, so a map that doesn't bind them ignores the mouse; where it happened is kept in `Editor::pointer` for the command bound, and the loader reports such a command bound to an ordinary key. Commands: `move_to_pointer` (the window becomes current, the cursor moves there), `drag_to_pointer` (the cursor to the pointer, the text from the press highlighted, `Style::Selected`, while the button is down; with the pointer on the window's top or bottom row, or beyond it, it scrolls that way at a steady pace by the clock, a line every 100 ms on the edge row, 66 ms one row beyond, 33 ms further, so the top window can scroll up too; never from the screen's last row, where terminals report a pointer below the screen and may not report letting go there, so the scrolling wouldn't stop: the bottom window scrolls from its last row and its mode line), `mark_dragged_text` (on `<Release>`: marks 1 and 2 to the text dragged across, "Marks 1 and 2 set."), `move_mode_line` (keeping each window at least its `w#` size), `scroll_up_at_pointer`/`scroll_down_at_pointer` (3 lines, keeping that window's cursor in it, without making it current). `og-zilch` and `default` bind them in control, insert and overstrike modes (and readonly in `default`) to do what the mouse did before it was bound: click, drag, mode-line drag and the wheel. A double-click in the buffer list or help was Return; it does nothing for now, until it's decided what it does in the buffer list. Ignored at prompts, in the calculator and while macros run. The terminal captures the mouse unless `--no-mouse` is given; Shift and drag then uses the terminal's own selection in most terminals.

### 3.9 Requests to the front end

All access to the outside world is a **request** that the front end carries out and answers later with a response event. The terminal front end answers at once; the web front end answers when the browser's promise resolves.

- **Files:** read; write; wildcard expansion; metadata. All saving goes through one routine, so checkpoints and versioning plug in there. Write requests carry the encoded bytes for now. Later they can carry a cheap copy of the rope instead, so a front end can encode and write large files on a background thread without stalling typing.
- **Safe saving:**
  - Normally write a temporary file in the same folder, then rename it over the original, keeping its permissions.
  - Follow symlinks and write to the real file, so the link survives.
  - Write in place instead (once a checkpoint exists) when the file has other hard links, belongs to another user, or the folder isn't writable.
  - Checkpoints get the original file's permissions, and fall back to a private folder when the file's folder is read-only.
- **Clipboard:** set and get the system clipboard (section 3.10).
- **Timers:** the core reports its next wake-up time (`next_wakeup`), used for checkpoints. The terminal front end waits for input with a timeout until then; the web front end uses `setTimeout`.
- **Shell:** `x$` asks "$ " and runs the command in `sh -c` (`cmd /C` on Windows) with no input, while editing goes on, as the original did when it could (`DCL.RAT:54-114`). Output and errors are appended to the "Session log" buffer as they arrive, after a `$ command` line that goes to the top of the log's window; a window whose cursor is at the end of the log follows it. The log stays unmodified. One command at a time; `^C` stops it and everything it started (its process group). `$` hands the terminal to `$SHELL` until it exits. The original's keys, `xdcl` and `dcl`, still work. An empty answer to "$ " starts `$SHELL -i` with its output and errors piped through Zilch, which shows them and keeps a copy; when the shell exits, the copy, without terminal escape sequences, goes to the Session log with the cursor (`DCL.RAT:84-107`). Not available on the web, where it reports "not supported".
- **Calculator (`xc`):** the original's RPN calculator (`CALC.BND`, `WOOD/NEW.DOC:352-372`): registers X, Y, Z and T and a memory, kept until Zilch exits; `Calc>* X` on the message line, the `*` when the memory isn't 0. Keys: digits and `.`, Return (enter), `+ - * /`, `~` (change sign), `i` (1/X), `s` and `m` (store and recall), `w` (swap X and Y), `r` (roll down), `c` (clear); `^Q`, `` ` `` or Esc to leave. Dividing by (nearly) 0 shows "Error - clear" until `c`.
- **Macro files:** `xw` writes all ten keyboard macros to a file and `xg` reads them back (`KEY1.BND:257-286`), as JSON in the session's notation; Return means the default file, `~/.config/zilch/macros.json` (`--macros FILE`), and a file named becomes the default. The default is read at start-up unless a session is restored, as the session has its own. `--init FILE` runs keys at start-up, written as in a bindings file (the original's `/INITIALIZE`, `EDIT.RAT:371-388`).
- **Exit and bell.**

### 3.10 Regions, kill and Save buffers, clipboard

As in the original (`REGION.RAT`, `MARK.RAT`, `EDFUNC.RAT:337-380`):

- **`kill`** and **`Save`** are ordinary named buffers that can be opened in a window (`wx`/`wb`).
- **Control `^U`** deletes from the cursor through the end of the line into `kill`; **insert `^U`** deletes back to the start of the line. Each kill **replaces** `kill` (so `5^U` leaves only the last line in `kill`). **`^R`** inserts `kill`: after the cursor in control mode, before it in insert mode.
- **Marks** 1 and 2 (`,` `.` and `<` `>`) bound the region. **`s`** copies it to `Save`, **`^E`** cuts it to `Save`, **`^D`** deletes it without saving; `^D` and `^E` clear the marks. **`^A`** inserts `Save` and sets the marks around it. **`^P`** writes the region to a file or printer.
- **Saved location:** `=` saves the cursor and top of window, `*` exchanges, `^` returns (`MARK.RAT:94-122`).
- **Case:** `x^` forces the region to lower case (upper case in upper-case buffers); `w^` switches upper-case typing on and off.
- **New: system clipboard.**
  - `s` and `^E` also copy the region to the system clipboard. The terminal front end uses the OSC 52 escape sequence, which most modern terminals support (some only after the user allows it); the web front end uses the browser's clipboard API.
  - Pasting from the system clipboard (the terminal's or browser's paste key) inserts at the cursor via `handle_paste`.
  - Terminals rarely let programs *read* the clipboard, so in the terminal, text comes in only through paste. On the web, `^A` could insert the clipboard when it's newer than `Save`; to be decided with the web front end.

### 3.10a Selection (new; for the new `default`)

Separate from the marks and `Save`, which `og-zilch` keeps (`selection.rs`). Decisions are in open question 2.

- **A window's selection** is an anchor, where it began, and a head, where it was last extended, both positions in the buffer that follow edits. The head isn't the cursor: scrolling keeps the cursor in the window, which would otherwise change the selection. It's highlighted (`Style::Selected`, as a drag is). A window shown another buffer, or closed, loses it.
- **Selecting by keys:** `select_` before a movement command's name (`select_next_line`) is a command of its own, for any command in `commands::MOVEMENTS`. It moves the cursor to the head (if there's a selection) or starts one at the cursor, moves, and takes the head along, through every repeat of a count. The help describes it as the movement's description plus "Extends the selection."; the reference has one row for the pattern. `default.md` binds Shift with the movement keys (`<S-Right>`, `<C-S-Left>`, `<S-Home>`, `<S-PageDown>`, `<C-S-End>`).
- **Built in:** after a key's or an event's command, the selection in the current window ends unless the command keeps it (`selection::keeps_selection`: scrolling, windows, modes, writing files, the help, prompts, the calculator). Left and Right (`previous_character`, `next_character`) with a selection go to its start or end instead of moving. `end_selection` ends it.
- **Selecting with the mouse:** `select_to_pointer` extends the selection to the pointer, starting one at the cursor if there's none; `default.md` binds it to `<Drag>` (the press's `<Click>` having put the cursor there; with the same edge scrolling as `drag_to_pointer`), `<S-Click>` and `<S-Drag>`. `select_word` (`<DoubleClick>`) takes the word as moving by words sees words (`word.rs`: the original's classes with `_` as a letter, so `foo_bar` whole), a run of spaces, or one other character; past a line's end, the word before it. `select_line` (`<TripleClick>`) takes the line with its line break. Most terminals keep Shift with the mouse for their own selecting (the user's sends nothing), so Shift+click is for those that pass it and the web. `og-zilch`'s drag still sets marks 1 and 2.
- **Still to come:** copy and paste, replace-on-type and the commands that act on a selection (open question 2).

### 3.11 Language modes and templates (mappings)

Everything about a language is in its **mapping file**; Zilch's code knows no language (the original had 20-75 lines of rules for each in `MAPPINGS.RAT`, besides its map files of templates). The original's languages were Fortran, Ratfiv, Pascal, C and Text (RUNOFF); ours are **Rust, Go, C, C++, JavaScript, TypeScript, Python, Swift, Bash, Markdown** and plain text, in `maps/` (built in, as `og-zilch.md` is). A file in `~/.config/zilch/maps/` (`%APPDATA%\zilch\maps\`) with the same `%language` replaces one; others add languages. `maps/README.md` describes the format:

```
# Rust
%language       Rust
%extensions     rs
%indent_step    4
%indent_with    spaces
%comment        //|/\*|\*/|\*([ \t]|$)
%attached       #!?\[
%definition     ^[ \t]*(pub(\([^)\n]*\))?[ \t]+)?((default|async|const|unsafe|extern([ \t]+"[^"\n]*")?)[ \t]+)*(fn|struct|enum|union|trait|impl|mod)\b

i       ^Iif\40^[00\40{^M^E^[00^M^W}
```

- **Settings:** `%language`, `%extensions`, `%indent_step` (else the editor's 2), `%indent_with tabs|spaces` (the original always wrote tabs then spaces; Go uses tabs, the rest spaces), `%tab_stop` (the original: 9 for C and Fortran), `%comment_column` (41; 49 for Fortran and Ratfiv), and regular expressions: `%comment` and `%attached`, matched at a line's first non-blank character, and `%definition` and `%not_definition`, matched across the text. A setting's value is the rest of its line.
- **Templates:** insert-mode `\x` inserts entry `x`, in either case (`MAPPINGS.RAT:9-53`). The text is as typed in insert mode, with the original's codes: `^I` tabs to the tab stop (a space if already past it), `^M` is Return, `^P`text`^P` shows a prompt, and `^[`*xy* is a stop: *x* = `+`/`-` indents the line a step in or out (moving the tab stop), *y* = `+`/`-` then moves only the tab stop, `0` leaves it. New: `^E` and `^W` do what they do in insert mode, so a template can put a closing `}` back at the block's level. What follows a stop is held back, with the tab stop at that moment; **Esc in insert mode inserts the next held-back part** and leaves insert mode only when none are left (`MAPPINGS.RAT:80-149`, `INSERT.RAT:79-87`). Held-back parts nest. Insert-mode `^Q` (the original's `^Z`) leaves insert mode keeping them, for the next Esc in insert mode (`ZILCH.DOC:554-557`). `\` then Rubout cancels the template: it deletes what it inserted and what was typed since, and restores the tab stop, until Return, a cursor move or leaving insert mode ("Can't cancel mapping!", `MAPPINGS.RAT:234-252`). `\[` (block) and `\{` (to the comment column, then entry `{`) are ordinary entries `[` and `{`; with no entry, `\x` types `x`. Upper case (`w^`) converts template text, except a character after `\`.
- **`f` and `v`** (the original's rule, `MAPPINGS.RAT:331-527`): the line where a `%definition` match ends is a definition line, unless `%not_definition` matches it. From a definition line, go back over comment, `%attached` and blank lines to the line of code before; the first non-blank line after it is where `v` goes forward to and `f` back to, scrolled to the top of the window. So a procedure's comments, attributes, decorators and C return type, and a section comment before it, show with it. If there is none, the end or top of the file. No message. Markdown's definitions are headings; plain text's are paragraphs.
- **The language** comes from the file name's last extension, in any case (`MAPPINGS.RAT:151-190`); other files are plain text, which has no templates. `wm` asks "Language (Rust, Go, ...)? " and takes a name in any case ("Language is now Rust.", or "Unknown language: x"). Setting a language sets the tab stop to its first. A buffer's language is saved in the session (`EDIT.RAT:260-263`).
- The `regex` crate is in the core (pure Rust, so the WebAssembly build is unaffected); regular-expression search (section 10) can use it too.

### 3.12 Start-up, sessions and exit

- **File arguments:** files separated by commas open in windows on one page, each at least 4 lines; each word of the command line starts a new page; windows that don't fit move to new pages (`BUFFER.RAT:43-100`; the original had spaces and commas the other way round, `ZILCH.HLP:14-17`, but a shell expands `*` into words). Folders are skipped. With no files, the folder's session is restored (`EDIT.RAT:160-172`). Prompt recall starts with the file names from the command line and remembers 5 lines (`WOOD/NEW.DOC`, 17-Nov-1986). A file isn't read until its page is first shown (`WOOD/NEW.DOC`, 3-Dec-1986).
- **Exit** is **`^M`** in control mode (`KEY1.BND:80`): it asks "Save file [y]?" for the current buffer if modified, then "Modified files exist; exit [n]?" if others are (`EDIT.RAT:187-205`), and saves the session. Anything but `n` to the first prompt saves; anything but `y` to the second stays in Zilch (`ZILCH.DOC` 2.1). Modified buffers without file names (scratch buffers) don't count unless the current window shows one (`WOOD/NEW.DOC`, 29-Oct-1986). In the help page and buffer list, `^M` returns to the previous page instead.
- **Pages:** switching to a page that doesn't exist copies the current page's layout (`PAGE.RAT:8-30`). `+` and `-` step through pages numbered 0 and up; `#` goes to any number. Help and the buffer list are shown over the page until Return.
- **Sessions:** one per folder, `.USERNAME.zil` in the folder Zilch starts in, as the original's login command set `/SAVE` and `/RESTORE` to `'username'.zil` (`LOGIN.INP`). JSON: the pages and windows (file or buffer, size, minimum size, cursor and top line), each shown buffer's marks, saved location, case and indent, the search string, the keyboard macros (in bindings-file notation), the indent step and the checkpoint interval. Places are line and column, from 1. Files inside the session's folder are saved relative to it, so the folder can move. Saved on every exit, including a lost terminal or a crash, unless no window shows a file. `--session FILE` uses another file; `--no-session` turns sessions off.
- **Options** (section 4) include an initialisation keystroke file run at start-up (originally `/INITIALIZE`, `EDIT.RAT:371-388`), session save/restore files, word classes (originally `/WORD`; needs a Unicode default) and the default macro file.

## 4. Terminal front end (`zilch-term`)

- **crossterm:** raw mode, alternate screen, bracketed paste, resize events, input decoding. If testing over ssh or tmux shows Esc problems, replace the Unix input decoding with our own (with a 0.2 s wait after a lone Esc, the original's figure, `IOBUFFER.RAT:259-273`).
- **Keyboard enhancement** (the kitty protocol) is enabled where the terminal supports it (kitty, WezTerm, Ghostty, foot, Alacritty, recent iTerm2). It lets Ctrl-Shift-Z differ from Ctrl-Z and makes the Esc key unambiguous. The flags are removed again on exit and on panic. Elsewhere, `^Y` is the redo key.
- **Loop:** wait for an event or the next wake-up → `handle_*` → carry out requests and feed back responses → `render` → redraw only rows that changed.
- **Esc handling:** on Unix the Esc key sends the same byte that starts arrow-key and function-key sequences. `crossterm` separates them by what arrives together, which usually works. Known edge cases:
  - A slow remote link can split an arrow key's sequence, so the editor sees Esc then `[A`.
  - Two quick Esc presses can arrive as one.
  - tmux and screen hold back a lone Esc (tmux: 500 ms by default). Document `set -sg escape-time 10`.
  - (The original faced the same problem: `WOOD/VT.BND` used `%alternate_escape ^C` and a 0.2 s wait to keep terminal sequences apart from the Esc key.)
- **Windows:** `crossterm` reads key events from the console directly, so Esc is unambiguous there. Key-release events are discarded, or every key would arrive twice.
- **Character width:** after any non-ASCII text in a row, the cursor is moved explicitly rather than trusting the running column count, so a terminal that draws an emoji wider or narrower than expected can't misplace later text.
- **Panics:** the event loop catches panics, writes emergency checkpoints from the ropes, then restores the terminal.
- **Command line:** file names and wildcards (expanded by Zilch too, as in the original), plus options carried over where they still make sense: `--bindings`, `--recover`, `--cross-lines` / `--no-cross-lines` (on by default), `--indent N`, `--checkpoint-interval SECONDS`, `--init FILE`, `--macros FILE`, `--session FILE`, `--word-classes`, `--case`, `--help`.
- **Debug log** to a file, never to the screen.

## 5. Web front end (later, notes only)

- The core compiled to WebAssembly (`wasm-bindgen`), with a thin TypeScript layer for keyboard input, drawing, file access and the clipboard.
- **Keyboard:** a hidden, focused `<textarea>` receives keys, pastes and input-method text. Keys are converted to the canonical form.
- **Keys browsers reserve** (Ctrl-W, Ctrl-T, Ctrl-N; Ctrl-Q in Firefox) are rebound in the web's bindings set. In full-screen mode, the Keyboard Lock API can capture some of them, and is needed to stop Esc leaving full screen.
- **Drawing:** one monospace row element per screen row; only changed rows are updated.
- **Files:** the File System Access API (Chromium on desktop) or the browser's private file store; an installable app (PWA) for its own window and offline use.
- **Checkpoints:** WebAssembly aborts on panic, so the web version keeps checkpoints in IndexedDB, written on the timer.
- **Highlighting:** tree-sitter reportedly builds for WebAssembly with only `clang` needed. Plan one Rust highlighter, and try the grammar crates on WebAssembly early.

## 6. Testing

- **Unit tests** for text, encoding, positions, undo, keys and the bindings parser.
- **Scripted behaviour tests:** start with given text, feed a key sequence, check the resulting text, cursor and rendered frame (snapshot tests). Each command's tests cite the Ratfor routine they reproduce.
- **Property tests** for encoding round-trips and undo/redo (random edits, then undo everything, must give back the original).
- **Request/response tests:** a fake front end that answers requests immediately, later, or with errors.
- **CI** (GitHub Actions): `fmt`, `clippy` and tests on Linux, macOS and Windows; the core is also built for the browser target (`wasm32-unknown-unknown`), and all its tests are **run** as WebAssembly (`wasm32-wasip1` under `wasmtime`), not just built.

## 7. Risks and performance targets

| Risk | Plan |
|---|---|
| Terminals drawing some characters at a different width than calculated | Explicit cursor positioning after non-ASCII text (section 4) |
| Esc confused with terminal sequences | Kitty protocol where available; Alt folding; own input decoder if testing shows problems (section 4) |
| OS calls slipping into the core and failing on the web | `clippy` bans plus tests run under WebAssembly (sections 3.1, 6) |
| tree-sitter on the web | Early spike (section 5) |
| Large files | Rope storage; background writes; measure against the targets below |

**Performance targets**, measured from M0 onwards:

- Start-up under 50 ms for normal-sized files.
- Under 5 ms from keystroke to updated screen, including in a 100 MB file (once loaded).

## 8. Deviations from the original

| Key or behaviour | Original | New |
|---|---|---|
| `^Z` (all modes) | "Get out now": exit insert/overstrike mode without popping mappings; in control mode, write all modified files and exit | **Undo** |
| `^Y` (all modes) | The VMS interrupt key: redraw (`KEY1.BND:40`); in prompts, redraw then insert `^Y` | **Redo** |
| Ctrl-Shift-Z | (same as `^Z`) | Redo, where the terminal reports it |
| `^Q` (insert, overstrike) | unbound | **Get out now**: return to control mode without popping mappings (the old insert/overstrike `^Z`) |
| `^Q` (control mode) | unbound | **Write all modified files and exit** (the old control-mode `^Z`) |
| `^Z` in prompt, change and calc modes | Calc exits on `^Z`, `` ` `` and Esc (`CALC.BND:60,68,69`) | To be settled per mode in M1/M4: `^Q` replaces `^Z` wherever it meant "exit" |
| `n!` | Checkpoint every *n* commands | Checkpoint *n* seconds after a change (`!` and `1!` still checkpoint now) |
| Hang-up | Checkpoint, save the session, and write all modified files | Checkpoint and save the session |
| Words (moving by words, double-click) | Letters, then letters and digits; numbers; `)` (`SESSION.RAT:32`) | `_` counts as a letter, so an identifier (`foo_bar`, `_x`) is one word, as editors treat it; letters and digits are Unicode's |
| Undo within insert mode | — | One step per line typed; leaving insert mode doesn't end the step, the next control-mode command does |
| `s`, `^E` | Copy or cut to `Save` | Also copy to the system clipboard |
| Non-printing characters | `^X` or `\ooo` | `^X`, `\177`, or `<U+XXXX>` for anything else unsafe to display |
| Mode line | Buffer name | Buffer name, encoding, modified flag |
| `x#` | VMS-only | Dropped |
| Home, End | (not on VT keyboards) | Start and end of line |
| PF1-PF4 | VT keys | F1-F4. F3 and F4 are new commands (`delete_previous_word`, `delete_next_word`) rather than macros that set marks, so the marks are left alone |
| Insert Here, Remove | VT keys | Insert, Delete (as the originals: in control mode Delete deletes the next character and enters insert mode) |
| Page keys in insert mode | Prev Screen and Next Screen left insert mode | Page Up and Page Down stay in insert mode, as the arrows do |
| Characters beyond ASCII | 8-bit only | Typed as text in every mode that types text; bindings files name them all as `<NonASCII>` |
| Each buffer has its own mode | One mode; windows changed only from control mode | Modes per buffer, `<LeaveWindow>`/`<EnterWindow>` keys on moving between windows or buffers (the mouse can change windows from any mode); map 5 is `readonly`, not the sequence editor |
| Pasting from the system | None (a VMS terminal's paste was typed keys) | The `<Paste>` key, bound to `paste` (insert), `paste_over` (overstrike) or `pr_paste` (prompt); og-zilch doesn't bind it in control mode, as typed text there would be commands. A paste is one undo step |
| Numeric keypad, F11-F13, Help key | VT keys | Not carried over |
| `mode_3`, `mode_4`, `mode_6` | Switched control's routine to the prompt, change or calc key map with nothing running, so its keys ran whichever control commands shared their numbers (`MAKEBIND.RAT:59, 176`) | Refused: "Can't switch to mode N." Those modes are entered only by the commands that set them up. Other `mode_N` work as in the original, `mode_0` back to control mode included |
| `in_previous_character`, `in_next_character`, `in_previous_line`, `in_next_line`, `in_previous_word`, `in_next_word`, `in_newline`, `in_delete_previous_character` | Insert mode's own versions, which kept the insert display up to date around the plain command (`KEY1.BND:372-400`) | Gone: the plain commands, bound in insert mode, do the same, as the screen is drawn from the buffer each time. `delete_previous_character` now also keeps a template cancellable, as the insert version did |
| Buffer names | Lower-cased file name and extension | The file name as it is; buffer names still match ignoring case |
| Same file twice | File names compared ignoring case (VMS) | Paths compared exactly |
| Long lines | Truncated with `$` | Wrapped or slid sideways (`%wrap`, `wu`); line numbers (`wk`) |
| Spaces and commas on the command line | Spaces separate windows (squeezed down to one line each); commas and wildcard matches go on new pages | **Swapped**, because a shell expands `*` into words: commas separate windows, each at least 4 lines, and each word starts a page. Folders are skipped. "Opened N files on P pages." |
| A folder named in `wv`, `wc`, `wr`, `wi` | (VMS directories were files) | "NAME is a folder, not a file."; no buffer is made |
| Session file | `/SAVE=` and `/RESTORE=` binary files, `'username'.zil` by the site's login command | JSON in `.USERNAME.zil`, one switch (`--session`) for both, on by default |
| Calculator | VAX single precision; `^Z` leaves | Double precision, 12 digits shown; `^Q` leaves, as `^Z` is undo |
| `x$` and `$` (the original's `xdcl` and `dcl`, still bound) | One sleeping DCL subprocess kept between `dcl`s, with its directory and symbols; without a mailbox, `xdcl` waited | A new shell each time; `x$` always runs alongside editing; one command at a time, `^C` stops it; the exit status is reported when it isn't 0 |
| Empty answer to `x$` | An interactive DCL whose output went to a file, read into the Session log afterwards; the output wasn't shown meanwhile | Shown as well as kept. Programs see a pipe, not a terminal, so full-screen ones (`vim`, `less`) don't work there; `$` is for those. Typed commands aren't in the log (the terminal echoes them), but the prompts are |
| Macro files | Binary, `sys$login:zilch.macros` | JSON, `~/.config/zilch/macros.json` |
| Languages | Fortran, Ratfiv, Pascal, C, Text (RUNOFF); rules in code, templates only with `/RATMap=` and the like | Rust, Go, C, C++, JavaScript, TypeScript, Python, Swift, Bash, Markdown, plain text; everything in mapping files, built in and replaceable; a file with no known extension can be known by its first line (`%first_line`, for `#!` scripts) |
| Language from the file name | The first `.`, up to 4 characters | The last extension, any length |
| `wm` | "Mapping type (Pascal, Fortran, Ratfiv, C, Text)? "; "Mapping type is now x" | "Language (Rust, Go, ...)? "; "Language is now Rust." |
| Indenting comment lines (`^B ^V`, insert `^E ^W`) | Left alone, for Fortran's comments in column 1 | Indented like other lines |
| Template codes | `^I ^M ^P ^[`; a Return in a template ends the chance to cancel it | Also `^E` and `^W`; the template's own Returns don't |
| `f` `v` | The end of a procedure (`end`, `}` in column 1, `(**`, a blank line) | Definitions (`%definition`), by the same rule for where to stop |
| `%` | Mod, Size, Pos, Col, Page and the date and time | Also the line (`Line: 12/80`); no date and time (the clock is on screen elsewhere) |
| `?` | Reads the file named by `/Help=` | The bindings file loaded, which is Markdown and its own help, laid out to the screen's width and read-only, with its errors first and unbound commands last; also printed by `zilch --help` |
| Bindings files | `.BND` files compiled by `MAKEBIND` into the program, with Ratfor code bodies; loaded in layers (`%include`, the standard set under a user's) | Markdown, read at start-up, and their own help: one complete file (copy `og-zilch.md` to change it), keys in `{{command keys}}` placeholders, macros as `{{macro KEYS = KEYS}}`; a key bound twice is reported |
| An unbound key | The bell (`KEY1.BND:19-21`) | The bell and "KEYS isn't bound to anything.", as many terminals (browser ones especially) don't sound the bell; at a prompt and in the calculator, whose message line is in use, only the bell; in query replace it still ends the replace |
| Buffer list (`wl`) | Text in fixed columns: `M` for modified, the first page showing each buffer, `*` for the current window's | A table laid out to the width: the same `M` and `*`, every page showing each buffer, and the current window's buffer also in bold |
| Exit or `^T` on a buffer with no file | "Write to file: " | The same (M1 gave an error) |
| `^C` | Checked between commands by the VMS terminal driver | Read between slices of work, so it stops long repeats, macros and query replaces as before |
| Emergency checkpoints | On hang-up | Also when the terminal front end panics |
| Return in a preview | (no previews; `INTERFACE.RAT`'s output was ordinary text) | Goes to the same place in the source, as Return leaves the buffer list or help |

`^Q` keeps the original's consistent "get out now" meaning across modes, just on a new key. (Old terminals used `^Q` for flow control; raw mode turns that off. In a browser, Firefox on Linux and Windows quits on Ctrl-Q, so the web's bindings may need a different key.)

## 9. Milestones

| # | Scope |
|---|---|
| **M0** | Workspace and CI (including WebAssembly test runs); core skeleton with the event/request loop and input queue; canonical keys; bindings loader (without macros) and `default.bnd` (since replaced by `og-zilch.md`); the scripted key-sequence and frame-snapshot test harness; terminal front end shows a file with scrolling; encoding detection and round-trip; safe save (`^T`) and exit |
| **M1** | Control-mode movement (`h j k l`, `u i` hugging the column, `p o` words, `m t e`, `n y b g`, `^J ^K`, `r`); arrow, Home, End, page, Insert and Delete keys in every mode; insert mode (Esc and `` ` ``, Return, Rubout, `^H ^L ^J ^K ^T ^P ^F ^I ^U`, `^Q`, `\` for a literal character) with the original's insert-mode display; overstrike (`~`, Tab, Rubout, `^H ^L ^J ^K`); Space, Rubout and `^F` entering insert mode; repeat counts and per-command count rules; errors stopping repeats; **undo/redo**; prompts with editing keys and recall (`^B ^D ^F ^E ^H ^U ^G`, Rubout, `\` quoting); exit with the save prompts; `wa` and `^Q` |
| **M2** | Marks and regions (`, . < > s ^D ^E ^A ^P`); `kill` and `Save` (`^U`/`^R`, insert `^R`/`^A`); system clipboard; saved location (`= * ^`); search (`/ \`, and F1/F2 to search again) and query replace (`c`); indentation (`^I ^B ^V`, insert-mode `^E ^W ^D`); macros (`[ ]`, `^]`, space, user-definable keys, `^@`), interrupt; delete previous and next word (F3, F4); case commands; timer checkpoints for single buffers |
| **M3** | Multiple files and buffers, windows (`w` commands), buffer list, help (`?`), `--recover`, start-up file layout (spaces and commas), `< >` and `^F` |
| **M4** | Pages (`+ - #`), sessions (save/restore, restore on start-up); language modes and templates (Rust, Go, C, C++, JavaScript, TypeScript, Python, Markdown, plain text: mapping files, templates and procedure navigation `f v`, section 3.11); macro files (`xr xw xg`), initialisation file; shell commands; calculator; window status (`%`) |
| **M5+** | Mouse, Markdown preview (done); syntax highlighting, file versioning, LSP, web front end; possibly hypertext and sub-buffers |

## 10. For later review

Decisions taken "for now", and ideas deliberately deferred:

1. **Kill buffer accumulation.** Each kill currently replaces `kill`, so `5^U` or repeated `^U` keeps only the last line. Alternatives: a count keeps all its lines; or consecutive kills add up (as in Emacs and nano), with any other command starting afresh.
2. **Insert-mode screen behaviour** (the rest of the line shown on the row below while inserting): kept for now; revisit once the editor is in daily use.
3. **More 8-bit encodings** (CP437, DEC MCS), if a file needs them.
4. An EDT-style bindings set.
5. **Own Unix input decoder**, if Esc problems appear (section 4).
6. **Clipboard on the web:** whether `^A` inserts the system clipboard when it's newer than `Save`.
7. **Regular-expression search**, search wrap-around.
8. **Undo tree** instead of linear history.
9. **Private checkpoint folder** as an option.
10. **Session switches.** For now `--session FILE` sets both the file restored and the file saved, and `--no-session` turns both off; every exit saves, so a quick `zilch notes.txt` in a project replaces the project's session (as the original did). Alternatives: the original's separate `--save FILE` and `--restore FILE` (with `--no-save`, the one that matters); or saving only when the session was restored, so naming files is a quick edit.
11. **`x$` logging and `$`.** The interactive shell (empty answer) leaves out the commands typed, so the log shows prompts and output only; full-screen programs and password prompts don't work in it, and colours are lost. Ideas: run the shell in a pseudo-terminal Zilch reads (the commands' echo and colours too, and full-screen programs work, but needs a terminal emulator to turn the screen output into text, and differs on Windows); or record the commands from the shell's history. For `xdcl command`: input to commands (none now), several commands at once, keeping `cd` between commands as the original's subprocess kept its directory. Also: `$` and an empty `x$` run the shell on the terminal's normal screen, so what was done in it is still there after Zilch exits; the alternative is the alternate screen, cleared first, which leaves no trace but usually has no scrollback.
12. **Automatic indenting** (see item 17). For now, as in the original, Return never indents: Tab after it goes to the tab stop (the indent), which templates and `^E`/`^W`/`^D` keep up to date. Typing `{` or a line ending in `:` by hand doesn't move it. Proposal: keep the tab stop as the one current indent, and (1) let each language's rules move it too, in a step after a line ending in `{` (`:` in Python) and out when `}` starts a line; (2) make Return go to it by itself, a setting on by default in language modes and off in plain text. Markdown could also continue a list (`- ` on the next line).
13. **Colour themes.** For now the terminal uses the theme's own colours: text in its foreground and background, mode lines on its grey (ANSI colour 8, "bright black"), and mouse selections in reverse video. Proposal: named themes that set the colours for each screen `Style` (text, escapes, the `$` of a truncated line, mode lines, the current window's mode line, messages, selections, and later syntax highlighting), for example a dark green background with muted yellow text. Themes would be files like the bindings and mapping files: a few built in, more in `~/.config/zilch/themes/`, chosen with `--theme NAME` or a command, and kept in the session. Colours as 24-bit `#rrggbb`, falling back to the nearest of the 256-colour palette on terminals without true colour, or as palette numbers; the web front end would take the same files.
14. **Help in Markdown.** Done: help is the bindings file loaded, shown as a read-only preview laid out to the screen's width (section 3.8); `zilch --help` prints it at the terminal's width.
15. **Help from the bindings.** Done: bindings files are Markdown and their own help (section 3.6), so a file of one's own shows its own keys; `bindings/reference.md` describes every command, and fills in descriptions left empty.
16. **Wildcards and several files at the `wv` and `wc` prompts.** The original's "Visit file: " and "Change to file: " went through the same `multi_visit_file` as the command line (`KEY1.BND:198-204`, `BUFFER.RAT:65-98`), so an answer such as `*.rat`, or several names, opened them all: the first in a new window (`wv`) or the current one (`wc`), each further match on a new page, then back to the first page with "Some files windowed on succeeding pages."; "Bad file name encountered!" if nothing matched. For now the answer is one file name. Proposal: the same at both prompts, with the command line's rules (spaces start pages, commas share one); the front end expands the wildcards (a new request, since the core never sees the file system), so Unix, Windows and web rules stay out of the core.
17. **A tree-sitter engine.** For now highlighting is the `rules` engine (pattern matching within a line, from the mapping files) and `markdown`. Rules can't follow the grammar, so a few things come out wrong: Bash here-documents, JavaScript regex literals, code inside string interpolation (`${…}`, `\(…)`), and anything that depends on position (a type versus a value). tree-sitter builds an exact syntax tree and updates it as you edit, which the `Highlighter` interface already allows for (each edit comes with the text it removed or added). Its real value is beyond colour: it would let automatic indenting (item 12) know which block the cursor is in, let `f`/`v` go by real definitions, and allow selecting or folding a block, function or argument. Costs: each grammar is C code compiled in (a C compiler in the build, a bigger binary, awkward for the web build), grammars change between versions, and a grammar is code rather than mapping-file settings. Proposal: take it up together with item 12, as an optional Cargo feature for the terminal, chosen per language with `%highlighter tree-sitter`, with `rules` staying the default (and the web's), checked by the same samples in `tests/highlight.rs`. syntect (TextMate grammars, hundreds of languages, pure Rust possible) was considered: better at nesting than rules, but slower, large, and only colour; worth it only if many more languages are wanted.
18. **Releases with cargo-dist.** For now there are no release binaries: CI only tests (on Linux for a push; Linux, macOS and Windows with `gh workflow run ci.yml`), and locally Windows is only type-checked (`cargo check --target x86_64-pc-windows-gnu`, no linking). Proposal: `cargo-dist` generates a workflow that, when a version tag (`v0.5.0`) is pushed, builds release binaries on GitHub's runners (Windows x86_64, macOS ARM and Intel, Linux x86_64 and ARM64, static where it can), attaches them with checksums to a GitHub Release, and publishes installers that download the right one: a shell script for macOS and Linux and a PowerShell script for Windows (Homebrew optional). Nothing is compiled on the user's machine, which needs no Rust. Binaries are unsigned to start with: a Windows `.exe` downloaded in a browser gets SmartScreen's warning (the PowerShell installer's download isn't marked as from the web), and macOS Gatekeeper warns about an unsigned binary unless notarised (an Apple developer account). Decide the first version number (the crates are at 0.1.0). A hand-written `release.yml` is the simpler alternative; `cargo install` from crates.io would be a third, for Rust users.
19. **`mode_1` and `mode_2` beside `enter_insert_mode` and `enter_overstrike_mode`.** Both pairs switch to the same mode; `mode_N` also shows "Mode N" and is refused at a prompt or in the calculator. Proposal: keep the `enter_` names, which say what they do, and `mode_N` only for maps 0, 5 and 7–9.
20. **Pasting on Windows.** crossterm reads Windows input through the console API, which has no paste event: in Windows Terminal a paste arrives as typed keys, so in control or readonly mode the text runs as commands, and in insert mode each line break is a Return. Fixing it means reading the terminal's VT input (crossterm's, if it comes, or our own decoder, item 5). First, check that Zilch starts on an old Windows console, where crossterm reports `EnableBracketedPaste` as unsupported and start-up may fail on it.
21. **Page Up and Page Down keeping the column** in `default`. They go to the start of a line at the window's top (`page_up` is `beginning_of_window` then `previous_screen`, from `WOOD/VT.BND`); editors usually keep the cursor's column and its row on the screen. To decide after seeing what Zilch does with them.
22. **Single braces for placeholders** (`{select_next_word <C-S-Right>}` rather than `{{…}}`), easier to read and write. `{` would start a placeholder outside code spans, which the loader skips; a brace in prose is `\{` (Markdown's own escape) or in backticks, as the files already have them; the `{` and `}` keys are `\{` and `\}` (or octal). A stray brace in prose shows as an error in help. Touches the loader, every bindings file, the fixtures and tests, `bindings/README.md`, `CLAUDE.md` and this plan; switch outright, without the old form.
23. **A key for `select_all`** in `default`. Editors use Ctrl+A, which is `add_text_after_cursor` there until the editing map (map 7) drops the `Save` keys; until then it's unbound.
24. **Dragging after a double- or triple-click** extending by whole words or lines, keeping the first word or line selected whichever way it goes, as editors do. For now a drag after one extends from the selection's head a character at a time.
25. **Word classes** (`--word-classes`, the original's `/WORD="…"`, `EDIT.RAT:130-133`, `WOOD/NEW.DOC:189-216`: classes separated by commas, `\,` a literal comma, `\NNN` octal). Not built: `word.rs` has the original's default (`SESSION.RAT:32`) fixed, with Unicode letters and digits. One definition serves moving by words and double-click selecting. To decide with it: a Unicode default, whether `_` should stay in the default (added, section 8), and word characters per language in the mapping files, as editors widen words for some (`-` in CSS and Lisp, `font-size`; `$` in shell, PHP and JavaScript, `$var`; sometimes `@` and `#`). Numbers with dots (`3.14`, `1.5.3`) are one word in the original's classes, where editors stop at the `.`; kept.
26. **Moving by words compared with other editors.** `o`/`p` (and Ctrl+Left/Right, and selecting by words, which use the same commands) follow the original (`WORD.RAT`): forward stops at the end of a word, where some editors go to the next word's start; punctuation between words is skipped, though a double-click selects it; `)` is a word of its own; whether a word movement crosses lines is the `--cross-lines` option. Also double-click (`select_word`): it uses the same word classes but finds the word around a point rather than moving, so it selects punctuation and spaces that `o`/`p` skip, and the whole of a number or identifier wherever it's clicked. Whether, where and why double-click should work differently from `o`/`p`, and whether they should share one definition beyond the classes. To understand where they differ from editors and from each other, and why, and decide which differences to keep for `default` (`og-zilch` keeps the original's).

## 11. Open questions

1. **The new `default` bindings** (section 3.6): what it binds.
2. **Key maps for the new `default`** (after the bindings work). Settled so far: modes are per buffer, with `<LeaveWindow>`/`<EnterWindow>`; map 5 is `readonly`, used by views; pastes are the `<Paste>` key. Decided: the editing map is map 7, not special the way insert mode is (typing in place, a run of typing one undo step); `<R>` on the mode line for readonly; real Alt keys (`<A-x>`), no longer turned into Esc then the key (done, section 3.7), which costs `og-zilch` nothing as it binds no Esc sequences: for extra keys rather than essential ones, as macOS Option, browsers, AltGr and phone keyboards can keep Alt from Zilch. Also decided, to build next:
   - **Selection**, separate from the marks and `Save` (kept for `og-zilch`): an anchor and a head, per window, highlighted (section 3.10a); Shift with movement keys extends it (`<S-Up>`, `<C-S-Left>`: Shift and Ctrl with named keys); drag, Shift+click, double-click a word, triple-click a line, `^A` all; ended by movement without Shift, a click or Esc; typing, Backspace, Delete and pastes replace it; `^C`/`^X` copy or cut it to Zilch's clipboard and the system's (OSC 52); Tab/Shift+Tab indent selected lines; find selects the match; undo restores it.
   - **Selection: built in or bound.** Built in: the selection (an anchor and the cursor, per window) and its highlight; what ends it (any command not marked in the command table as keeping it); Left and Right going to its start or end; replace-on-type (below); undo bringing it back; `^C` interrupting while a macro or repeat runs, before keys are looked up. Bound: what selects (`select_` movements, `select_to_pointer` on `<Drag>` and `<S-Click>`, `select_word`/`select_line` on `<DoubleClick>`/`<TripleClick>`, `select_all`), what acts on a selection (copy, cut, delete, indent, case, write, filter, paste), `end_selection`, and the events.
   - **Selection, the details:** the `select_` commands are derived, `select_` with any movement command (`select_next_line`), the movements marked in the command table, with one reference row for the pattern. With nothing selected, copy and cut take the current line; Delete and Backspace delete a character, and a selection when there is one (replace-on-type). `^C` interrupts while a macro or repeat runs and otherwise does what it's bound to. Selection is tried first in `default.md`'s current control and insert maps; the editing map (map 7) comes after it.
   - **Pasting Zilch's own copy:** most terminals won't let Zilch read the system clipboard, but `^V` can paste what Zilch itself last copied unless the system's may have changed since. That's not built in: `<FocusLost>` (the terminal's window losing focus, when you might copy elsewhere) is bound to `clipboard_may_be_stale`, and after it `^V` shows the hint to use the terminal's paste until Zilch copies again. A file that doesn't bind it always pastes Zilch's copy.
   - **No marks or `Save` in the new default:** its editing map is mostly modeless, so `,` `.` `<` `>` `s` `=` `^` `*` type themselves. Once selection exists, the default drops `set_mark1`/`set_mark2`, `save_text`, `extract_text`, `delete_text`, `add_text_after_cursor` and the kills into `Save`, and dragging selects rather than setting marks 1 and 2. Until then `default.md` keeps them, being still a copy of `og-zilch`; the core keeps both for `og-zilch`.
   - **`^V`** shows a hint to use the terminal's paste (Ctrl+Shift+V), which arrives as `<Paste>`; where the terminal takes `^V` for its paste, Zilch never sees it. On the web, the browser's `paste` event is `<Paste>` too.
   - **Mouse events as keys** (done, section 3.8), carrying where they happened, as `<Paste>` carries its text: `<Click>`, `<S-Click>`, `<DoubleClick>`, `<TripleClick>`, `<Drag>`, `<WheelUp>`, `<WheelDown>`, `<MiddleClick>`, `<ModeLineClick>`, `<ModeLineDoubleClick>`, `<ModeLineDrag>`, `<MessageLineClick>`; looked up in the current mode, so a map that doesn't bind them ignores the mouse. `og-zilch` binds them to do what the mouse does today.
   - **Events, as far as they go:** what you do other than press keys (pastes, the mouse anywhere on the screen, the terminal window gaining or losing focus: `<FocusGained>`, `<FocusLost>`), and moments when where you are changes (`<LeaveWindow>`, `<EnterWindow>`, `<SelectionStart>`, `<SelectionEnd>`), are events a file binds; things with one sensible response (resizes, files read, shell output, timers, redrawing) stay built in. A command that uses an event's data (`paste`, `move_to_pointer`) bound to an ordinary key is an error.
   - **Replace-on-type is built in, for now:** typing, Backspace, Delete and pastes replace a selection inside the commands, rather than through a selection map switched to by `<SelectionStart>`/`<SelectionEnd>` (possible, but a selection belongs to a window and a mode to a buffer, and every key would need a decision in that map). Tabled: it's the one behaviour of this kind left built in, which doesn't sit well with the rest.
   - **`%mode` with several maps:** done (section 3.6). Includes between files stay set aside.

   Still open: the map's name, repeat counts, the Ctrl keys, `^C` as copy and interrupt, browser-reserved keys, Esc, and which keys enter and leave readonly mode. Control, insert and overstrike modes are for `og-zilch`; the new default won't use them. Today maps 0, 1 and 2 bring behaviour with them: Zilch starts in map 0, leaving 1 or 2 returns to it, `<I>`/`<O>` on the mode line, the insert-mode display (the rest of the line moved down a row), and undo a line at a time in 1 and 2 against a command at a time elsewhere. So these may need to become settings of a key map rather than fixed to its number.

Decisions made during review are recorded in section 1.
