# Zilch keys

Type Return to leave this help. Move around it with the usual keys; `/` searches it.

Control mode moves the cursor and runs commands; insert mode types text. A number typed first repeats a command that many times; `^C` stops a long repeat or keyboard macro.

## Moving the cursor

| | |
|---|---|
| `h` `l` or `Left` `Right` | Back or forward one character. |
| `k` `j` or `Up` `Down` | Up or down one line. |
| `i` `u` | Up or down one line, staying in the same column. |
| `o` `p` | Back or forward one word. |
| `f` `v` | Back or forward to a procedure, with the comments above it (a heading in Markdown, a paragraph in text). |
| `m` | Start of the line, or its end if already there. |
| `Home` `End` | Start or end of the line. |
| `t` `e` | Top or end of the file. |
| `y` | Up a window's height, less one line. |
| `n` | The cursor's line to the top of the window; at the top, the bottom line to the top. |
| `Page Up`, `Page Down` | Up or down a window's height. |
| `g` `b` | Up or down half a window. |
| `^K` `^J` | Scroll down or up one line. |
| `wt` | Top of the window. |
| `/` | Search forward. `F2` searches again. |
| `\` | Search backward. `F1` searches again. An empty answer searches for the last string. |
| `=` | Save the current location. |
| `^` | Go to the saved location. |
| `*` | Go to the saved location and save the current one. |

## Changing mode

| | |
|---|---|
| `Esc` or `` ` `` | Insert mode, and back to control mode. |
| `Space` `Rubout` | Insert mode (`Rubout` deletes a character first). |
| `Insert` | Insert mode. |
| `~` | Overstrike mode. |
| `Return` | Exit; offers to save the file, and asks before leaving other changed files unsaved. |
| `^Q` | Write all changed files and exit. |

## Editing

| | |
|---|---|
| `^Z` `^Y` | Undo and redo. |
| `c` | Query replace one string with another. |
| `Delete` | Delete the next character and enter insert mode. |
| `^F` | Delete spaces and tabs around the cursor and enter insert mode. |
| `^U` | Delete through the end of the line. |
| `^R` | Put back what `^U` deleted. |
| `F3` `F4` | Delete the previous or next word. |
| `,` or `<` | Set mark 1 (the start of a region). |
| `.` or `>` | Set mark 2 (the end of a region). |
| `s` | Save the region (and copy it to the clipboard). |
| `^E` | Extract the region: save it, then delete it. |
| `^D` | Delete the region. |
| `^A` | Put the saved text in at the cursor (also in insert mode and at prompts). |
| `^P` | Write the region to a file. |
| `x^` | Change the region to the buffer's case. |
| `w^` | Toggle the buffer between lower and upper case. |
| `wm` | Change the buffer's language (from its file name or a `#!` first line: Rust, Go, C, C++, JavaScript, TypeScript, Python, Swift, Bash, Markdown, or text). |
| `xp` | Open or close a preview of a Markdown file below its window. It follows the cursor; `Return` in it goes to the same place in the file. |
| `^B` `^V` | Indent or exdent the line by 2 and go to the next. |
| `Tab` | Take the line's indentation as the indent for insert-mode `Tab`. |

## Files, windows and buffers

A buffer holds a file, or other text.

| | |
|---|---|
| `^T` | Write the current file. |
| `wa` | Write all changed files. |
| `ww` | Write the buffer to a new file name. |
| `wr` | Read a file into the buffer, replacing its text. |
| `wi` | Insert a file at the cursor. |
| `wv` | Visit a file in a new window. |
| `wc` | Change the current window to another file. |
| `wb` | Visit a buffer in a new window. |
| `wx` | Change the current window to another buffer. |
| `wh` | Split the window in two. |
| `wd` | Delete the window. |
| `wo` | Delete all the other windows. |
| `wp` `wn` | Previous or next window. |
| `we` `ws` | Enlarge or shrink the window by one line. |
| `wf` | Fit the window to the end of the file. |
| `wq` | Make all windows the same size. |
| `w#` | Don't let other windows push this one below its current size. |
| `wl` | List the buffers and files. |
| `wu` | Wrap long lines in this buffer, or not (Markdown and text wrap to start with). A line that doesn't wrap slides sideways to keep the cursor in view, with `$` at the edge where text is hidden. |
| `wk` | Line numbers on or off. |
| `+` `-` | Next or previous page (each page has its own windows). |
| `#` | Go to a page by number; a new page starts as a copy of this one. |
| `%` | Where the cursor is, and the buffer's state. |
| `!` | Write checkpoints (`.~FILE`) of changed files now. |
| *n* `!` | Write checkpoints *n* seconds after a change (normally 30). `zilch --recover FILE` reads one. |

## Keyboard macros

| | |
|---|---|
| `[` | Start remembering keys. |
| `]` | Stop remembering keys (`^]` in insert mode). |
| `xm` or `x0` | Run the remembered keys. |
| `xr1` ... `xr9` | Keep them as macro 1 to 9, run with `x1` ... `x9`. |
| `xw` | Write all the macros to a file (`Return` for `~/.config/zilch/macros.json`, read at start-up). |
| `xg` | Get the macros from a file. |
| `^@` | At a prompt in a macro: you type the answer. |

## Shell commands and the calculator

| | |
|---|---|
| `x$` | Run a shell command; its output goes to the Session log window as it arrives. `^C` stops it. Just `Return`: a shell whose output also goes to the Session log when you exit it. |
| `$` | A shell, until you type `exit`. |
| `xdcl` `dcl` | The original's keys for `x$` and `$`. |
| `xc` | The calculator (RPN): digits, `Return` to enter, `+` `-` `*` `/`, `~` change sign, `i` 1/X, `s` `m` store and recall, `w` swap, `r` roll down, `c` clear; `Esc`, `` ` `` or `^Q` to leave. |

## The mouse

| | |
|---|---|
| Click | Moves the cursor there, in that window. |
| Drag across text | Sets marks 1 and 2 (the region). |
| Drag a mode line | Moves the boundary between two windows. |
| Wheel | Scrolls the window under the pointer. |
| Double-click | In the buffer list, help or a preview, the same as `Return`. |

`zilch --no-mouse` leaves the mouse to the terminal. With the mouse, Shift and drag selects text the terminal's way.

## Miscellaneous

| | |
|---|---|
| `r` | Redraw the screen. |
| `?` | This help. |
| `^G` | Abort a prompt. |
| `^C` | Stop a repeat count or keyboard macro. |

## Insert mode

| | |
|---|---|
| `Esc` or `` ` `` | Back to control mode. |
| `^Q` | Back to control mode, keeping a template's next parts for the next `Esc`. |
| `Insert` | Overstrike mode. |
| `Return` | End the line and start a new one. |
| `Rubout` | Delete the previous character. |
| `Delete` | Delete the next character. |
| `^U` | Delete back to the start of the line. |
| `^R` | Put back what `^U` deleted. |
| `^A` | Put back the saved text. |
| `^H` `^L` | Back or forward one character. |
| `^K` `^J` | Up or down one line. |
| `^T` `^P` | Back or forward one word. |
| `^F` | Delete spaces and tabs around the cursor. |
| `Tab` | To the indent if before it, else the next tab stop. |
| `^W` `^E` | Indent 2 less or 2 more. |
| `^D` | Set the indent at the cursor. |
| `\` and a key | The language's template for that key: type the first part, then `Esc` for each next part. With no template, the key as it is (`` \` `` types a backtick). `\[` is a block; `\{` a comment. |
| `\` `Rubout` | Take out the template just inserted. |
| `^Z` `^Y` | Undo and redo. |

## Prompts

| | |
|---|---|
| `^D` `^F` | Back or forward one character. |
| `^H` `^E` | Start or end of the answer. |
| `^B` `Up` `Down` | Recall earlier answers. |
| `Rubout` | Delete the previous character. |
| `^U` | Delete back to the start. |
| `^A` | Put in the saved text. |
| `\` | Type the next key as it is. |
| `^G` | Abort. |

## Query replace

| | |
|---|---|
| `Space` or `y` | Replace this one and go on. |
| `n` | Leave this one and go on. |
| `!` | Replace this one and all the rest. |
| `.` | Replace this one and stop. |
| `=` | Come back here at the end. |
| `^K` `^J` | Scroll. |
| Anything else | Stop. |
