# Every command and its keys: og-zilch, new and VS Code

*Since then (2026-12-26): `new` became `default`, Zilch's only built-in set, and `og-zilch` went; it's in git up to the tag `og-zilch-last` (`git show og-zilch-last:bindings/og-zilch.md`). On 2026-12-27 most of the commands only `og-zilch` bound went too: overstrike mode, the kill buffer and the region's Save keys, the original's search and query replace, the prompt's own editing keys, the shell commands and a few more (`architecture-plan.md`, backlog 41). Their rows here are as they were.*

Made on 2026-12-16, its searching and prompts updated on 2026-12-26, from `og-zilch.md`, `new.md` and `reference.md` as they were then, and VS Code 1.149's own list of default keys for Windows. What each command does is in [`reference.md`](reference.md).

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
- new: none since 2026-12-28, when previous_section and next_section moved to `Ctrl+Alt+,` and `Ctrl+Alt+.` (and `Alt+,` and `Alt+.`, for terminals that drop the Ctrl), so that `Alt+<` and `Alt+>`, Shift with those, select. Before, they were `Alt+<` and `Alt+>`, which already need Shift to type, and selecting was only `Ctrl+Shift+Up` and `Ctrl+Shift+Down`, which are still bound: so `Ctrl+Up` scrolls but `Ctrl+Shift+Up` selects by sections, and the same for Down.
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
| search_forward | `/` | – (the find box) | – |
| search_reverse | `\` | – (the find box) | – |
| query_replace_string | `c` | – (the find box's replace row) | – |
| find | – | `Ctrl+F` | `Ctrl+F` |
| find_previous | – | `Ctrl+R` | ≈ `Shift+F3` (after `Ctrl+F`) |
| search_again | – (`F2` forward, `F1` backward: macros) | `F3`, the way the last search went | `F3` |

## In query replace

`new` has no query replace: its find box replaces.

| Command | og-zilch | new | VS Code |
|---|---|---|---|
| sr_replace | `Space`, `y` | – | – |
| sr_no_replace | `n` | – | – |
| sr_replace_all | `!` | – | – |
| sr_replace_and_stop | `.` | – | – |
| sr_return_here | `=` | – | – |
| sr_scroll_one_line_down | `Ctrl+K`, `Ctrl+Up` | – | – |
| sr_scroll_one_line_up | `Ctrl+J`, `Ctrl+Down` | – | – |

## In the find box

Only `new` has it. In both, `Enter` in the find field goes to the next match, and in the replace field replaces the one selected and goes on.

| Command | og-zilch | new | VS Code |
|---|---|---|---|
| find | – | `Ctrl+F`: the next match, the way forward | `Enter`, `F3` |
| find_previous | – | `Ctrl+R`: the one before, the way back | `Shift+Enter`, `Shift+F3` |
| find_skip | – | `Alt+N`, in the replace field | ≈ `Enter` in the find field |
| find_replace_all | – | `Alt+Enter`, `Ctrl+Alt+Enter`, in the replace field | `Ctrl+Alt+Enter` |
| find_other_field | – | `Tab`, `Shift+Tab` | `Tab`, `Shift+Tab` |
| find_match_case | – | `Alt+C` | `Alt+C` |
| find_whole_word | – | `Alt+O`, `Alt+W` | `Alt+W` |
| find_regex | – | `Alt+X`, `Alt+R` | `Alt+R` |
| find_in_selection | – | `Alt+L` | `Alt+L` |
| find_keep_case | – | `Alt+P` | `Alt+P` |
| find_come_back_here | – (`=` in query replace) | `Ctrl+\` | – |

## At a prompt

VS Code's boxes take the usual editing keys; it has no separate commands for them. Nor, now, does `new`: an answer takes the text's own commands, on the same keys as in the text, `–` below, from the Typing, Moving and Selecting sections: `Left`, `Right`, the word keys, `Home`, `End`, `Backspace`, `Delete`, `Ctrl+D` (delete_line: all of it), `Ctrl+K`, `Ctrl+U`, Shift with those to select, `Ctrl+A` (select_all), `Ctrl+X` (cut). Control keys bound to nothing ring the bell rather than type themselves.

| Command | og-zilch | new | VS Code |
|---|---|---|---|
| pr_self_insert | any character | any printable character (`\n` a line break) | – |
| pr_paste | terminal's paste | terminal's paste | – |
| exit_prompt_mode | `Enter`, `Shift+Enter` | `Enter`, `Shift+Enter` | – |
| pr_abort | `Ctrl+G`, `Esc` | `Esc` | – |
| pr_copy_or_abort | – | `Ctrl+C` (copies what's selected, or cancels) | – |
| pr_previous_character | `Ctrl+D`, `Left` | – | – |
| pr_next_character | `Ctrl+F`, `Right` | – | – |
| pr_previous_word | `Ctrl+Left` | – | – |
| pr_next_word | `Ctrl+Right` | – | – |
| pr_beginning_of_line | `Ctrl+H`, `Home` | – | – |
| pr_end_of_line | `Ctrl+E`, `End` | – | – |
| pr_previous_line | `Ctrl+B`, `Up` | `Up` | – |
| pr_next_line | `Down` | `Down` | – |
| pr_delete_previous_character | `Backspace`, `Shift+Backspace` | – | – |
| pr_delete_next_character | `Delete` | – | – |
| pr_delete_previous_word | `Alt+Backspace`, `Ctrl+Backspace` | – | – |
| pr_delete_next_word | `Alt+Delete`, `Ctrl+Delete` | – | – |
| pr_kill_to_beginning_of_line | `Ctrl+U` | – | – |
| pr_add_text_before_cursor | `Ctrl+A` | – | – |
| pr_paste_copied | – | `Ctrl+V` | – |
| pr_special_character | `\` | `\` | – |
| pr_read_from_user | `Ctrl+Space`, `Ctrl+Shift+2` | – (`\@`) | – |

## In the calculator

| Command | og-zilch | new | VS Code |
|---|---|---|---|
| calc_digit | `0-9`, `.` | `0-9`, `.` | – |
| calc_enter | `Enter` | `Enter` | – |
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
