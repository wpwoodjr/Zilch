# Zilch
Zilch editor developed at the Institute for Cancer Research in early 1980's

`main` is for the redevelopment of Zilch in Rust: an editor core with a terminal front end first and a web front end later. See [architecture-plan.md](architecture-plan.md) for the design and milestones.

## Building

On macOS or Linux, `./build.sh` builds `target/release/zilch`. It installs Rust with [rustup](https://rustup.rs) first if it isn't there; if it's older than 1.88 it says how to update it, and if there's no C compiler to link with it says what to install (Apple's command line tools on a Mac).

Or by hand, with Rust (latest stable, via [rustup](https://rustup.rs)):

```
cargo build --release
target/release/zilch FILE
cargo test
```

Milestones M1 to M3 so far: move around a file (`j k h l u i p o n y b g t e m wt ^J ^K`, the arrows, Home, End, Page Up and Page Down, digits for a repeat count); type in insert mode (Esc or `` ` ``) and overstrike mode (`~`); undo with `^Z` and redo with `^Y`; paste; write with `^T` or `wa`; and exit with Return, which asks before discarding changes, or `^Q`, which writes everything first. M2 adds marks and regions (`, . s ^E ^D ^A ^P`), cutting lines (`^U`, `^R`), the system clipboard, saved locations (`= * ^`), search (`/ \`, F1, F2) and query replace (`c`), indentation (`^B ^V`, Tab; `^E ^W ^D` in insert mode), deleting words (F3, F4), case commands (`x^ w^`), keyboard macros (`[ ] xm`, `xr1`-`xr9`), `^C` to stop a long repeat, and checkpoints: a changed file is saved to `.~FILE` beside it every 30 seconds or on `!`, and `zilch --recover FILE` opens it. M3 adds windows and buffers: `zilch a.txt,b.txt` opens a window for each, and `zilch *` puts each file on a page of its own; `wv` and `wc` visit files, `wb` and `wx` buffers, `wh` splits, `wd` and `wo` delete windows, `wn` and `wp` move between them, `we ws wf wq w#` size them, `wr wi ww` read, insert and write named files, and `wl` lists the buffers. `?` shows the keys. M4 so far adds pages (`+ - #`), window status (`%`), and sessions: Zilch saves its pages, windows and places in `.USERNAME.zil` when it exits, and `zilch` with no files restores them. Also macro files (`xw`, `xg`, `--init`), shell commands (`x$` runs one with its output in a Session log window; `$` starts a shell; the original's `xdcl` and `dcl` work too), and the RPN calculator (`xc`). Language modes: Rust, Go, C, C++, JavaScript, TypeScript, Python and Markdown files get templates (insert-mode `\` and a key, Esc for each next part) and `f`/`v` to move between definitions or headings, all from the mapping files in [`maps/`](maps/README.md), which you can replace or add to in `~/.config/zilch/maps/`. The mouse works too: click to move, drag to set the region, drag a mode line to resize, and scroll with the wheel (`--no-mouse` leaves it to the terminal). In a Markdown file, `xp` opens a preview below it that follows as you edit. Syntax highlighting for Rust, Go, C, C++, JavaScript, TypeScript, Python, Swift, Bash and Markdown, from rules in each language's mapping file (`maps/README.md`); a script with no extension is known by its `#!` line. Long lines wrap in Markdown and text and slide sideways in code (`wu` switches), and windows show line numbers (`wk`).

`testfiles/` holds sample files for trying the editor by hand, such as one with Unicode in its name and text.

If you use tmux, set `set -sg escape-time 10` so Esc isn't delayed.

## The original

The original VAX/VMS source is kept on these branches:

| Branch | Contents |
|---|---|
| `window-last` | Latest original version (copyright up to 1988) |
| `window-bug` | Earlier 1986 snapshot, with in-progress `_NEW` drafts |
| `window-old` | Earliest 1986 snapshot |

See [initial-assessment.md](initial-assessment.md) for how the three versions differ.

## Licence

The new code is licensed under either of [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at your option. The original source on the `window-*` branches is under Apache 2.0.
