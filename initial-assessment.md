# Initial assessment: `main` vs `window-bug` vs `window-old`

> **Note:** this was written when `main` held the latest original source. That source now lives on the `window-last` branch, and `main` is for redevelopment. Read "main" below as `window-last`.

The three branches aren't variants of one history. Each is a complete snapshot of the editor's source from a different point in its development, all committed on 26 Jun 2025. They don't share any git history: `window-old` and `window-bug` are each a single commit with no parent, and `main` has its own separate history. The order they were committed in (main → window-old → window-bug) doesn't match the order of development. The content shows this order:

**window-old → window-bug → main**

## Where they came from

The "Backup: all versions in folders" commit (`85d68a5`) holds three folders: `WINDOWOLD`, `WINDOWBUG` and `WINDOW`. Each branch matches one folder exactly, except that the backup uses CRLF line endings and the branches use LF:

- `window-old` = `WINDOWOLD`
- `window-bug` = `WINDOWBUG`
- `main` = `WINDOW`, plus `LICENSE`, `README.md` and two one-line edits (`SEQ/NOTES`, `WOOD/ZILCH.ERR`)

## Side by side

| | window-old | window-bug | main |
|---|---|---|---|
| Latest copyright year | 1986 | 1986 | 1988 |
| Total files | 263 | 184 | 406 |
| `SEQ/` dir | no | yes | yes |
| `WOOD/` subdirs | C, TMP, VT125 | none | C, PTY, TMP, VT125 |

## window-old → window-bug

27 top-level files differ, about +1,760 / −120 lines.

- **Checkpointing** (`CHECKP.RAT`):
  - Counts files and reports "Checkpointed N files" instead of one message per buffer.
  - Handles VMS version numbers (`;n`) in checkpoint file names.
  - Adds `q_ch_recover` to recover a buffer from its checkpoint file.
- **`WINDOW.RAT`** adds:
  - `wi_status`: a status line showing modified flag, size, position and %, column, page, and the time.
  - `wi_ready`: clamps the cursor to the end of the buffer.
- Smaller edits in `BUFFER`, `EDIT`, `FILEIO`, `PAGE`, `TEXT`, `TECON`, `KEY.BND`, `TABLES.CMN`, `SESSION.*` and `TIMER.FOR`.
- **Draft `_NEW` files** sit next to the originals: `BUFFER.RAT_NEW`, `EDIT.RAT_NEW`, `PAGE.RAT_NEW`, `HELP.RAT_NEW`, `KEY.BND_NEW`. They look like a rewrite in progress. `EDIT.RAT_NEW` and `PAGE.RAT_NEW` are already fairly close to main's versions.
- Drops the `WOOD/TMP` and `WOOD/VT125` scratch and test files.

## window-bug → main

67 top-level files differ, plus about 60k lines under `WOOD/` and `SEQ/`.

- **New user features**, according to `ZHELP`:
  - `~` overstrike mode
  - `Ctrl-P` to print or write the selected text
  - `Ctrl-A` add works at prompts too
  - `W#` to set the minimum window size
  - `WI` to insert a whole file
  - `X#` to show the output buffer size threshold
  - `%` to show statistics
  - `n!` to set how often checkpoints happen
- **Window rework** (`WINDOW.RAT`): splitting now copies the current window, and a new `wi_switch_to_buffer` manages sub-windows for buffers with sub-buffers.
- **Files only in main:**
  - Source and key bindings: `HYPER.RAT`, `KEY1.BND`, `KEY2.BND`, `CALC.BND`, `ZILCHBIND.BND`
  - Build scripts and options: `BIND.COM`, `BUILD.EXP`, `PUT.COM`, `TAKE.COM`, `X.COM`, `ZILCH.OPT`
  - Symbol and common files: `FILEIO.SYM`, `MARK.SYM`, `PROMPT.CMN`
  - Other: `CMAP`, `COST.TRY`, `LICENSE`, `README.md`
- **Removed in main:** the `DCL_FANCY.*` files and the `_NEW` drafts.
- More code in `MAPPINGS`, `MARK`, `MESSAGE`, `PROMPT.BND`, `TEXT` and `SPFILES`.
- Help documents now point to `SC_ROOT:[ZILCH]ZILCH.DOC` instead of `DPC_DOC:`.

## window-old vs main directly

The biggest gap: 71 top-level files differ (about +1,300 / −2,970 lines), and 244 files differ across the whole tree. window-old has none of main's later features and none of window-bug's checkpoint and status-line work.

## Did all of window-old's functionality carry forward?

Yes, with one exception: `DCL_FANCY`. This was checked by behaviour, not just by file contents.

- **Command-line switches:** all 17 of window-old's switches are in `window-last`, which adds `/CMap` and `/RECover`.
- **Key-binding commands:** all 152 of window-old's commands are in `window-last`, which has 186. Two keys were deliberately rebound:
  - In insert mode, "previous word" moved from `^O` to `^T` (`KEY1.BND`).
  - The NUL character no longer inserts itself at prompts.
- **Routines:** window-old defines 327. All but 6 are in `window-last`, and three of those six were renamed or merged:

  | In window-old | In `window-last` |
  |---|---|
  | `ch_buffer` | became `q_ch_buffer` |
  | `q_fi_write_file` | became `q_mp_write_file` (`MAPPINGS.RAT`) |
  | `fi_cleanup_file_name` | logic moved into `q_fi_find_file` (`FILEIO.RAT`), which now converts every `<` `>`, not just the first |

### The exception: `DCL_FANCY`

The other three missing routines (`dcl_spawn`, `dcl_crembx`, `dcl_abort_ast`) come from `DCL_FANCY.RAT`, with its `DCL_FANCY.CMN` and `DCL_FANCY.SYM`.

- It's a drop-in replacement for `DCL.RAT`: it defines the same entry points (`dcl_call`, `dcl_xcall`, `get_process_info`), so the editor could be built with one or the other, never both.
- No build script in any branch refers to it, so it was never part of the main editor build. It was probably built as a separate test program, though: a directory listing saved in window-bug's `WOOD/DOCK.ZIL` includes `[wood.window.wood]dcl_fancy.com`, `dcl_fancy.exe` and `dcl2_fancy.com`.
- It keeps a single DCL subprocess running and sends it commands through a VMS mailbox. The output goes into a "Session log" buffer.
- Because that subprocess persists, state such as `SET DEFAULT` would carry over from one `XDCL` command to the next. In `window-last`, `XDCL` starts a new subprocess for each command (`DCL.RAT`), so it doesn't.
- It depends on a hard-coded personal path, `anl$disk:[wood.window.wood]dcl2.com`.
- window-bug holds an identical copy, but `window-last` dropped it along with the `_NEW` drafts.

The persistent, mailbox-driven DCL session is the one window-old idea that never reached `window-last`. It could be worth revisiting for the redevelopment.

## Did all of window-bug's functionality carry forward?

Yes. The only exceptions are the same `DCL_FANCY` module, and the `_NEW` drafts, whose changes `window-last` absorbed under the original file names.

- **Command-line switches:** all 17 of window-bug's switches, including its new `/RECover`, are in `window-last`, which adds `/CMap`.
- **Key-binding commands:** all 153 of window-bug's commands are in `window-last`, which has 186. The only key changes are the same two rebindings as for window-old: insert-mode "previous word" moved from `^O` to `^T`, and NUL no longer inserts itself at prompts.
- **Routines:** window-bug defines 332 in its built files (not counting the `_NEW` drafts). All but 5 are in `window-last`:
  - `q_fi_write_file` and `fi_cleanup_file_name` were renamed or merged, as described for window-old.
  - `dcl_spawn`, `dcl_crembx` and `dcl_abort_ast` come from `DCL_FANCY`.
- **The features window-bug introduced**, checked by behaviour rather than by name:

  | Feature | In `window-last` |
  |---|---|
  | Files loading on demand (`bu_modified = 2`, `bu_ready` / `wi_ready` / `pa_ready`) | yes. The "not read yet" mark moved into `bu_new` (`BUFFER.RAT`) |
  | `se_windows` as a macro | yes (`SESSION.SYM`) |
  | Checkpoint recovery, `/RECOVER` | yes |
  | `%` window status | yes |
  | Ctrl-C aborting printing and file writes | yes |
  | Error messages that include the file name | yes |
  | Table-based case folding (`ta_clower`) | yes |
  | `%mode` directives in the `.BND` files | yes |
  | `define(DEBUG)` left switched on | no, it's off again |

- **The `_NEW` drafts:** every change in them is in `window-last`'s normal files. That covers `q_switch_to_buffer(buf, na)`, `bu_last_buffer`, `pa_highest_n` / `pa_last_page` and `pa_make_current`, and every command bound in `KEY.BND_NEW` is bound in `window-last`.
- **`WOOD/NOTES.DOC`**, the author's to-do list, carried over as `WOOD/NOTES` in `window-last`, with extra entries dated 1987.

## Open question

The name "window-bug" suggests that snapshot had a known window bug, probably the one main's window rework fixed. Nothing in the code or commit messages says what the bug was.

One lead: window-bug's `WOOD/PAGEBUG.ZIL` is a saved Zilch session. Its open buffers are the window, page, buffer, key-binding and edit source files, plus a "Session log" buffer. That looks like a session saved to reproduce a page or window bug, which fits the branch name and the page and window refactor described above.
