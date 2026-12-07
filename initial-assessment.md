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

### Can window-bug be ignored?

Yes, for functionality. Everything window-bug added is in `window-last`. The one thing `window-last` lacks, `DCL_FANCY`, also exists in window-old as an identical copy, so window-bug isn't the only place it lives.

Only window-bug's own workspace files are found nowhere else in the current branches. Of those, three are worth knowing about:

- **`WOOD/PAGEBUG.ZIL`**, the saved session that looks like a bug reproduction (see "Open question" below). It's the best clue to what "the bug" was.
- **`WOOD/DOCK.ZIL`**, whose directory listing shows the whole development area at the time, including the `dcl_fancy` test program.
- **`WOOD/EDIT.DOC`**, a memo by Wood and Cael arguing that Zilch should stay supported locally rather than be replaced by Emacs. It lists the editor's strengths and names its regular users. It's interesting as history, but has no effect on the code.

The rest is scratch: data files, a compiler listing (`BUFFER.LIS`), and small `SEQ` scripts.

Even those files exist outside the branch: the `WINDOWBUG/` folder of backup commit `85d68a5` holds a complete copy, and that commit is in the history of both `main` and `window-last`.

So window-bug can be ignored for the redevelopment's functionality. It's only worth opening to dig into what the bug was, or into the project's history.

## window-last: top level vs the `WOOD` subdirectory

`WOOD` isn't a second copy of the editor. The top level holds the editor's source code; `WOOD` is the author's working folder, where the editor was built from, and it also holds tools, a C port, other key-binding sets and experiments. Only five file names appear in both places.

### 1. The build depends on `WOOD`

The editor can't be built from the top level alone:

- **`WOOD/MAKEBIND.RAT`** is the key-binding compiler, built by `WOOD/MAKEBIND.COM`. The top-level `BIND.COM` runs it from `[-.wood]makebind`.
- **`WOOD/ZBIND.BND`** is the master bindings file. It pulls in the top-level `KEY.BND` (which pulls in `KEY1.BND` and `KEY2.BND`), `PROMPT.BND`, `CHANGE.BND`, `CALC.BND`, and **`WOOD/VT.BND`**, which holds the extra VT100/VT200 keys.
- `makebind` turns those into **`WOOD/ZBIND.RAT`** and `ZBIND.FNC`. The top-level `BUILD.COM` is run from `WOOD`: it compiles the top-level modules and links them with `zbind`. The top-level `ZILCHBIND.BND` is only a placeholder.
- The generated `ZBIND.RAT` is in step with its sources. The only lines that differ are keystroke macros, which `makebind` turns into tables.

The five files in both places are `INDENT.RAT`, `TABLES.CMN`, `BUILD.COM`, `X.COM` and `WOOD.ZIL`:

- `BUILD.COM` and `X.COM` in `WOOD` are one-line wrappers that call the top-level scripts.
- `WOOD.ZIL` is a saved session file.
- `TABLES.CMN` in `WOOD` is an older version of the top-level file.
- `INDENT.RAT` in `WOOD` is an older (1982) variant. It counts 8-bit characters as two columns wide, but the top-level screen code displays them as one, so it doesn't match the current editor.

Separately, the top-level `WIDFAC.CMN` and `WIDFAC.MAC` aren't used by anything: no file in any branch refers to them. They look like leftovers from older terminal-handling code. They carry a National Institutes of Health grant notice (NIH CA06927, CA22780), which fits the project's Institute for Cancer Research origins.

### 2. `WOOD/C`: a C port, about 87% done

- It's a C translation from 1987–88 that can be built either for VMS (with VAX C) or for MS-DOS on an IBM PC.
- `IBMPC.C` is MicroEMACS's IBM PC screen driver, emailed to Wood in August 1988. `XFR` and `DL` are scripts for copying the files to a PC.
- **301 of the 344 Ratfor routines** have a C version:

  | Module | Status in the port |
  |---|---|
  | `HYPER` (15 routines) | not ported |
  | `FILEIO` (13) | still a Ratfor file inside `WOOD/C` |
  | `SCREEN` (8) | still a Ratfor file inside `WOOD/C` |
  | Others | missing only a few small routines, e.g. `me_size`, `getmcr`, `forward_eight_characters` |

- It matches the top-level code as of 1987. It doesn't have the 1988 hypertext feature, and it uses the older `q_search_forward(count)` signature.
- `WOOD/C/NOTES` is a checklist for the conversion: 0-based arrays, `&&` vs `&`, pass by value, and so on.

### 3. Other key-binding sets

| File | What it is |
|---|---|
| `ONLINE.BND` (1988) | Keys for an "ONLINE" hypertext reader. It's the only file that binds the top level's `hyp_*` commands from `HYPER.RAT`, which the standard bindings leave unbound. |
| `EMACS.BND` | Emacs-style keys. It binds `execute_keyboard_macro`, which nothing defines, so it looks out of date. `NOEMACS.DOC` lists the Emacs commands Zilch lacks. |
| `EDT.BND`, `EDT01.BND`, `KEYPAD.BND` | Emulation of DEC's EDT editor, including the keypad. |
| `M11.BND`, `TRY.BND` | Smaller experimental sets. |

### 4. Experiments that aren't in the editor

- **`DCL_FANCY`**: the persistent DCL-session module, plus the `.COM` files that built it on its own.
- **`INTERFACE.RAT`**: runs a filter program on the current buffer and puts the output in another buffer. The top-level `TEXT.RAT` has an `_ifdef(INTERFACE)` hook, but it's switched off. It was tried with a text formatter in `TMP`:
  - **`TMP/ROFF.RAT`** (1,482 lines) is a Ratfor text formatter from 1980. Its archive headers (`#-h- rofmain.q … 08-may-80`) suggest it came from the Software Tools collection.
  - Wood added `_ifdef(ZILCH)` sections so it could run inside the editor. They switch off the command-line main program and the file stacking, and add a Zilch-specific `roff` routine that reads its input through `getlin` from the shared `czilch` block that `INTERFACE.RAT` sets up from the current buffer.
  - So the experiment was: select text, run `roff` on it, and get the formatted output in another buffer.
  - **`TMP/WIDTH.RAT`** (1,268 lines) is another version of the same formatter, with the same structure and the same `ZILCH` sections. `ROFF.RAT` supports multiple fonts; `WIDTH.RAT` replaces that with a two-argument `width(buf, woff)` calculation. It's a variant, not a separate tool.
- **Superseded or test files**:
  - `UPDATE.OLD`, an old screen-update module
  - `FINDFILE.RAT` and `OF.RAT`, tests of a bug in VMS's `lib$find_file`. The workaround is in the top-level `FILEIO.RAT`.
  - `AA.RAT` and `BB.RAT`, terminal tests
  - `VT125/`, a graphics-terminal demo
- **Unrelated to Zilch**:
  - `PTY/`, a third-party pseudo-terminal driver from CMU and Kevin Carosso
  - `LEVEL.RAT`, `PLOTTEST.FOR` and `POCKET.RAT`
  - `TMP/`, scratch documents

### 5. Documentation and history

- **Change history:**
  - `NEW.DOC`, the changes since the 1982 DECUS tape release
  - `REL.DOC` and `ZREL.DOC`, release notes. For example, `ZREL.DOC` says Jump mode search was removed on 30 Oct 1986.
- **To-do list:** `NOTES`.
- **Distribution lists:** `USERS` and `ZILCH.DIS`, people Zilch was sent to in 1987. These include names and work phone numbers.

### What this means for the redevelopment

- **Needed to rebuild the original:** the top-level files, plus `MAKEBIND`, `ZBIND.BND` and `VT.BND` from `WOOD`.
- **Biggest head start:** `WOOD/C`. It's most of the editor already in C, behind only on hypertext, file I/O and screen output.
- **Worth reading:** `NEW.DOC`, `REL.DOC` and `ZREL.DOC`, which together are the best record of how the editor's features developed.

## window-last: the `SEQ` subdirectory

`SEQ` holds **Sequence Editor Zilch**, a 1986–87 variant of the editor for editing DNA and protein sequences. It works by swapping a few modules in the normal build, and it's what the top level's sub-buffer machinery was built for.

### How it's built

- `SEQ/ASSIGN.COM` swaps six modules into the normal top-level build:
  - `MAPPINGS`, `SCREEN`, `BUFFER` and `WINDOW` are replaced by the `SEQ` versions.
  - `MAPSEQ` and `GENLIB` are added.
- `SEQ/BUILD.COM` also links in the University of Wisconsin Genetics Computer Group (UWGCG) sequence libraries (`genoblib:genlib`, `plotoblib`).
- `SEQ/X.COM` starts it together with the GCG package and Tektronix graphics.
- Its own bindings file, `SEQ/ZBIND.BND`, uses `SEQ.BND` in place of the top-level `KEY.BND` and is compiled by `WOOD`'s `makebind`, like the standard bindings.

### What it does

- **A new file type:** files ending `.seq` or `.pep` get a new mapping type, `SEQ` (`SEQ/MAPPINGS.RAT`).
- **Two-part buffers:** `q_fi_read_seq_file` (`MAPSEQ.RAT`) uses the GCG routine `loadseq` to read the sequence itself into a sub-buffer, and puts the file's header text in the main buffer.
- **Split windows:** a SEQ window shows the header text, with the sequence in a sub-window two lines shorter (`seq_fill_window` in `SEQ/SCREEN.RAT`).
- **Sequence mode:** the keypad Enter key toggles in and out of it (`SEQ.BND`). In sequence mode you can only type letters, move left and right, and use the save, extract, delete and add-text commands.
- **Switching file type:** changing a buffer to or from SEQ re-reads the file. If there are unsaved edits, it first writes a checkpoint and reads that back (`q_mp_reread_buffer`).
- **Buffer list:** sub-buffers are listed too.

### How it relates to the top level

- The `SEQ` copies of the four shared modules are the current top-level code plus the SEQ additions. Every top-level line they lack has been replaced by a SEQ-aware version, so they're up to date with the top level.
- **The top level never mentions SEQ**, but its sub-buffer machinery was built for it:
  - `bu_sub_buffers`, `wi_sub_windows`, `wi_switch_to_buffer` and `bu_parent` are used about 50 times across `BUFFER`, `WINDOW` and `PAGE`.
  - That's the window rework that sets `window-last` apart from window-bug, so SEQ explains why `window-last`'s windows changed.
  - Standard Zilch runs this code for every buffer but never creates a sub-buffer. The only call to `bu_new_sub_buffer` is in `SEQ/MAPPINGS.RAT`; in the top-level code, `bu_sub_buffers` is only ever set to `null`. So outside SEQ every buffer is a family of one.

### Other files

- **`SEQED.FOR`** (3,056 lines) is a separate, third-party sequence editor, by Paul Haeberli and John Devereux, from EMBL and UWGCG, 1982–85. Zilch doesn't call any of it, so it looks like reference material.
- **`COMMON.FOR`** is the UWGCG include library, also third-party.
- **Sample data**, all public scientific data:
  - `AAV2.SEQ` / `AAV2.VIRAL`: the adeno-associated virus 2 genome, a GenBank record
  - `UKHUT.NBRF` / `UKHUT.NUCLEIC`: human tissue plasminogen activator, an NBRF protein record
  - `TEST.SEQ`, `T.SEQ`: small tests
- **`SEQ/NOTES`** shows it was still in progress. Known problems included:
  - an infinite loop when switching a file's mapping type back and forth
  - `WW` writing the wrong buffer name into seq files
  - cursor position lost when re-reading a file

### The sub-buffer idea

A sub-buffer is an extra block of text that belongs to an ordinary buffer. Together they form a **buffer family** that counts as a single file: one name, one modified flag, one file type. But each member keeps its own text, cursor and marks. Windows come in matching groups, one window per member.

**How a buffer family is structured** (`BUFFER.SYM`):

```
parent buffer  ── session buffer list (what WL shows, what gets saved)
   │  name, file name, modified flag, mapping type, protection, indent, case
   │  + its own text, cursor, marks
   └─ sub-buffer 1 ── own text, cursor, marks   (not in the session list)
        └─ sub-buffer 2 ── ...
```

- **Shared fields belong to the parent.** Fields like `bu_name`, `bu_file_name`, `bu_modified` and `bu_type` look up the parent first (`me_mem(n + bu_parent($1))`). Ask any member for its file name or modified flag and you get the family's.
- **Each member has its own text.** That includes the gap buffer (`bu_size`, `bu_gap`), the saved cursor and top-of-window positions, mark 1 and mark 2, other markers, and the list of windows showing it.
- **Members are chained together** through `bu_sub_buffers`, with `bu_parent` pointing back up. A plain buffer is its own parent, so in standard Zilch every buffer is a family of one.
- **Sub-buffers are hidden.** They aren't in the session's buffer list, so commands that list or loop over buffers only see families.
- **`bu_current`** records which member was in use most recently.

**Windows mirror the family** (`WINDOW.SYM`, `wi_switch_to_buffer`):

- When a window is pointed at a buffer, `wi_switch_to_buffer` (`WINDOW.RAT`) builds one window per family member. They're linked through `wi_parent` and `wi_sub_windows`, and each starts at that member's saved cursor position.
- Only one window from each group is in the page's list of windows: the one for the active member. The others stay in the background and keep their own cursor positions, so switching between members returns you to where you were in each.
- `wi_switch_to_sub_window` (`SEQ/WINDOW.RAT`) swaps the active member's window into the same place on screen.

**How SEQ uses it:**

- **Setup:** `mp_setup_buffers_and_windows` (`SEQ/MAPPINGS.RAT`) gives a `.seq` file two sub-buffers. The parent holds the file's header text, and sub-buffer 1 holds the sequence itself (`bu_seq`). Sub-buffer 2 is created, but nothing reads or writes it. It was probably reserved for something; the GCG comment table is kept in separate arrays instead.
- **Display:** `seq_fill_window` (`SEQ/SCREEN.RAT`) draws one screen area from two family members. The top lines show the parent's text, then there's a blank line, and the bottom line shows the sequence.
- **Switching:** Enter swaps the active window between the two members and changes the key bindings. So the same screen area is edited either as text or as sequence, each with its own cursor.
- **Saving:** because the shared fields belong to the parent, the family is saved, checkpointed and shown as one buffer named after the file.

**Beyond SEQ:** the machinery is general-purpose, but SEQ is its only user. Standard Zilch never creates a sub-buffer, and neither does the C port: `WOOD/C/BUFFER.C` has `bu_new_sub_buffer`, but nothing calls it. The modern equivalents would be files with distinct sections, such as a header plus a body, or front matter plus content, or notebooks made of cells.

**The "tx_buffer" note.** `WOOD/NOTES` contains ".2) delete separate tx_buffer stuff; use sub-buffers instead". `tx_buffer` appears nowhere else in any branch, so this is an inference, though a fairly confident one: it records the choice between two ways of giving one buffer several texts, as SEQ needs.

1. **A separate "text buffer" record:** split a buffer's text storage (the `tx_` gap-buffer layer in `TEXT.RAT`) out into its own records, and give one buffer several of them.
2. **Sub-buffers:** make each text a complete buffer, chained to a parent that holds the shared details.

The note says to drop the first and use the second. Evidence:

- **None of the snapshots has separate text records.** In window-old and window-bug, a buffer is one flat 19-field record with its text fields (`bu_size`, `bu_base`, `bu_gap`, `bu_gap_size`) inside it. So any "tx_buffer" code existed only between those snapshots and `window-last`.
- **`window-last`'s layout is exactly what the note asked for.** Each buffer record is split in two: the shared fields, always looked up through `bu_parent`, and the per-text fields, which every family member has for itself.
- **The date fits.** The neighbouring note, item .3, is dated 2/20/87, during the SEQ work.
- **window-bug's `SEQ` was at an earlier stage.** Its `SEQ.BND` lists `seq_*` commands with no code behind them (such as `seq_complement` and `seq_reverse`) and muses about names for a new editor ("SeZ, Sludge, ZSeq, SeqZ"). At that point SEQ looks like it was planned as a separate sequence editor. By `window-last` it had become sub-buffers inside Zilch.

The note isn't marked DONE, but the decision was carried out: sub-buffers became the design, built into the shared code and used by SEQ.

### What this means for the redevelopment

- `SEQ` is a niche feature that depends on the proprietary GCG libraries, so it's probably not worth carrying forward as it stands.
- The general idea it introduced is worth keeping in mind: a buffer whose file is shown as several linked parts, each with its own window. It's what the top level's sub-buffer and sub-window code exists to support.

## window-last: hypertext (`HYPER.RAT`) and the ONLINE help system

Unlike `INTERFACE`, the hypertext code is compiled into standard Zilch, but standard Zilch doesn't let you use it. It was built for a separate help system called **ONLINE**.

### In the standard build, but out of reach

- `HYPER.RAT` is at the top level, and the standard `BUILD.COM` compiles it.
- `KEY1.BND` defines ten `hyp_*` commands (under "Online Hypertext stuff"), and they're compiled into `ZBIND`. Every one is marked `# not bound`.
- Zilch has no command for running a function by name, so in standard Zilch the hypertext code is in the program but no key reaches it.
- None of the documentation (`ZILCH.DOC`, `ZHELP`, the help file, the release notes) mentions it.

### How it was meant to be used

- **`WOOD/ONLINE.BND`** (1988) is a separate set of key bindings. It loads the standard bindings, then adds a mode 9, "Online mode", where single keys like `n`, `p` and the arrow keys drive the `hyp_*` commands. The `@` key switches between Online mode and normal Zilch.
- **Switching key bindings when Zilch starts:** the key bindings appear to be loaded from a separate VMS shared library:
  - `ZILCH.OPT` links against `zilchbind.exe/share`.
  - `X.COM` points `zilchbind` at a chosen binding image.

  So ONLINE was probably the same Zilch program, started with ONLINE's key bindings in place of the standard ones.
- **Missing content:** the help documents themselves lived in `online_help:[online_help]`. They aren't in the repo; only `plotenter.dat` and `plotexit.dat` from that folder are mentioned by name, in `HYPER.RAT`.
- **Error messages:** each `hyp_*` command asks for its own error message ("Error message?"), and the ONLINE key macros fill it in, for example "End of text." That's how one command shows a different message depending on which key triggered it.

### What it does

**Links** are written in the text as `<<target>>`, with an optional single-letter type before the closing `>>`.

| Type | What happens |
|---|---|
| none (default) | Opens the file on a new page. |
| `w` | Opens the file in a new window below the current one. |
| `g` | Shows a graphics file. You're asked once for the device type: ascii, ReGIS, Tek 4014 or Tek 4105. |
| `c` | Runs a DCL command in a subprocess. `@file` runs a command file. |

**Navigation:**

- Move to the next or previous link. `<<next>>` and `<<prev>>` links let a chain of documents be read in sequence.
- Page forward and back a screen at a time.
- "Exit link" goes back by closing the link's window or returning to the previous page.
- "First link" returns to the top page, page 0.
- Short links work: `hyp_default_file_name` fills in the missing disk and directory from the current file, and `:name` and `.name` are shorthands for directories.

**Ctrl-C:** graphics output can be interrupted, using the same mechanism as printing.

### Related files

- **`WOOD/PLOTTEST.FOR`** draws a test picture labelled "This is an ONLINE graphics link", presumably to make sample `g` files.
- **The C port doesn't have it**: `HYPER` is the only Ratfor module missing from `WOOD/C` entirely. (`FILEIO` and `SCREEN` are there, just not yet converted to C.)

### For the redevelopment

The hypertext code is small (about 500 lines) and self-contained. Its link format is simple. The two parts most tied to VMS are the graphics display, which assumes particular terminals, and the command links, which spawn VMS subprocesses.

## Development timeline (from dates in the files)

| When | What | Evidence |
|---|---|---|
| Nov–Dec 1986 | Checkpoint recovery, files loading on demand, `WI` | `WOOD/NEW.DOC` change log; the window-bug snapshot |
| 1986–87 | **SEQ** and the sub-buffer and window rework it needed | `SEQ` copyrights are 1986–87; `WOOD/NOTES` has entries dated 1/29/87, 2/20/87 and Jul 29, 1987 |
| Oct 1987 | Language support for C files | `NEW.DOC` |
| Nov 12–16, 1987 | **C port** being compiled | VAX C compiler listings in `WOOD/C` (`BUFFER.LIS`, `HH.LIS`) |
| Nov 17, 1987 | RPN calculator (`XC`) | `NEW.DOC` |
| Dec 1987 | Copies sent to outside users | `WOOD/USERS` |
| May & Sep 1988 | Tuning of the screen-update costs | dated comments in `COST.RAT` and `COST.TRY` |
| 1988 | **HYPER** and **ONLINE** | `HYPER.RAT` and `ONLINE.BND` are 1988-only copyrights; `KEY1.BND` gains 1988 |
| Aug 3, 1988 | IBM PC screen driver for the C port | email header in `WOOD/C/IBMPC.C` |
| Dec 10, 1988 | "sent ZMIN version to ICR" | last line of `NEW.DOC`; what "ZMIN" means isn't recorded |
| Jan 9, 1989 | `TEST.C` compiled in the C port | `WOOD/C/TEST.LIS`. **This is the latest date anywhere in the repo.** |

What this shows:

- **SEQ** was the big effort of 1986–87, not the latest one. It drove the window rework that `window-last` is built on.
- **HYPER** is the newest feature in the Ratfor editor: the only new module with a 1988-only copyright. It's also small, about 500 lines.
- **The C port** ran alongside it, from at least November 1987 to January 1989. It's much larger: 301 of 344 routines translated. It doesn't have `HYPER` and uses the older search-function signature, so it was split from the Ratfor code before `HYPER` was added. After that the two were developed separately.

So, at the end, the C port was the major effort and `HYPER` the last major feature added to the original. `SEQ` belongs to the stage before them.

## Open question

The name "window-bug" suggests that snapshot had a known window bug, probably the one main's window rework fixed. Nothing in the code or commit messages says what the bug was.

One lead: window-bug's `WOOD/PAGEBUG.ZIL` is a saved Zilch session. Its open buffers are the window, page, buffer, key-binding and edit source files, plus a "Session log" buffer. That looks like a session saved to reproduce a page or window bug, which fits the branch name and the page and window refactor described above.
