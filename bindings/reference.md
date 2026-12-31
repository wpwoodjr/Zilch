# Bindable commands

Every command a bindings file can bind, and what it does. A row in a bindings file whose description is left empty takes its description from here, and help ends with the commands a bindings file doesn't bind, listed from here.

These descriptions appear in the help of every bindings file that leaves a description empty, the built-in ones included, so a change here changes how their help reads: reread it there (`zilch --bindings NAME`, then its help key).

Any command can be bound in any key map. Descriptions never name keys, since every bindings file has its own. Names that share a row are described together.

## Moving the cursor

| Command | Description |
|---|---|
| `previous_character` | Back one character. |
| `next_character` | Forward one character. |
| `previous_line` | Up a line, to its start, past the rows a wrapped line goes on over. |
| `next_line` | Down a line, to its start, past the rows a wrapped line goes on over. |
| `previous_line_and_hug_column` | Up a line, staying in the same column; on the first line, to its start. |
| `next_line_and_hug_column` | Down a line, staying in the same column; on the last line, to its end. |
| `previous_word` | Back a word. |
| `next_word` | Forward a word. |
| `previous_section` | Previous procedure, with the comments above it (a heading in Markdown, a paragraph in text). |
| `next_section` | Next procedure, with the comments above it. |
| `ends_of_line` | Start of the line, or its end if already there. |
| `beginning_of_line` | Start of the line. |
| `beginning_of_text_or_line` | The line's first character that isn't a space or tab, or its start if already there; in a line that wraps, from a later row, that row's start first. |
| `end_of_line` | End of the line; in a line that wraps, the end of the cursor's row first (on its last character). |
| `end_of_whole_line` | End of the line, past the rows it wraps onto, wherever the cursor is in it. |
| `goto_beginning_of_file` | Top of the file. |
| `goto_last_lines_of_file` | The last screenful of the file, the cursor on its top line. |
| `goto_end_of_file` | The very end of the file. |
| `goto_closing_bracket` | Just past the bracket that closes what the cursor is in; again, past the next one out. On an opening bracket, select from it to its match, both included. With a selection: at its end, take in the whole lines a selected block is on, with a signature or `else` that goes with them, else the brackets around it; at its start, go to its end. Brackets in strings and comments are passed over. |
| `goto_opening_bracket` | To the bracket that opens what the cursor is in; again, the next one out. Just after a closing bracket, select back to its match, both included. With a selection: at its start, take in the whole lines a selected block is on, with a signature or `else` that goes with them, else the brackets around it; at its end, go to its start. Brackets in strings and comments are passed over. |
| `goto_line` | Go to a line by its number. |
| `previous_screen` | Up a window's height, less one line. |
| `next_screen` | The cursor's line to the top of the window; at the top, the bottom line to the top. |
| `previous_half_screen` | Up half a window. |
| `next_half_screen` | Down half a window. |
| `scroll_one_line_down` | Scroll the text down one line. |
| `scroll_one_line_up` | Scroll the text up one line. |
| `beginning_of_window` | Top of the window. |
| `save_location` | Save the current location. |
| `goto_save_location` | Go to the saved location. |
| `exchange_dot_and_save_location` | Go to the saved location and save the current one. |

## Searching

| Command | Description |
|---|---|
| `search_again` | Search again for the last string, forward or backward as the last search went, selecting the match; with lines selected, only in them, from their start (or end). |
| `search_again_forward` | Search forward again for the last string, selecting the match, and forward from then on; with lines selected, only in them, from their start. In the find box, its next match. |
| `search_again_backward` | Search back again for the last string, selecting the match, and back from then on; with lines selected, only in them, from their end. In the find box, the match before. |
| `find` | Open the find box at the top of the window, searching forward as you type; in it, the next match, and the way is forward. |
| `find_previous` | In the find box, the match before, and the way is back; outside it, open it, looking back. |
| `find_to_replace` | Open the find box searching forward, with the cursor in its replace field, as the original Zilch's query replace began; in the box, go to the replace field. |
| `find_match_case` | In the find box, whether capitals count. |
| `find_whole_word` | In the find box, whether only whole words match. |
| `find_regex` | In the find box, whether it's a regular expression. |
| `find_in_selection` | In the find box, whether it looks only in the selection it opened with. |
| `find_skip` | In the find box, go to the next match the way it's going, leaving this one as it is. |
| `find_come_back_here` | In the find box, have Esc come back here, to the match selected and the window as it is. |
| `find_replace_all` | In the find box's replace field, replace every match, or every one in the selection. |
| `find_other_field` | In the find box, go to the other field: what to find, or what replaces it. |
| `find_keep_case` | In the find box, whether what replaces a match takes its case. |

## Typing

| Command | Description |
|---|---|
| `in_self_insert` | Type the key as it is. |
| `paste` | Put in text pasted from the system, as one undo step. |
| `newline_and_indent` | End the line and start a new one with the same indentation, a step more after an opening bracket or the like (the language's `%indent_after`). Between a pair, the closing one goes on a line of its own. |
| `tab_to_indent` | To the indent if before it, else the next tab stop. With a selection, indent its lines. |
| `tab_to_expected_indent` | Before the line's text, to where the lines above say it should start; else the next tab stop. With a selection, indent its lines. |
| `type_closing_bracket` | Type the character; a closing bracket that's first on its line goes under the line that opened it. |
| `get_mapping` | Then a key: the language's template for that key; type the first part, then leave insert mode for each next part. With no template, the key as it is, so a key bound to something else can still be typed. `[` is a block; `{` a comment; Backspace takes out the template just inserted. |

## Deleting and undoing

| Command | Description |
|---|---|
| `delete_previous_character` | Delete the previous character. |
| `delete_next_character` | Delete the next character. |
| `delete_previous_word` | Delete the previous word. |
| `delete_next_word` | Delete the next word. |
| `in_delete_white_space` | Delete spaces and tabs around the cursor. |
| `delete_to_beginning_of_line` | Delete back to the start of the line, without keeping it to put back. |
| `delete_to_end_of_line` | Delete to the end of the line, leaving the line break, without keeping it to put back. |
| `delete_line` | Delete the line (with a count, that many lines), or the selection's lines, leaving what was copied alone. |
| `move_lines_up` | Move the line, or the selection's lines, above the line before. |
| `move_lines_down` | Move the line, or the selection's lines, below the line after. |
| `toggle_comment` | Make the line, or the selection's lines, comments; or if they all are, take that away. |
| `undo` | Undo. |
| `redo` | Redo. |

## Selecting

A selection runs from where it began to where it was last extended, highlighted. Moving without selecting, clicking or editing ends it, but Left and Right (`previous_character`, `next_character`) with a selection go to its start or end. Scrolling, windows and modes leave it as it is. Typing, `newline`, a paste and `paste_copied` replace it; `delete_previous_character`, `delete_next_character` and deleting words delete it; `undo` brings it back selected. Undoing an indent or a case change selects again what was selected. Making or extending a selection sets marks 1 and 2 to its start and end; the region commands act on the selection when there is one (a search's too, which doesn't set the marks), else between the marks, which stay when it ends.

| Command | Description |
|---|---|
| `select_` | Before a command that moves the cursor (one under *Moving the cursor*: `select_next_line`, `select_next_word`), extend the selection as it moves, starting one at the cursor if there's none. |
| `select_all` | Select the whole file, the cursor staying where it is. |
| `end_selection` | End the selection, leaving the cursor where it is. |
| `end_selection_or_enter_insert_mode` | End the selection; with nothing selected, go to insert mode. |
| `end_selection_or_exit_insert_mode` | End the selection; with nothing selected, leave insert mode, or go to a template's next part. |
| `end_selection_or_close` | End the selection; with nothing selected, close help, the buffer list or a preview. A file stays in readonly mode. |
| `copy` | Copy the selection, or with nothing selected the cursor's line (with a count, that many lines), to `Save` and the system clipboard. |
| `cut` | Cut the selection, or the line (with a count, that many lines): copy it, then delete it. Lines cut one straight after another are collected, to put back together. |
| `paste_copied` | Put in what was last copied at the cursor, or a copied line above the cursor's line, as many times as the count: what's on the system clipboard, where Zilch can read it (on Windows, on a Mac, and on Linux with wl-clipboard, `xclip` or `xsel`, but not over ssh), else `Save`, what Zilch copied; then after `clipboard_may_be_stale`, say to use the terminal's paste instead. |
| `clipboard_may_be_stale` | Note that something else may be on the system clipboard (for `<FocusLost>`), until Zilch copies again, for where Zilch can't read it. |
| `check_changed_files` | Look now for files changed outside Zilch (for `<FocusGained>`); while the terminal hasn't focus, Zilch doesn't look. |

## Regions

| Command | Description |
|---|---|
| `set_mark1` | Set mark 1 (the start of a region). |
| `set_mark2` | Set mark 2 (the end of a region). |
| `select_between_marks` | Select from mark 1 to mark 2, the cursor at mark 2, for the everyday keys to act on. |
| `write_text` | Write the region to a file. |
| `change_case` | Change the region to the buffer's case. |
| `toggle_buffer_case` | Type in upper case in this buffer, or not: what's typed, and a template's letters (the text already there stays as it is). `change_case` goes by it. |

## Indenting

| Command | Description |
|---|---|
| `indent_line` | Indent the line by 2 and go to the next. With a selection, indent each of its lines, keeping it. |
| `exdent_line` | Exdent the line by 2 and go to the next. With a selection, exdent each of its lines, keeping it. |
| `in_increase_indent` | Indent 2 more. With a selection, indent each of its lines, keeping it. |
| `exdent_line_in_place` | Exdent the line by 2, the cursor staying where it is in the text. With a selection, exdent each of its lines, keeping it. |
| `in_decrease_indent` | Indent 2 less. With a selection, exdent each of its lines, keeping it. |
| `get_current_indent` | Take the line's indentation as the indent `tab_to_indent` goes to. |
| `set_indent_at_current_column` | Set the indent at the cursor. |

## Key maps

Each buffer has its own key map. A new one starts in the map a bindings file names first (`%mode`); help, previews and the buffer list start in the first map that can't change text (`nowrite`), map 5, readonly, in both built-in sets. A file's `%define` lines say what each map is like: what the mode line shows (`I`, `R`), whether it can change text, where leaving it goes, and the cursor's shape. Map 1 is insert mode, map 5 is for looking without changing, and 2, 4 and 7 to 9 are for your own use. `<LeaveWindow>` and `<EnterWindow>` are keys Zilch sends on moving to another window, or another buffer in the same window: the first in the mode being left, the second in the one arrived in.

| Command | Description |
|---|---|
| `enter_insert_mode` | Insert mode. |
| `delete_and_enter_insert_mode` | Delete the previous character and enter insert mode. |
| `delete_next_character_and_enter_insert_mode` | Delete the next character and enter insert mode. |
| `delete_white_space` | Delete spaces and tabs around the cursor and enter insert mode. |
| `enter_control_mode` | Control mode, keeping the selection, from insert mode or readonly mode (making the file writable), for a macro to get there wherever it starts. |
| `exit_insert_mode_without_popping_mappings` | Leave insert mode, keeping a template's next parts for later. |
| `enter_readonly_mode` | Readonly mode, for looking without changing. |
| `exit_readonly_mode` | Leave readonly mode, to change the file again. |
| `close_view` | Close help, the buffer list or a preview. A file stays in readonly mode. |
| `close_view_or_exit` | Close help, the buffer list or a preview; in a file, exit Zilch, asking about changed files, as `q` does in `less`. |
| `leave_view` | Close help, go from a preview to the same place in its file, or from the buffer list to the buffer on its line (in the window showing it, or a new one). A file stays in readonly mode. |
| `say_control_mode` | Say which key goes to insert mode, to type. |
| `say_readonly` | Say which key takes the file out of readonly mode; in help, the buffer list or a preview, which keys leave it. |
| `mode_0` | Key map 0. |
| `mode_1` | Key map 1, insert mode. |
| `mode_2` | Key map 2. |
| `mode_4` | Key map 4. |
| `mode_5` | Key map 5, readonly. |
| `mode_7` | Key map 7. |
| `mode_8` | Key map 8. |
| `mode_9` | Key map 9. |
| `mode_3` `mode_6` | Nothing: prompts and the calculator start only from their own commands. |
| `mode_10` | Nothing: the `running` map's keys act alongside the current map while something runs; it isn't one to be in. |

## Files, windows and buffers

| Command | Description |
|---|---|
| `write_current_buffer` | Save the current file. |
| `write_all_modified_files` | Save all modified files. |
| `write_named_file` | Write the buffer under a new name. |
| `read_named_file` | Read a file in place of the text. |
| `revert_buffer` | Read the buffer's file again, in place of its text, as saved: one change, which undo takes back. The cursor stays on its line. |
| `insert_named_file` | Insert a file at the cursor. |
| `visit_file` | Visit a file in a new window, or several: after a comma, on the same page; after a space, on a new one. In the list, Ctrl+click adds one, or takes it out again. With wildcards (`*.rs`, `?`, `[a-c]`), every file that matches, each after the first on a new page. A name with a space or a comma goes in quotes. |
| `visit_file_beside` | Visit a file in a new pane beside this one, or several: the others go in new windows, as for `visit_file`. |
| `change_file` | Show another file in this window or pane, or several, separated by commas or spaces or added with Ctrl+click, as for visiting; wildcards too. |
| `visit_buffer` | Visit a buffer in a new window, or several: after a comma, on the same page; after a space, on a new one. In the list, Ctrl+click adds one, or takes it out again. A name with a space or a comma goes in quotes. |
| `visit_buffer_beside` | Visit a buffer in a new pane beside this one, or several: the others go in new windows, as for `visit_buffer`. |
| `change_buffer` | Show another buffer in this window or pane, or several, separated by commas or spaces or added with Ctrl+click, as for visiting. |
| `split_window` | Split the window in half. |
| `split_pane` | Split the pane in half, side by side (by a click, the pane whose `│` it was), the same buffer from the same top line in both. |
| `next_pane` | Go to the pane on the right, or the leftmost from the last. |
| `previous_pane` | Go to the pane on the left, or the rightmost from the first. |
| `delete_window` | Delete the window; the only one on a page, and the page goes too. Its buffer stays. Its lines go to the neighbour that becomes current: below, if only that one shows the same buffer, else above. Of a window split side by side, just the current pane: its columns go to its neighbour on the left (or right). |
| `delete_whole_window` | Close the window with all its panes; the only one on a page, and the page goes too. Its buffers stay. |
| `delete_other_windows` | Delete all the other windows. |
| `delete_other_panes` | Close the window's other panes, leaving this one. |
| `previous_window` | Go to the window above, or the bottom one from the top, to the pane last used in it. |
| `next_window` | Go to the window below, or the top one from the bottom, to the pane last used in it. |
| `enlarge_window` | Enlarge the window by one line, as dragging its mode line down would, squashing others to their mode lines if it must. |
| `shrink_window` | Shrink the window by one line, giving it to the window below (the bottom one, to the one above). |
| `fill_window` | Fit the window to the file's end, squashing the others to their mode lines if it must. |
| `toggle_fill_window` | Fit the window to the end of the file, or put the sizes back, if no window has been resized since. |
| `equalize_windows` | Make all windows equal in size. |
| `set_minimum_pushed_size_of_window` | Don't let other windows push this one below its current size. |
| `enlarge_pane` | Widen the pane by one column, as dragging its divider would, squashing others if it must. |
| `shrink_pane` | Narrow the pane by one column, giving it to the pane on its right (the rightmost, to the one on its left). |
| `fill_pane` | Fit the pane to the file's widest line, taking columns from the other panes, or giving them back. |
| `equalize_panes` | Make the window's panes equal in width. |
| `set_minimum_pushed_size_of_pane` | Don't let other panes push this one below its current width. |
| `list_buffers` | List the buffers, to go to one. |
| `change_mappings` | Change the buffer's language (from its file name or a `#!` first line: Rust, Go, C, C++, JavaScript, TypeScript, Python, Swift, Bash, Markdown, or text). |
| `preview` | Open a preview of a Markdown file just to the right of the current pane, in its window, and go to it: another each time (`q` in one closes it); from a diff or a preview, of its file. The window's panes are then made as wide, as `equalize_panes` does, as for a diff. In the file, it follows the cursor. |
| `diff_with_file` | Open a new diff of the buffer with its file on disk beside it, in its window, and go to it (another beside one already open: that one may be stale; `q` in one closes it; from a diff or a preview, of its buffer, just to its right): every line, those the file has that the buffer doesn't put back with `- ` before them, those it doesn't have with `+ `, and one changed but mostly alike once, with `~ `, the words taken out struck through and those put in marked; the text in its language's colours, what's changed tinted green or red behind it. It goes with the buffer as a preview does; the file is read again only by `reread_diff`. Beside any other diffs open there, the window's panes then all as wide. |
| `compare_with_file` | Ask for a file, and open a diff of the buffer with it beside it, as `diff_with_file` does with its own, beside any others open there, even one with the same file: what the buffer has that the file doesn't with `+ `. A file open in a buffer is compared as it is, unsaved changes and all, and again as either changes; one that isn't, as it was on disk when read, again only by `reread_diff`. From a diff or a preview, of its buffer, just to its right. |
| `compare_with_buffer` | Ask for a buffer, and open a diff of the buffer with it beside it, as `compare_with_file` does with a file, so one with no file can be compared or compared with: both as they are, unsaved changes and all, and again as either changes. Not with itself, nor a preview. From a diff or a preview, of its buffer, just to its right, as `compare_with_file` does. |
| `diff_with_git` | Ask how many commits back from HEAD, and open a diff of the buffer with its file as git has it then (`git show HEAD~N:FILE`), as `compare_with_file` does with another file, beside any others; nothing typed is HEAD itself. It keeps to that commit, its mode line saying how far back from HEAD that is now; read again only by `reread_diff`, as many back as first asked. From a diff or a preview, of its buffer, just to its right, as `compare_with_file` does. |
| `next_change` | Go to the start of the next run of changes of the diff here, or beside this file: the next change. In the file, one that only takes lines out is at the line after them. Says so where there are no more. |
| `previous_change` | Go to the start of the previous run of changes, as `next_change` goes to the next. |
| `reread_diff` | Read again what the diff here, or from a file, each diff beside it, compares with, as it is now: its file as saved, another file, or git's as many commits back as was first asked. Nothing else reads it again: saving or reading the file again leaves it, so the diff shows all that's changed since it opened, and its mode line adds (stale) once the file it read has changed on disk, or for git's says how far back from HEAD its commit is now. Another file open in Zilch is compared with as it is, edits and all, so it needs no reading. |
| `flip_diffs` | Flip the diffs beside this window, or the one this diff's beside, all of them, or flip them back; a new one beside them opens as they are, and in a window with none, not flipped: they read from the buffer to what it's compared with, its own lines `- ` and tinted red, first in each change, the other's `+ ` and green, words changed the other way about too, and side by side the buffer's tinted red and the other's green, so the older reads left. A diff's mode line says `, flipped`; a session keeps it. All of a window's at once, as some flipped and some not would confuse; other windows' as they are. |
| `toggle_diff_view` | Show the diff in this window, or the one beside it, side by side or inline, as it isn't; new diffs open the same way, and a session remembers it. Side by side, it shows the file as it was, no marks, what's taken out tinted red, following the buffer so its lines are level with the buffer's, and the buffer itself shows what it puts in tinted green, moving with the text as it's edited till the diff's laid out again. Only for a single diff beside a window: a second there makes them all inline, and this then says so. |
| `toggle_wrap` | Wrap long lines in this buffer, or not (Markdown and text wrap to start with). A line that doesn't wrap slides sideways to keep the cursor in view, with `$` at the edge where text is hidden. |
| `toggle_line_numbers` | Line numbers on or off. |
| `next_page` | Next page (each page has its own windows). |
| `previous_page` | Previous page. |
| `switch_to_page` | Go to a page by number; a new page starts as a copy of this one. |
| `display_window_status` | Show buffer information. |
| `checkpoint_modified_files` | Write checkpoints (`.~FILE`) of changed files now; after a number *n*, write them *n* seconds after a change (normally 30). `zilch --recover FILE` reads one. |
| `exit` | Exit Zilch, asking whether to save the file if it's changed; or if others are, whether to save them all. |
| `write_all_modified_files_and_exit` | Save all modified files and exit, asking first about the text here if it's changed and has no file. |

## Keyboard macros

| Command | Description |
|---|---|
| `start_remembering` | Start remembering keys. |
| `stop_remembering` | Stop remembering keys. |
| `udk_0` | Run the remembered keys. |
| `udk_N` | Run macro 1 to 9: the digit the keys end in, so that a range binds them all (`udk_N <MenuClick>x1-9`); `udk_3` names one. |
| `udk_replace_N` | Rename macro 0, the remembered keys, to macro 1 to 9, the digit the keys end in, as `udk_N`: they're moved, not copied. |
| `udk_replace_0` | Nothing: macro 0 is the remembered keys already. |
| `write_macros` | Write all the macros to a file (an empty answer for `~/.config/zilch/macros.json`, read at start-up). |
| `read_macros` | Get the macros from a file. |

## The mouse

The mouse's events are keys a bindings file binds: `<Click>`, `<DoubleClick>`, `<TripleClick>`, `<MiddleClick>`, `<RightClick>`, `<Drag>`, `<Release>`, `<WheelUp>` and `<WheelDown>` on text; the same after `ModeLine` or `MessageLine` on those (`<ModeLineDrag>`), and after `Menu`, `Split`, `SplitPane`, `Equalize`, `Maximise` or `Close` on the `≡`, `—`, `│`, `=`, `+` and `×` at the end of a mode line, after `Divider` on the `│` between panes, `Readonly` on the `R` before the name and `Modified` on the `*` beside it, each a button if its click is bound; with Shift, Ctrl or Alt if held (`<S-Click>`). These commands use where the event happened, so they're only for mouse events.

| Command | Description |
|---|---|
| `move_to_pointer` | Make the window clicked in current, with the cursor where the pointer is. |
| `select_to_pointer` | Extend the selection to the pointer, starting one at the cursor if there's none (for `<Drag>` after a click, `<S-Click>`, and `<A-Click>` where the terminal keeps Shift+click for itself); beyond the window's top or bottom, scroll it a line at a time. |
| `select_word` | Select the word at the pointer, as moving by words sees words; or a run of spaces, or one other character. In the buffer list, go to the buffer there (in the window showing it, or a new one). |
| `select_line` | Select the line at the pointer, with its line break. |
| `switch_to_window_at_pointer` | Make the window whose mode line was clicked current, leaving its cursor and any selection as they were; one squashed to its mode line, or down to one line, opens as high as it was when last open, and another click puts it back again, while no window has been resized since. |
| `delete_window_at_pointer` | Close the pane whose `×` was clicked (at the end of the mode line, the rightmost), or the window if it has only one, and its page if it has no other. Its buffer stays. |
| `move_divider` | Move the divider dragged between two panes to the pointer, as a mode line moves between windows, but blank columns aren't taken first. Clicking a divider opens a pane squashed to nothing beside it. |
| `move_mode_line` | Move the mode line dragged to the pointer, resizing the windows above and below it. Those it's moved towards give lines: first the blank rows after the end of their files, then the nearest window's lines first (moved up, its own), down to the size it's set not to be pushed below, or to nothing but its mode line. The window next to it on the other side has them all. Brought back before it's let go, it puts every size back. Going into a squashed window, or one with a line, or clicking its mode line, opens it as high as it was when last open. |
| `scroll_up_at_pointer` | Scroll the window under the pointer back a few lines. |
| `scroll_down_at_pointer` | Scroll the window under the pointer on a few lines. |
| `drag_scroll_marker` | Scroll the window through its file as its scroll marker is dragged: the two rows shaded in its last column, at the place down it that matches where the window is in the file, there when the whole file doesn't show. At the top the file's start shows, at the bottom its last screenful; the cursor stays in the window. Only the marker is dragged: the rest of the column is the text's. |
| `drag_side_marker` | Scroll the lines sideways as the sideways marker is dragged: the four columns shaded in the blank stretch of a pane's mode line, between its name and its buttons, at the place along it that matches how far the lines are scrolled, by the widest on screen; there where lines don't wrap and one on screen is cut off, or they're scrolled. Dragged up or down instead, the mode line moves, as from anywhere else on it; a click on it is a click on the mode line. |
| `scroll_left_at_pointer` | In a file whose lines don't wrap, scroll the window under the pointer a few columns to the left, the cursor coming along if it would leave what's shown. |
| `scroll_right_at_pointer` | In a file whose lines don't wrap, scroll the window under the pointer a few columns to the right, the cursor coming along if it would leave what's shown. |
| `scroll_screen_left` | In a file whose lines don't wrap, scroll every line a screen to the left, the cursor coming along if it would leave what's shown. |
| `scroll_screen_right` | In a file whose lines don't wrap, scroll every line a screen to the right, no further than the longest line shown needs, the cursor coming along if it would leave what's shown. |
| `scroll_sideways_to_start` | In a file whose lines don't wrap, scroll back to the lines' start. |
| `scroll_sideways_to_end` | In a file whose lines don't wrap, scroll right as far as the longest line shown needs. |

## Other

| Command | Description |
|---|---|
| `session_shell` | Go to the Session log window, where your shell is running, to type commands (as visiting that buffer does): `Enter` runs what's typed, or on an earlier command copies it to the end to run again; Up and Down at the prompt go back through the commands typed, those that start with what's there. `^C` there, with nothing selected, stops what's running; `exit` ends the shell and closes the window. Programs that take over the whole screen, such as `vim`, don't work in it. (On Windows, for now, it asks for a command instead.) |
| `toggle_session_shell` | Go to the Session log window, where your shell is running, or from there close it and go back; the shell keeps running. In it, `Enter` runs what's typed, or on an earlier command copies it to the end to run again; Up and Down at the prompt go back through the commands typed, those that start with what's there. `^C` there, with nothing selected, stops what's running; `exit` ends the shell and closes the window. Programs that take over the whole screen, such as `vim`, don't work in it. (On Windows, for now, it asks for a command instead.) |
| `enter_calc_mode` | The calculator (RPN), with X on the message line. |
| `repeat_count` | A repeat count for the next command. |
| `interrupt` | Stop a repeat count, keyboard macro or keys typed ahead, or else a shell command, or in the Session log what its shell is running (for `%mode running`, whose keys act while something runs). |
| `redraw` | Redraw the screen. |
| `help` | The help screen: every key and what it does. |
| `ogz_keys_on` | Turn on the original Zilch's single keys, such as `j` and `k`, `/` and `\`, in control mode where the bindings leave them free (a `%when ogz` section), keeping each buffer's mode; saved with the session. |
| `ogz_keys_off` | Turn off the original Zilch's keys. |

## At a prompt

Zilch uses key map 3 while it asks a question; these commands work only there.

| Command | Description |
|---|---|
| `pr_self_insert` | Type the key as it is. |
| `pr_paste` | Type text pasted from the system into the answer, without its line breaks unless it's to search for or replace. |
| `exit_prompt_mode` | Give the answer. |
| `pr_abort` | Abort. |
| `pr_previous_line` | Recall an earlier answer. |
| `pr_next_line` | Recall a later answer. |
| `pr_copy_or_abort` | Copy what's selected in the answer, or with nothing selected cancel the question. |
| `pr_paste_copied` | Put in what was last copied, as `paste_copied` does, without its line breaks unless it's to search for or replace. |
| `pr_special_character` | Type the next key as it is. |
| `pr_complete` | Complete the answer: with the file or answer selected in the list, or else the first that begins what's typed, a folder then being listed. Where several can be named, select the file instead, or unselect it, as Ctrl+click does, the next name starting after it. Without a list, type a tab. |
| `pr_undo` | Take back the last change to the answer: characters typed in a row are one. |
| `pr_redo` | Put back the change last taken back. |

## In the calculator

Zilch uses key map 6 in the calculator; these commands work only there.

| Command | Description |
|---|---|
| `calc_digit` | Type a digit of a number. |
| `calc_enter` | Enter it. |
| `calc_plus` | Add. |
| `calc_minus` | Subtract. |
| `calc_mult` | Multiply. |
| `calc_divide` | Divide. |
| `calc_chs` | Change sign. |
| `calc_invert` | 1/X. |
| `calc_store` | Store X. |
| `calc_recall` | Recall it. |
| `calc_switch` | Swap X and Y. |
| `calc_roll_down` | Roll the stack down. |
| `calc_clear` | Clear. |
| `calc_exit` | Leave the calculator. |
