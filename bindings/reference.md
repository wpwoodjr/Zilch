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
| `previous_section` | Back to a procedure, with the comments above it (a heading in Markdown, a paragraph in text). |
| `next_section` | Forward to a procedure, with the comments above it. |
| `ends_of_line` | Start of the line, or its end if already there. |
| `beginning_of_line` | Start of the line. |
| `beginning_of_text_or_line` | The line's first character that isn't a space or tab, or its start if already there; in a line that wraps, from a later row, that row's start first. |
| `end_of_line` | End of the line; in a line that wraps, the end of the cursor's row first (on its last character). |
| `end_of_whole_line` | End of the line, past the rows it wraps onto, wherever the cursor is in it. |
| `goto_beginning_of_file` | Top of the file. |
| `goto_last_lines_of_file` | The last screenful of the file, the cursor on its top line. |
| `goto_end_of_file` | The very end of the file. |
| `goto_matching_bracket` | To the bracket that matches the one at the cursor, or just before it; inside brackets, to the one that closes them. Brackets in strings and comments are passed over. With a selection, it's kept, taking in both brackets. |
| `goto_line` | Go to a line by its number. |
| `previous_screen` | Up a window's height, less one line. |
| `next_screen` | The cursor's line to the top of the window; at the top, the bottom line to the top. |
| `page_up` | Up a window's height. |
| `page_down` | Down a window's height. |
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
| `search_forward` | Search forward, selecting the match. The question starts with any text selected; an empty answer searches for the last string. |
| `search_reverse` | Search backward, selecting the match. |
| `search_again` | Search again for the last string, forward or backward as the last search went, selecting the match; with lines selected, only in them, from their start (or end). |
| `query_replace_string` | Query replace one string with another, starting with any text selected. |
| `find` | Open the find box at the top of the window, searching forward as you type; in it, the next match, and the way is forward. |
| `find_previous` | In the find box, the match before, and the way is back; outside it, open it, looking back. |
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
| `overstrike` | Type the key over the character at the cursor. |
| `paste_over` | Type text pasted from the system over the text at the cursor; a line break in it ends the line and starts a new one. |
| `newline` | End the line and start a new one. |
| `newline_and_indent` | End the line and start a new one with the same indentation, a step more after an opening bracket or the like (the language's `%indent_after`). Between a pair, the closing one goes on a line of its own. |
| `overstrike_tab` | Replace the text up to the next tab stop with a tab. |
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
| `kill_to_beginning_of_line` | Delete back to the start of the line. |
| `kill_through_end_of_line` | Delete through the end of the line, line break included. |
| `kill_to_end_of_line` | Delete to the end of the line, leaving the line break. |
| `delete_to_beginning_of_line` | Delete back to the start of the line, without keeping it to put back. |
| `delete_to_end_of_line` | Delete to the end of the line, leaving the line break, without keeping it to put back. |
| `add_kill_after_cursor` | Put back what was deleted to a line's end, after the cursor. |
| `add_kill_before_cursor` | Put back what was deleted to a line's end, before the cursor. |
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
| `select_to_matching_bracket` | Select from the bracket at the cursor to the one that matches it, both included; inside brackets, select them and what's between. Again, select the whole lines they're on, with a signature or `else` that goes with them. |
| `end_selection` | End the selection, leaving the cursor where it is. |
| `end_selection_or_enter_insert_mode` | End the selection; with nothing selected, go to insert mode. |
| `end_selection_or_exit_insert_mode` | End the selection; with nothing selected, leave insert mode, or go to a template's next part. |
| `end_selection_or_close` | End the selection; with nothing selected, close help, the buffer list or a preview. A file stays in readonly mode. |
| `copy` | Copy the selection, or with nothing selected the cursor's line (with a count, that many lines), to `Save` and the system clipboard. |
| `cut` | Cut the selection, or the line (with a count, that many lines): copy it, then delete it. Lines cut one straight after another are collected, to put back together. |
| `paste_copied` | Put in what was last copied (`Save`) at the cursor, or a copied line above the cursor's line, as many times as the count; after `clipboard_may_be_stale`, say to use the terminal's paste instead. |
| `clipboard_may_be_stale` | Note that something else may be on the system clipboard (for `<FocusLost>`), until Zilch copies again. |

## Regions

| Command | Description |
|---|---|
| `set_mark1` | Set mark 1 (the start of a region). |
| `set_mark2` | Set mark 2 (the end of a region). |
| `select_between_marks` | Select from mark 1 to mark 2, the cursor at mark 2, for the everyday keys to act on. |
| `save_text` | Save the region (and copy it to the clipboard). |
| `extract_text` | Extract the region: save it, then delete it. |
| `delete_text` | Delete the region. |
| `add_text_after_cursor` | Put the saved text in at the cursor. |
| `add_text_before_cursor` | Put the saved text in before the cursor. |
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

Each buffer has its own key map. A new one starts in the map a bindings file names first (`%mode`); help, previews and the buffer list start in the first map that can't change text (`nowrite`), map 5, readonly, in both built-in sets. A file's `%define` lines say what each map is like: what the mode line shows (`I`, `O`, `R`), whether it can change text, where leaving it goes, and the cursor's shape. Maps 1 and 2 are insert and overstrike mode, map 5 is for looking without changing, and 7 to 9 are for your own use. `<LeaveWindow>` and `<EnterWindow>` are keys Zilch sends on moving to another window, or another buffer in the same window: the first in the mode being left, the second in the one arrived in.

| Command | Description |
|---|---|
| `enter_insert_mode` | Insert mode. |
| `delete_and_enter_insert_mode` | Delete the previous character and enter insert mode. |
| `delete_next_character_and_enter_insert_mode` | Delete the next character and enter insert mode. |
| `delete_white_space` | Delete spaces and tabs around the cursor and enter insert mode. |
| `exit_insert_mode` | Leave insert mode, for where its `exit=` says: map 0, control mode, in `default` (or on to a template's next part). |
| `enter_control_mode` | Control mode, keeping the selection, from insert mode or readonly mode (making the file writable), for a macro to get there wherever it starts. |
| `exit_insert_mode_without_popping_mappings` | Leave insert mode, keeping a template's next parts for later. |
| `enter_overstrike_mode` | Overstrike mode. |
| `exit_overstrike_mode` | Leave overstrike mode, for where its `exit=` says: map 0 in both built-in sets. |
| `enter_readonly_mode` | Readonly mode, for looking without changing. |
| `exit_readonly_mode` | Leave readonly mode, to change the file again. |
| `close_view` | Close help, the buffer list or a preview. A file stays in readonly mode. |
| `close_view_or_exit` | Close help, the buffer list or a preview; in a file, exit Zilch, asking about changed files, as `q` does in `less`. |
| `leave_view` | Close help, go from a preview to the same place in its file, or from the buffer list to the buffer on its line (in the window showing it, or a new one). A file stays in readonly mode. |
| `leave_view_or_exit` | Close help, go from a preview to the same place in its file, or from the buffer list to the buffer on its line (in the window showing it, or a new one); in a file, exit Zilch, as `exit` does. |
| `say_control_mode` | Say which key goes to insert mode, to type. |
| `say_readonly` | Say which key takes the file out of readonly mode; in help, the buffer list or a preview, which keys leave it. |
| `mode_0` | Key map 0. |
| `mode_1` | Key map 1, insert mode. |
| `mode_2` | Key map 2, overstrike mode. |
| `mode_5` | Key map 5, readonly. |
| `mode_7` | Key map 7. |
| `mode_8` | Key map 8. |
| `mode_9` | Key map 9. |
| `mode_3` `mode_4` `mode_6` | Nothing: prompts, query replace and the calculator start only from their own commands. |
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
| `delete_window` | Delete the window; the only one on a page, and the page goes too. Its buffer stays. Its lines go to a neighbour showing the same buffer, or else back to the windows it took them from, then to a neighbour. Of a window split side by side, just the current pane: its columns go back to the panes it took them from, then to its neighbour on the left (or right). |
| `delete_whole_window` | Close the window with all its panes; the only one on a page, and the page goes too. Its buffers stay. |
| `delete_other_windows` | Delete all the other windows. |
| `delete_other_panes` | Close the window's other panes, leaving this one. |
| `previous_window` | Go to the window above, or the bottom one from the top, to the pane last used in it. |
| `next_window` | Go to the window below, or the top one from the bottom, to the pane last used in it. |
| `enlarge_window` | Enlarge the window by one line, as dragging its mode line down would, squashing others to their mode lines if it must. |
| `shrink_window` | Shrink the window by one line, giving it back where it came from. |
| `fill_window` | Fit the window to the file's end, squashing the others to their mode lines if it must. |
| `toggle_fill_window` | Fit the window to the end of the file, or put the sizes back, if no window has been resized since. |
| `equalize_windows` | Make all windows equal in size. |
| `set_minimum_pushed_size_of_window` | Don't let other windows push this one below its current size. |
| `enlarge_pane` | Widen the pane by one column, as dragging its divider would, squashing others if it must. |
| `shrink_pane` | Narrow the pane by one column, giving it back where it came from. |
| `fill_pane` | Fit the pane to the file's widest line, taking columns from the other panes, or giving them back. |
| `equalize_panes` | Make the window's panes equal in width. |
| `set_minimum_pushed_size_of_pane` | Don't let other panes push this one below its current width. |
| `list_buffers` | List the buffers, to go to one. |
| `change_mappings` | Change the buffer's language (from its file name or a `#!` first line: Rust, Go, C, C++, JavaScript, TypeScript, Python, Swift, Bash, Markdown, or text). |
| `preview` | Open a preview of a Markdown file beside it, in its window, and go to it, or close that window's. In the file, it follows the cursor. |
| `toggle_wrap` | Wrap long lines in this buffer, or not (Markdown and text wrap to start with). A line that doesn't wrap slides sideways to keep the cursor in view, with `$` at the edge where text is hidden. |
| `toggle_line_numbers` | Line numbers on or off. |
| `next_page` | Next page (each page has its own windows). |
| `previous_page` | Previous page. |
| `switch_to_page` | Go to a page by number; a new page starts as a copy of this one. |
| `display_window_status` | Show buffer information. |
| `checkpoint_modified_files` | Write checkpoints (`.~FILE`) of changed files now; after a number *n*, write them *n* seconds after a change (normally 30). `zilch --recover FILE` reads one. |
| `exit` | Exit Zilch, asking whether to save the file if it's changed; or if others are, whether to save them all. |
| `write_all_modified_files_and_exit` | Save all modified files and exit, asking first about the text here if it's changed and has no file. |
| `leave_view_or_write_all_and_exit` | Close help or the buffer list; elsewhere, write all changed files and exit. |

## Keyboard macros

| Command | Description |
|---|---|
| `start_remembering` | Start remembering keys. |
| `stop_remembering` | Stop remembering keys. |
| `udk_0` | Run the remembered keys. |
| `udk_1` `udk_2` `udk_3` `udk_4` `udk_5` `udk_6` `udk_7` `udk_8` `udk_9` | Run macro 1 to 9. |
| `udk_replace_1` `udk_replace_2` `udk_replace_3` `udk_replace_4` `udk_replace_5` `udk_replace_6` `udk_replace_7` `udk_replace_8` `udk_replace_9` | Rename macro 0, the remembered keys, to macro 1 to 9: they're moved, not copied. |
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
| `switch_to_window_at_pointer` | Make the window whose mode line was clicked current, leaving its cursor and any selection as they were. |
| `delete_window_at_pointer` | Close the pane whose `×` was clicked (at the end of the mode line, the rightmost), or the window if it has only one, and its page if it has no other. Its buffer stays. |
| `move_divider` | Move the divider dragged between two panes to the pointer, as a mode line moves between windows, but blank columns aren't taken first. Clicking a divider opens a pane squashed to nothing beside it. |
| `move_mode_line` | Move the mode line dragged to the pointer, resizing the windows above and below it. Those it's moved towards give lines: first the blank rows after the end of their files, which they don't get back, then any it gave them, then the nearest window's lines first (moved up, its own), down to the size it's set not to be pushed below, or to nothing but its mode line. Moved back, the windows it took lines from have them back, the nearest first. Going into a squashed window, or clicking its mode line, opens it. |
| `scroll_up_at_pointer` | Scroll the window under the pointer back a few lines. |
| `scroll_down_at_pointer` | Scroll the window under the pointer on a few lines. |
| `scroll_left_at_pointer` | In a file whose lines don't wrap, scroll the window under the pointer a few columns to the left, the cursor coming along if it would leave what's shown. |
| `scroll_right_at_pointer` | In a file whose lines don't wrap, scroll the window under the pointer a few columns to the right, the cursor coming along if it would leave what's shown. |
| `scroll_screen_left` | In a file whose lines don't wrap, scroll every line a screen to the left, the cursor coming along if it would leave what's shown. |
| `scroll_screen_right` | In a file whose lines don't wrap, scroll every line a screen to the right, no further than the longest line shown needs, the cursor coming along if it would leave what's shown. |
| `scroll_sideways_to_start` | In a file whose lines don't wrap, scroll back to the lines' start. |
| `scroll_sideways_to_end` | In a file whose lines don't wrap, scroll right as far as the longest line shown needs. |

## Other

| Command | Description |
|---|---|
| `execute_dcl_command` | Run a shell command; its output goes to the Session log window as it arrives. `^C` stops it. An empty answer: a shell whose output also goes to the Session log when you exit it. |
| `session_shell` | Go to the Session log window, where your shell is running, to type commands (as visiting that buffer does): `Enter` runs what's typed, or on an earlier command copies it to the end to run again; Up and Down at the prompt go back through the commands typed, those that start with what's there. `^C` there, with nothing selected, stops what's running; `exit` ends the shell and closes the window. Programs that take over the whole screen, such as `vim`, don't work in it. (On Windows, for now, it asks for a command instead.) |
| `toggle_session_shell` | Go to the Session log window, where your shell is running, or from there close it and go back; the shell keeps running. In it, `Enter` runs what's typed, or on an earlier command copies it to the end to run again; Up and Down at the prompt go back through the commands typed, those that start with what's there. `^C` there, with nothing selected, stops what's running; `exit` ends the shell and closes the window. Programs that take over the whole screen, such as `vim`, don't work in it. (On Windows, for now, it asks for a command instead.) |
| `enter_dcl` | A shell, until you type `exit`. |
| `enter_calc_mode` | The calculator (RPN), with X on the message line. |
| `repeat_count` | A repeat count for the next command. |
| `interrupt` | Stop a repeat count, keyboard macro or keys typed ahead, or else a shell command, or in the Session log what its shell is running (for `%mode running`, whose keys act while something runs). |
| `redraw` | Redraw the screen. |
| `help` | The help screen: every key and what it does. |

## At a prompt

Zilch uses key map 3 while it asks a question; these commands work only there.

| Command | Description |
|---|---|
| `pr_self_insert` | Type the key as it is. |
| `pr_paste` | Type text pasted from the system into the answer, without its line breaks unless it's to search for or replace. |
| `exit_prompt_mode` | Give the answer. |
| `pr_abort` | Abort. |
| `pr_previous_character` | Back one character. |
| `pr_next_character` | Forward one character. |
| `pr_previous_word` | Back one word. |
| `pr_next_word` | Forward one word. |
| `pr_beginning_of_line` | Start of the answer. |
| `pr_end_of_line` | End of the answer. |
| `pr_previous_line` | Recall an earlier answer. |
| `pr_next_line` | Recall a later answer. |
| `pr_delete_previous_character` | Delete the previous character. |
| `pr_delete_next_character` | Delete the next character. |
| `pr_delete_previous_word` | Delete the previous word. |
| `pr_delete_next_word` | Delete the next word. |
| `pr_copy_or_abort` | Copy what's selected in the answer, or with nothing selected cancel the question. |
| `pr_kill_to_beginning_of_line` | Delete back to the start. |
| `pr_add_text_before_cursor` | Put in the saved text. |
| `pr_paste_copied` | Put in the saved text, without its line breaks unless it's to search for or replace. |
| `pr_special_character` | Type the next key as it is. |
| `pr_complete` | Complete the answer: with the file or answer selected in the list, or else the first that begins what's typed, a folder then being listed. Where several can be named, select the file instead, or unselect it, as Ctrl+click does, the next name starting after it. Without a list, type a tab. |
| `pr_undo` | Take back the last change to the answer: characters typed in a row are one. |
| `pr_redo` | Put back the change last taken back. |
| `pr_read_from_user` | In a keyboard macro: you type the answer. |

## In query replace

Zilch uses key map 4 during a query replace; these commands work only there. Any key not bound stops it.

| Command | Description |
|---|---|
| `sr_replace` | Replace this one and go on. |
| `sr_no_replace` | Leave this one and go on. |
| `sr_replace_all` | Replace this one and all the rest. |
| `sr_replace_and_stop` | Replace this one and stop. |
| `sr_return_here` | Come back here at the end. |
| `sr_undo` | Undo the last one replaced, and ask about it again. |
| `sr_redo` | Replace again the last one undone, and go on. |
| `sr_scroll_one_line_down` | Scroll the text down one line. |
| `sr_scroll_one_line_up` | Scroll the text up one line. |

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
