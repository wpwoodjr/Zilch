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

Milestones M1 to M3 so far: move around a file, type, undo and redo, select, copy, cut and paste (with the system clipboard), search and replace, indentation, keyboard macros, and checkpoints: a changed file is saved to `.~FILE` beside it every 30 seconds, and `zilch --recover FILE` opens it. M3 adds windows and buffers: `zilch a.txt,b.txt` opens a window for each, and `zilch *` puts each file on a page of its own. M4 so far adds pages, sessions (Zilch saves its pages, windows and places in `.USERNAME.zil` when it exits, and `zilch` with no files restores them), macro files, shell commands in a Session log window, and the RPN calculator. Language modes: Rust, Go, C, C++, JavaScript, TypeScript, Python, Swift, Bash and Markdown, with syntax highlighting, indentation and moving between definitions or headings, all from the mapping files in [`maps/`](maps/README.md), which you can replace or add to in `~/.config/zilch/maps/`. The mouse works too: click to move, drag to select, click a mode line's buttons, drag one to resize, and scroll with the wheel (`--no-mouse` leaves it to the terminal). A Markdown file has a preview beside it that follows as you edit. Long lines wrap in Markdown and text and slide sideways in code, and windows can show line numbers, and be split side by side into panes.

The keys are like other editors' (`bindings/default.md`, which `F1` shows): a file starts in control mode, `C` on its mode line, where `w`, `p`, `b`, `e` and `z` open the window, pane, file (buffer), Editing and Zilch menus, which `Ctrl+Alt` with those letters open everywhere; Esc goes to insert mode, `I`, to type, and back. `^O` opens a file, `^S` saves, `^Z` and `^Y` undo and redo, `^F` finds, `^Q` exits (and `q` in control mode). The original Zilch's keys were a set of their own, `og-zilch`, up to the git tag `og-zilch-last`.

On Windows, each CI run on GitHub builds `zilch.exe`: open a run of CI in the repository's Actions tab, and download `zilch-windows-x86_64` under Artifacts (a zip, kept 30 days; GitHub asks you to sign in), or with the GitHub CLI, `gh run download --name zilch-windows-x86_64`. Run it in Windows Terminal, PowerShell or Command Prompt.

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
