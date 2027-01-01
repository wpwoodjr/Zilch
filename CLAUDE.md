# Zilch: notes for Claude

A redevelopment in Rust of Zilch, a 1980s VMS editor written in Ratfor.
`architecture-plan.md` is the design: read its status line, the section
for the area you're changing, the deviations table and the backlog.

## Ground rules

- **The original is the authority on behaviour:** the Ratfor source and
  documents on the `window-last` branch (`git show window-last:FILE`).
  Cite them (`KEY1.BND:89`). Anything that behaves differently is recorded
  in the plan's deviations table, with the reason.
- **No language-specific code.** Everything about a language lives in its
  mapping file in `maps/` (format in `maps/README.md`): templates, `f`/`v`,
  highlighting rules, wrapping.
- **The core does no I/O.** `zilch-core` is UI-free and returns requests
  (files, shell, clipboard) for the front end to carry out; it also builds
  for the web (`wasm32-unknown-unknown`). `zilch-term` is the terminal.
- **Swappable designs.** Where there are competing approaches (syntax
  highlighting engines), build behind a small interface with a shared test
  suite, chosen per language in the mapping files.
- Keep the plan up to date with each change: status, the section,
  deviations, backlog.

## Working with the user

- Commit and push only when asked.
- Commit messages end with the attribution line the session asks for.
- Ask before choosing keys: check `bindings/default.md` and the
  original's `KEY1.BND` for what's taken, and offer free ones.

## Checks

While working on a change, run formatting, clippy and the tests for what
changed (`cargo test -p zilch-core --test edit`, say):

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

Before a commit, all of them once, the release build first, so the user
can try it while the rest run:

```
cargo build --release
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --no-fail-fast          # stops at the first failing file without it
cargo build -p zilch-core --target wasm32-unknown-unknown
cargo check --target x86_64-pc-windows-gnu   # type-checks only: no .exe
```

A push runs CI on Linux (lint, tests, wasm), and builds a `zilch.exe` on
Windows to download (the `zilch-windows-x86_64` artifact); there are no
releases yet (backlog 18). The real Windows (and macOS) test is
`gh workflow run ci.yml --ref main`, which runs everything on all three.
Keep tests quick: one that makes many editors can usually reuse a few.

## Tests

- `crates/zilch-core/tests/harness` drives the editor with keys in
  bindings-file notation (`h.keys("wkj`")`), answers its requests, and
  reads the screen. It loads `default`, and a file starts in its control
  mode, as in Zilch. It starts with line numbers off, as the older tests
  were written without them (`on` turns them on). `h.bind(&["next_screen
  <F5>"])` gives a command `default` leaves without a key one, for a test
  of it; `h.bind_markdown` adds maps (the original's split insert line).
- Each highlighting engine's samples are in `tests/highlight.rs`, with a
  letter for the kind of each character.
- Bindings files are Markdown and their own help (`bindings/README.md`):
  `{{command keys}}` placeholders bind keys and show them. A new command
  needs a row in `bindings/reference.md`, or the tests fail; to give it a
  key, add a row to `bindings/default.md`, which Zilch starts with.
- The original's keys were a set, `og-zilch`, until the git tag
  `og-zilch-last`; the tests were written in them and moved to `default`'s
  (`git show og-zilch-last:...` for how they were).
- Changing a description in `bindings/reference.md` changes the help
  where `default.md` leaves that description empty: check how it reads
  there too (`zilch`, then `F1`).
- Big files for trying things by hand are in `testfiles/`.
- Checking the real terminal through a pty: Zilch first asks for the
  terminal's attributes (`ESC [ c`) and waits; answer with `ESC [ ? 62 c`.

## Zilch's keys trip up test writing

- A file starts in control mode, where letters don't type: `w` `p` `b`
  `e` `z` `x` `o` open menus (as `Alt+Z` with them, Zilch's menu, which
  has every other; `z` is `Alt+Z` itself, `x` is Macros, `o` Other, with
  the settings: `on` line numbers), `q` exits, and digits are a repeat count. So `xj` is the start of the next
  line, `wh` splits the window, `ba` saves as. Esc or `` ` `` go to insert mode.
- In insert mode Esc ends a selection first, then goes back to control
  mode; `` ` `` types itself. In insert mode, menus need `Alt+Z` (`<A-z>xj`).
- A click on a mode line's `│` or `—` opens the pane or window menu: `h`
  after it splits.
