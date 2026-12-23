# Every command and its keys: og-zilch, new and VS Code

Made on 2026-12-16 from `og-zilch.md`, `new.md` and `reference.md` as they were then, and VS Code 1.149's own list of default keys for Windows. What each command does is in [`reference.md`](reference.md).

- **–**: no key, or nothing like it in VS Code. **≈**: the nearest thing in VS Code, not the same.
- A letter on its own, such as `wn`, is typed as it is. Keys after `insert:`, `overstrike:` or `readonly:` work only in that mode; otherwise they work in the set's main mode, and perhaps others.
- VS Code on Linux differs in these rows: exit is `Ctrl+Q` too, back is `Ctrl+Alt+-`, and there's no key to save all, and no `Ctrl+Insert` or `Shift+Delete`. On a Mac most keys use Cmd.
- "The bar" is a window's status bar.

## Moving the cursor

"Selects" says how to extend the selection with the same movement:

- **Shift**: hold Shift with the key. Where only some of the keys can, they're named.
- **other key**: there's a key, but not Shift with this one.
- **no**: Zilch has a `select_` command for it, but this set gives it no key. For VS Code, just that there's no key.
- **no select version**: Zilch has no `select_` command for it, so no set can give it a key.
- **–**: the set has no key for the movement either, or the command doesn't move the cursor (scrolling, saving the location).

| Command | og-zilch | Selects | new | Selects | VS Code | Selects |
|---|---|---|---|---|---|---|
| previous_character | `h`, `Left`; insert/overstrike: `Ctrl+H` | **Shift**, with `Left` | `Left` | **Shift** | `Left` | **Shift** |
| next_character | `l`, `Right`; insert/overstrike: `Ctrl+L` | **Shift**, with `Right` | `Right` | **Shift** | `Right` | **Shift** |
| previous_line | `k`; insert: `Ctrl+K` | no | – | – | – | – |
| next_line | `j`; insert: `Ctrl+J` | no | – | – | – | – |
| previous_line_and_hug_column | `i`, `Up`; overstrike: `Ctrl+K` | **Shift**, with `Up` | `Up` | **Shift** | `Up` | **Shift** |
| next_line_and_hug_column | `u`, `Down`; overstrike: `Ctrl+J` | **Shift**, with `Down` | `Down` | **Shift** | `Down` | **Shift** |
| previous_word | `o`, `Ctrl+Left`; insert: `Ctrl+T` | **Shift**, with `Ctrl+Left` | `Ctrl+Left` | **Shift** | `Ctrl+Left` | **Shift** |
| next_word | `p`, `Ctrl+Right`; insert: `Ctrl+P` | **Shift**, with `Ctrl+Right` | `Ctrl+Right` | **Shift** | `Ctrl+Right` | **Shift** |
| previous_section | `f` | no | `Alt+<` | other key: `Ctrl+Shift+Up` | ≈ `Ctrl+Shift+O` (pick a symbol) | no |
| next_section | `v` | no | `Alt+>` | other key: `Ctrl+Shift+Down` | ≈ `Ctrl+Shift+O` (pick a symbol) | no |
| ends_of_line | `m` | no | – | – | – | – |
| beginning_of_line | – | – | – | – | – | – |
| beginning_of_text_or_line | `Home` | **Shift** | `Home` | **Shift** | `Home` | **Shift** |
| end_of_line | `End` | **Shift** | `End` | **Shift** | `End` | **Shift** |
| goto_beginning_of_file | `t`, `Ctrl+Home` | **Shift**, with `Ctrl+Home` | `Ctrl+Home` | **Shift** | `Ctrl+Home` | **Shift** |
| goto_last_lines_of_file | `e` | no | – | – | – | – |
| goto_end_of_file | `Ctrl+End` | **Shift** | `Ctrl+End` | **Shift** | `Ctrl+End` | **Shift** |
| goto_line | `Alt+G` | no select version | `Ctrl+G` | no select version | `Ctrl+G` | no |
| previous_screen | `y` | no | – | – | – | – |
| next_screen | `n` | no | – | – | – | – |
| page_up | `Page Up` | **Shift** | `Page Up` | **Shift** | `Page Up` | **Shift** |
| page_down | `Page Down` | **Shift** | `Page Down` | **Shift** | `Page Down` | **Shift** |
| previous_half_screen | `g` | no | – | – | – | – |
| next_half_screen | `b` | no | – | – | – | – |
| scroll_one_line_down | `Ctrl+K`, `Ctrl+Up` | – | `Ctrl+Up` | – | `Ctrl+Up` | – |
| scroll_one_line_up | `Ctrl+J`, `Ctrl+Down` | – | `Ctrl+Down` | – | `Ctrl+Down` | – |
| beginning_of_window | `wt` | no | `Ctrl+Alt+Z m t` | no | – | – |
| save_location | `=` | – | `Alt+=` | – | – | – |
| goto_save_location | `^` | no select version | `Alt+^` | no select version | ≈ `Alt+Left` (back to where you were) | no |
| exchange_dot_and_save_location | `*` | no select version | `Alt+*` | no select version | – | – |

### What doesn't pair up

**Orphans: a key that selects, but isn't Shift with the key that moves**

- og-zilch: none.
- new: select_previous_section (`Ctrl+Shift+Up`, where previous_section is `Alt+<`), select_next_section (`Ctrl+Shift+Down`, where next_section is `Alt+>`). The moving keys already need Shift to type, so Shift can't be added to them. It also means `Ctrl+Up` scrolls but `Ctrl+Shift+Up` selects by sections, and the same for Down.
- VS Code has a pair like that too: on Windows `Ctrl+Up` scrolls, but `Ctrl+Shift+Up` selects a line up, as `Shift+Up` does.

**A key that moves, but none that selects the same way**

- og-zilch (11): previous_line, next_line, previous_section, next_section, ends_of_line, goto_last_lines_of_file, previous_screen, next_screen, previous_half_screen, next_half_screen, beginning_of_window. They're all on letters, which do the same with Shift as without.
- new (1): beginning_of_window.

**Movements new has no key for, so none to select with either** (9): previous_line, next_line, ends_of_line, beginning_of_line, goto_last_lines_of_file, previous_screen, next_screen, previous_half_screen, next_half_screen.

**Selecting that has no movement to go with it**

- Zilch: select_all; and with the mouse, select_word, select_line and select_to_pointer. There's no key for selecting the word or the line at the cursor.
- VS Code: `Ctrl+A`, `Ctrl+L` (the line, then the next), `Ctrl+D` (the word, then its next match), `Ctrl+Shift+L` (every match), `Shift+Alt+Right` and `Shift+Alt+Left` (more or less of the code around the cursor), and `Ctrl+Shift+Alt` with the arrows (a column).

**Movements with no select version**: goto_line, goto_save_location and exchange_dot_and_save_location. A search selects what it finds.

## Selecting

Selecting by moving is in the table above; these are the rest. Selecting with the mouse is under *The mouse*.

| Command | og-zilch | new | VS Code |
|---|---|---|---|
| select_all | `Alt+A` | `Ctrl+A` | `Ctrl+A` |
| end_selection | – | – | `Esc` |
| end_selection_or_close | – | `Esc` | `Esc` |
| copy | `Ctrl+C` | `Ctrl+C` | `Ctrl+C`, `Ctrl+Insert` |
| cut | `Ctrl+X` | `Ctrl+X` | `Ctrl+X`, `Shift+Delete` |
| paste_copied | – | `Ctrl+V` | `Ctrl+V`, `Shift+Insert` |
| clipboard_may_be_stale | – | terminal loses focus | – |

## Regions

| Command | og-zilch | new | VS Code |
|---|---|---|---|
| set_mark1 | `<`, `,` | – | ≈ `Ctrl+K Ctrl+B` (selection anchor) |
| set_mark2 | `>`, `.` | – | ≈ `Ctrl+K Ctrl+K` (select from the anchor) |
| save_text | `s` | – | ≈ `Ctrl+C` (the selection) |
| extract_text | `Ctrl+E` | – | ≈ `Ctrl+X` (the selection) |
| delete_text | `Ctrl+D` | – | ≈ `Delete` (the selection) |
| add_text_after_cursor | `Ctrl+A` | – | ≈ `Ctrl+V` |
| add_text_before_cursor | insert: `Ctrl+A` | – | ≈ `Ctrl+V` |
| write_text | `Ctrl+P` | `Ctrl+Alt+F m w` | – |
| change_case | `x^` | `Ctrl+Alt+F m ^` | – |
| toggle_buffer_case | `w^` | `Ctrl+Alt+F ^` | – |

## Searching

| Command | og-zilch | new | VS Code |
|---|---|---|---|
| search_forward | `/` | `Ctrl+F` | `Ctrl+F` |
| search_reverse | `\` | `Alt+\` | ≈ `Shift+F3` (after `Ctrl+F`) |
| query_replace_string | `c` | `Ctrl+R`, `Alt+%` | `Ctrl+H` |
| *macro:* search forward again | `F2` | `F3` | `F3` |
| *macro:* search backward again | `F1` | – | `Shift+F3` |

## In query replace

| Command | og-zilch | new | VS Code |
|---|---|---|---|
| sr_replace | `Space`, `y` | `Space`, `y` | `Return` |
| sr_no_replace | `n` | `n` | `F3` |
| sr_replace_all | `!` | `!` | `Ctrl+Alt+Return` |
| sr_replace_and_stop | `.` | `.` | – |
| sr_return_here | `=` | `=` | – |
| sr_scroll_one_line_down | `Ctrl+K`, `Ctrl+Up` | `Ctrl+K`, `Ctrl+Up` | – |
| sr_scroll_one_line_up | `Ctrl+J`, `Ctrl+Down` | `Ctrl+J`, `Ctrl+Down` | – |

## Typing

| Command | og-zilch | new | VS Code |
|---|---|---|---|
| in_self_insert | insert: any character | any character | any character |
| paste | terminal's paste | terminal's paste | `Ctrl+V`, `Shift+Insert` |
| overstrike | overstrike: any character | – | – |
| paste_over | overstrike: terminal's paste | – | – |
| newline | insert/overstrike: `Return`, `Shift+Return` | – | – |
| newline_and_indent | – | `Return`, `Shift+Return` | `Return` |
| overstrike_tab | overstrike: `Tab` | – | – |
| tab_to_indent | insert: `Tab` | `Tab` | `Tab` |
| get_mapping | insert: `\` | – | ≈ `Tab` (after typing a snippet's name) |

## Deleting and undoing

| Command | og-zilch | new | VS Code |
|---|---|---|---|
| delete_previous_character | insert/overstrike: `Backspace`, `Shift+Backspace` | `Backspace`, `Shift+Backspace` | `Backspace`, `Shift+Backspace` |
| delete_next_character | insert/overstrike: `Delete` | `Delete` | `Delete` |
| delete_previous_word | insert/overstrike: `F3`, `Alt+Backspace`, `Ctrl+Backspace` | `Ctrl+Backspace`, `Alt+Backspace`, `Ctrl+H` | `Ctrl+Backspace` |
| delete_next_word | insert/overstrike: `F4`, `Alt+Delete`, `Ctrl+Delete` | `Ctrl+Delete`, `Alt+Delete` | `Ctrl+Delete` |
| in_delete_white_space | insert: `Ctrl+F` | – | – |
| kill_to_beginning_of_line | insert: `Ctrl+U` | – | – (Mac: `Cmd+Backspace`) |
| kill_through_end_of_line | `Ctrl+U` | – | – |
| kill_to_end_of_line | – | – | – (Mac: `Ctrl+K`) |
| add_kill_after_cursor | `Ctrl+R` | – | – |
| add_kill_before_cursor | insert: `Ctrl+R` | – | – |
| delete_line | – | `Ctrl+D`, `Ctrl+Shift+K` | `Ctrl+Shift+K` |
| move_lines_up | `Alt+Up`, `Alt+Shift+Up` | `Alt+Up`, `Alt+Shift+Up` | `Alt+Up` |
| move_lines_down | `Alt+Down`, `Alt+Shift+Down` | `Alt+Down`, `Alt+Shift+Down` | `Alt+Down` |
| toggle_comment | `Alt+/`, `Ctrl+/`, `Ctrl+_` | `Ctrl+/`, `Ctrl+_`, `Alt+/` | `Ctrl+/` |
| undo | `Ctrl+Z` | `Ctrl+Z` | `Ctrl+Z` |
| redo | `Ctrl+Y`, `Ctrl+Shift+Z` | `Ctrl+Y`, `Ctrl+Shift+Z` | `Ctrl+Y`, `Ctrl+Shift+Z` |
| *macro:* the same two word deletes from control mode | `F3`, `F4`, `Alt+Backspace`, `Ctrl+Backspace`, `Alt+Delete`, `Ctrl+Delete` | – | – |

## Indenting

| Command | og-zilch | new | VS Code |
|---|---|---|---|
| indent_line | `Ctrl+B` | – | `Ctrl+]` |
| exdent_line | `Ctrl+V`, `Shift+Tab` | – | `Ctrl+[` |
| in_increase_indent | insert: `Ctrl+E` | – | `Ctrl+]` |
| exdent_line_in_place | insert/overstrike: `Shift+Tab` | `Shift+Tab` | `Shift+Tab` |
| in_decrease_indent | insert: `Ctrl+W` | – | `Ctrl+[` |
| get_current_indent | `Tab` | – | – |
| set_indent_at_current_column | insert: `Ctrl+D` | – | – |

## Files

| Command | og-zilch | new | VS Code |
|---|---|---|---|
| write_current_buffer | `Ctrl+T`, `Ctrl+S` | `Ctrl+S` | `Ctrl+S` |
| write_all_modified_files | `wa` | `Ctrl+Alt+Z a` | `Ctrl+K S` |
| write_named_file | `ww` | `Ctrl+Alt+F a` | `Ctrl+Shift+S` |
| visit_file | `wv` | `Ctrl+O` | `Ctrl+O` |
| change_file | `wc` | `Ctrl+Alt+F c` | ≈ `Ctrl+P` (find a file by name) |
| read_named_file | `wr` | `Ctrl+Alt+F r` | – |
| insert_named_file | `wi` | `Ctrl+Alt+F i` | – |
| checkpoint_modified_files | `!` | `Alt+!` | – |
| exit | `Return` | `Ctrl+Q` | `Alt+F4` |
| write_all_modified_files_and_exit | `Ctrl+Q` | – | – |

## Buffers

| Command | og-zilch | new | VS Code |
|---|---|---|---|
| list_buffers | `wl` | `Ctrl+P` | `Ctrl+K Ctrl+P` |
| visit_buffer | `wb` | `Ctrl+Alt+W b` | – |
| change_buffer | `wx` | `Ctrl+Alt+F x` | ≈ `Ctrl+Tab` (recent tabs) |
| change_mappings | `wm` | `Ctrl+Alt+F l` | `Ctrl+K M` |
| preview | `xp` | `Ctrl+Alt+F p` | `Ctrl+Shift+V`, `Ctrl+K V` |
| toggle_wrap | `wu` | `Ctrl+Alt+F w` | `Alt+Z` |
| toggle_line_numbers | `wk` | `Ctrl+Alt+Z n` | – |
| display_window_status | `%` | – | – |

## Windows

| Command | og-zilch | new | VS Code |
|---|---|---|---|
| split_window | `wh` | `Ctrl+Alt+W s`, — on the bar twice | ≈ `Ctrl+\` (side by side) |
| delete_window | `wd` | `Ctrl+Alt+P d` | `Ctrl+W` |
| delete_other_windows | `wo` | `Ctrl+Alt+W o` | – |
| previous_window | `wp` | `Alt+Shift+P`, `Ctrl+Alt+W p` | ≈ `Ctrl+K Ctrl+Up` (the one above) |
| next_window | `wn` | `Alt+Shift+N`, `Ctrl+Alt+W n` | ≈ `Ctrl+K Ctrl+Down` (the one below) |
| enlarge_window | `we` | `Alt+Shift+E`, `Ctrl+Alt+W +` | – |
| shrink_window | `ws` | `Alt+Shift+S`, `Ctrl+Alt+W -` | – |
| fill_window | `wf` | `Ctrl+Alt+W f` | – |
| toggle_fill_window | double-click on the bar | double-click on the bar, + on the bar | ≈ `Ctrl+K Ctrl+M` (maximise, or put back) |
| equalize_windows | `wq` | `Ctrl+Alt+W =` | `Ctrl+K =` |
| set_minimum_pushed_size_of_window | `w#` | `Ctrl+Alt+W #` | – |
| next_pane | `w>` | `Ctrl+Alt+P n` | ≈ `Ctrl+K Ctrl+Right` (the group on the right) |
| previous_pane | `w<` | `Ctrl+Alt+P p` | ≈ `Ctrl+K Ctrl+Left` (the group on the left) |
| enlarge_pane | – | `Ctrl+Alt+P +` | – |
| shrink_pane | – | `Ctrl+Alt+P -` | – |
| fill_pane | – | `Ctrl+Alt+P f` | – |
| equalize_panes | – | `Ctrl+Alt+P =` | ≈ `Ctrl+K =` |
| set_minimum_pushed_size_of_pane | – | `Ctrl+Alt+P #` | – |

## Pages

| Command | og-zilch | new | VS Code |
|---|---|---|---|
| next_page | `+` | `Alt++` | ≈ `Ctrl+Page Down` (next tab) |
| previous_page | `-` | `Alt+-` | ≈ `Ctrl+Page Up` (previous tab) |
| switch_to_page | `#` | `Alt+#` | ≈ `Alt+1` (tab 1; to `Alt+9`) |

## The mouse

| Command | og-zilch | new | VS Code |
|---|---|---|---|
| move_to_pointer | click | click | click |
| select_to_pointer | drag, Shift+click, Shift+drag | drag, Shift+click, Shift+drag | drag, Shift+click |
| select_word | double-click | double-click | double-click |
| select_line | triple-click | triple-click | triple-click, `Ctrl+L` |
| switch_to_window_at_pointer | click on the bar | click on the bar | – |
| delete_window_at_pointer | × on the bar | × on the bar | × on the tab, or middle-click it |
| move_mode_line | drag the bar | drag the bar | drag the border |
| scroll_up_at_pointer | wheel up, wheel up on the bar | wheel up, wheel up on the bar | wheel up |
| scroll_down_at_pointer | wheel down, wheel down on the bar | wheel down, wheel down on the bar | wheel down |

## Keyboard macros

| Command | og-zilch | new | VS Code |
|---|---|---|---|
| start_remembering | `[` | `Ctrl+Alt+Z m [` | – |
| stop_remembering | `]`; insert/overstrike: `Ctrl+]` | `Ctrl+Alt+Z m ]` | – |
| udk_0 | `xm`, `x0` | `F4`, `Ctrl+Alt+Z m 0` | – |
| udk_1 to 9 | `x1` to `x9` | `Ctrl+Alt+Z m 1` to `9` | – |
| udk_replace_1 to 9 | `xr1` to `xr9` | `Ctrl+Alt+Z m r 1` to `9` | – |
| udk_replace_0 | – | – | – |
| write_macros | `xw` | `Ctrl+Alt+Z m w` | – |
| read_macros | `xg` | `Ctrl+Alt+Z m g` | – |

## Key maps

| Command | og-zilch | new | VS Code |
|---|---|---|---|
| enter_insert_mode | `Esc`, `` ` ``, `Insert` | – | – |
| delete_and_enter_insert_mode | `Backspace` | – | – |
| delete_next_character_and_enter_insert_mode | `Delete` | – | – |
| delete_white_space | `Ctrl+F` | – | – |
| exit_insert_mode | insert: `Esc`, `` ` `` | – | ≈ `Tab` (to a template's next part) |
| exit_insert_mode_without_popping_mappings | insert: `Ctrl+Q`, leaving the window | – | – |
| enter_overstrike_mode | `~` | – | `Insert` |
| exit_overstrike_mode | overstrike: `Esc`, `` ` ``, `Ctrl+Q`, leaving the window | – | `Insert` |
| enter_readonly_mode | `xv` | `Ctrl+Alt+F o` | – |
| exit_readonly_mode | readonly: `xv` | readonly: `Ctrl+Alt+F o` | – |
| close_view | readonly: `q` | readonly: `q` | – |
| leave_view | – | readonly: `Return`, `Shift+Return` | – |
| leave_view_or_exit | readonly: `Return` | – | – |
| say_readonly | – | readonly: typing and editing keys | – |
| mode_0 to mode_10 | – | – | – |
| *macro:* insert mode, typing a space first | `Space` | – | – |
| *macro:* overstrike mode from insert mode, and back | insert/overstrike: `Insert` | – | `Insert` |

## Other

| Command | og-zilch | new | VS Code |
|---|---|---|---|
| execute_dcl_command | `x$`, `xdcl` | – (`^J`, the Session log's shell) | ≈ `` Ctrl+` `` (terminal panel) |
| enter_dcl | `$`, `dcl` | `Alt+$` | ≈ `` Ctrl+` `` (terminal panel) |
| enter_calc_mode | `xc` | `Ctrl+Alt+Z c` | – |
| repeat_count | `0-9` | `Alt+0 to Alt+9` | – |
| interrupt | `Ctrl+C` | `Ctrl+C` | – |
| redraw | `r` | `Ctrl+L`, `Alt+R` | – |
| help | `?` | `F1`, `Alt+?` | ≈ `Ctrl+K Ctrl+S` (list of shortcuts) |
| *key map setting:* then a key: that key with Alt, or its menu | – | `Alt+C`, ≡ on the bar | ≈ `F1`, `Ctrl+Shift+P` (command palette) |
| *key map setting:* then a key: that key with Ctrl, or its menu | – | `Ctrl+Alt+C` | ≈ `F1`, `Ctrl+Shift+P` (command palette) |

## At a prompt

VS Code's boxes take the usual editing keys; it has no separate commands for them.

| Command | og-zilch | new | VS Code |
|---|---|---|---|
| pr_self_insert | any character | any character | – |
| pr_paste | terminal's paste | terminal's paste | – |
| exit_prompt_mode | `Return`, `Shift+Return` | `Return`, `Shift+Return` | – |
| pr_abort | `Ctrl+G`, `Esc` | `Esc` | – |
| pr_previous_character | `Ctrl+D`, `Left` | `Ctrl+D`, `Left` | – |
| pr_next_character | `Ctrl+F`, `Right` | `Ctrl+F`, `Right` | – |
| pr_previous_word | `Ctrl+Left` | `Ctrl+Left` | – |
| pr_next_word | `Ctrl+Right` | `Ctrl+Right` | – |
| pr_beginning_of_line | `Ctrl+H`, `Home` | `Home` | – |
| pr_end_of_line | `Ctrl+E`, `End` | `Ctrl+E`, `End` | – |
| pr_previous_line | `Ctrl+B`, `Up` | `Up` | – |
| pr_next_line | `Down` | `Down` | – |
| pr_delete_previous_character | `Backspace`, `Shift+Backspace` | `Backspace`, `Shift+Backspace` | – |
| pr_delete_next_character | `Delete` | `Delete` | – |
| pr_delete_previous_word | `Alt+Backspace`, `Ctrl+Backspace` | `Alt+Backspace`, `Ctrl+Backspace`, `Ctrl+H` | – |
| pr_delete_next_word | `Alt+Delete`, `Ctrl+Delete` | `Alt+Delete`, `Ctrl+Delete` | – |
| pr_kill_to_beginning_of_line | `Ctrl+U` | `Ctrl+U` | – |
| pr_add_text_before_cursor | `Ctrl+A` | `Ctrl+A` | – |
| pr_paste_copied | – | `Ctrl+V` | – |
| pr_special_character | `\` | `\` | – |
| pr_read_from_user | `Ctrl+Space`, `Ctrl+Shift+2` | `Ctrl+Space`, `Ctrl+Shift+2` | – |

## In the calculator

| Command | og-zilch | new | VS Code |
|---|---|---|---|
| calc_digit | `0-9`, `.` | `0-9`, `.` | – |
| calc_enter | `Return` | `Return` | – |
| calc_plus | `+` | `+` | – |
| calc_minus | `-` | `-` | – |
| calc_mult | `*` | `*` | – |
| calc_divide | `/` | `/` | – |
| calc_chs | `~` | `~` | – |
| calc_invert | `i` | `i` | – |
| calc_store | `s` | `s` | – |
| calc_recall | `m` | `m` | – |
| calc_switch | `w` | `w` | – |
| calc_roll_down | `r` | `r` | – |
| calc_clear | `c` | `c` | – |
| calc_exit | `Ctrl+Q`, `` ` ``, `Esc` | `Ctrl+Q`, `` ` ``, `Esc` | – |
