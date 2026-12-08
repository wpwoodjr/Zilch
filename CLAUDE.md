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

- Commit and push only when asked. Never commit `notes.txt` (the user's
  personal notes).
- Commit messages end with the attribution line the session asks for.
- Ask before choosing keys: check `bindings/default.bnd` and the original's
  `KEY1.BND` for what's taken, and offer free ones.

## Checks before saying something is done

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --no-fail-fast          # stops at the first failing file without it
cargo build -p zilch-core --target wasm32-unknown-unknown
cargo check --target x86_64-pc-windows-gnu
```

A push runs CI on Linux (lint, tests, wasm); `gh workflow run ci.yml --ref
main` runs it on Linux, macOS and Windows.

## Tests

- `crates/zilch-core/tests/harness` drives the editor with keys in
  bindings-file notation (`h.keys("wkj`")`), answers its requests, and
  reads the screen. It starts with line numbers off, as the older tests
  were written without them (`wk` turns them on).
- Each highlighting engine's samples are in `tests/highlight.rs`, with a
  letter for the kind of each character.
- Big files for trying things by hand are in `testfiles/`.
- Checking the real terminal through a pty: Zilch first asks for the
  terminal's attributes (`ESC [ c`) and waits; answer with `ESC [ ? 62 c`.

## Zilch's keys trip up test writing

- `$` runs a shell, not "end of line".
- `m` goes to the start of the line, or its end if already at the start:
  from the middle, `mm` reaches the end.
- `j` and `k` go to the start of the next or previous row; `i` and `u`
  keep the column.
- `` ` `` or Esc enters insert mode and leaves it again; `x`, `w` and `^`
  start two-key commands.
