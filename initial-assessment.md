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

## Open question

The name "window-bug" suggests that snapshot had a known window bug, probably the one main's window rework fixed. Nothing in the code or commit messages says what the bug was.
