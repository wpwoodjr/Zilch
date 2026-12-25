%define 0 control write indicator= insert=nosplit exit=previous cursor=default
%define 1 insert write indicator=I insert=split exit=control cursor=default
%define 2 overstrike write indicator=O insert=nosplit exit=control cursor=default
%define 3 prompt
%define 4 change
%define 5 readonly nowrite indicator=R insert=nosplit exit=previous cursor=default
%define 6 calc
%define 8 view views indicator=R insert=nosplit exit=previous cursor=default
%define 10 running
%mode control

# Zilch keys

Type `q` or Return to leave this help. Move around it with the usual keys; `/` searches it.

Control mode moves the cursor and runs commands; insert mode types text. A number typed first repeats a command that many times; `^C` stops a long repeat or keyboard macro. These are Zilch's default keys (the `default` bindings): for now the original Zilch's (`og-zilch`), but with `^V` to paste, `^H` to delete a word and `Esc` to abort a prompt. Commands with no key are listed at the end, by the name a bindings file of your own would use for them.

## On a Mac

Alt is the Option key. The Mac's own Terminal needs some settings before all the keys here reach Zilch. In Terminal > Settings > Profiles, choose your profile, then Keyboard:

- Turn on "Use Option as Meta key", or Option with a letter, digit or symbol types another symbol instead.
- Turn on "Scroll alternate screen", or Home, End, Page Up and Page Down do nothing.
- Add these keys with the `+` button, each with the action Send Text:

// From keys-mac-meta-noscroll.md and keys-mac.md: what Terminal sends for these
// without the settings is the key without Shift or Ctrl, another key, or nothing.
| Key | Modifier | Text | For |
|---|---|---|---|
| Cursor Up | Shift | `\033[1;2A` | Selecting up a line |
| Cursor Down | Shift | `\033[1;2B` | Selecting down a line |
| Home | Shift | `\033[1;2H` | Selecting to the start of the line |
| End | Shift | `\033[1;2F` | Selecting to the end of the line |
| Page Up | Shift | `\033[5;2~` | Selecting up a window's height |
| Page Down | Shift | `\033[6;2~` | Selecting down a window's height |
| Home | Control | `\033[1;5H` | The top of the file |
| End | Control | `\033[1;5F` | The end of the file |

macOS keeps Ctrl with the arrow keys for Mission Control. Option+Left and Option+Right move by words without them, and with Shift select; for Ctrl+Up and Ctrl+Down to scroll, turn off Mission Control's shortcuts in System Settings > Keyboard > Keyboard Shortcuts. `zilch --test-keys FILE` shows which keys arrive.

## Moving the cursor

%mode control readonly view

| | |
|---|---|
| {{previous_character h <Left>}} | |
| {{next_character l <Right>}} | |
| {{previous_line k}} | |
| {{next_line j}} | |
| {{previous_line_and_hug_column i <Up>}} | |
| {{next_line_and_hug_column u <Down>}} | |
// The Mac's Terminal sends Option+Left and Option+Right as Alt+B and Alt+F, and
// nothing for Ctrl+Left and Ctrl+Right.
| {{previous_word o <C-Left> <A-Left> <A-b>}} | |
| {{next_word p <C-Right> <A-Right> <A-f>}} | |
| {{previous_section f}} | |
| {{next_section v}} | |
| {{ends_of_line m}} | |
| {{beginning_of_text_or_line <Home>}} | |
| {{end_of_line <End>}} | |
| {{goto_beginning_of_file t <C-Home>}} | |
| {{goto_last_lines_of_file e}} | |
| {{goto_end_of_file <C-End>}} | |
| {{previous_screen y}} | |
| {{next_screen n}} | |
| {{page_up <PageUp>}} | |
| {{page_down <PageDown>}} | |
| {{previous_half_screen g}} | |
| {{next_half_screen b}} | |
| {{scroll_one_line_down ^K <C-Up>}} | |
| {{scroll_one_line_up ^J <C-Down>}} | |
| {{goto_line <A-g>}} | |
| {{beginning_of_window wt}} | |
| {{search_forward /}} | |
| {{search_reverse \\}} | |
| {{macro <F2> = /<Return>}} | Search forward again. |
| {{macro <F1> = \\<Return>}} | Search backward again. |
| {{save_location =}} | |
| {{goto_save_location \^}} | |
| {{exchange_dot_and_save_location *}} | |


## Changing mode

| | |
|---|---|
%mode control
| {{enter_insert_mode <Esc> ` <Insert>}} | Insert mode (and back to control mode). |
| {{macro <Space> <S-Space> = <Esc><Space>}} | Insert mode, typing a space first. |
| {{delete_and_enter_insert_mode <Backspace>}} | |
| {{delete_next_character_and_enter_insert_mode <Delete>}} | |
| {{delete_white_space ^F}} | |
| {{enter_overstrike_mode ~}} | |
| {{exit <Return>}} | |
| {{enter_readonly_mode xv}} | |
%mode readonly
| {{exit_readonly_mode xv}} | |
%mode readonly view
| {{close_view_or_exit q}} | |
| {{leave_view_or_exit <Return>}} | |
// Space pages down, as in less, and Shift+Space up, as in browsers, where
// the terminal tells it from Space (the kitty protocol, Windows).
| {{page_down <Space>}} | |
| {{page_up <S-Space>}} | |
| {{leave_view_or_write_all_and_exit ^Q}} | |
%mode control
| {{write_all_modified_files_and_exit ^Q}} | |

## Editing

| | |
|---|---|
%mode control
| {{paste <Paste>}} | |
| {{undo ^Z}} | |
| {{redo ^Y <C-S-z>}} | |
| {{query_replace_string c}} | |
| {{kill_through_end_of_line ^U}} | |
| {{add_kill_after_cursor ^R}} | |
// Many terminals send Ctrl+Backspace as ^H.
| {{macro <A-Backspace> <C-Backspace> ^H = <Esc><A-Backspace>}} | Delete the previous word, in insert mode. |
// The Mac's Terminal sends Option+Forward Delete as Alt+(.
| {{macro <A-Delete> <C-Delete> <A-(> = <Esc><A-Delete>}} | Delete the next word, in insert mode. |
%mode control readonly view
| {{set_mark1 < ,}} | |
| {{set_mark2 > .}} | |
| {{save_text s}} | |
%mode control
| {{extract_text ^E}} | |
| {{delete_text ^D}} | |
| {{add_text_after_cursor ^A}} | |
%mode control readonly view
| {{write_text ^P}} | |
%mode control
| {{change_case x\^}} | |
| {{toggle_buffer_case w\^}} | |
%mode control readonly
| {{change_mappings wm}} | |
| {{preview xp}} | Open a preview of a Markdown file beside it, in a pane, and go to it, or close it. In it, `Return` goes to the same place in the file and `q` closes it; in the file, it follows the cursor. |
%mode control
| {{indent_line ^B}} | |
| {{exdent_line <S-Tab>}} | |
| {{toggle_comment <A-/> <C-/> ^_}} | |
| {{move_lines_up <A-Up> <A-S-Up>}} | |
| {{move_lines_down <A-Down> <A-S-Down>}} | |
| {{get_current_indent <Tab>}} | Take the line's indentation as the indent for insert-mode `Tab`. |

## Files, windows and buffers

A buffer holds a file, or other text.

| | |
|---|---|
%mode control readonly view
| {{write_current_buffer ^S}} | |
| {{write_all_modified_files wa}} | |
| {{write_named_file ww}} | |
%mode control
| {{read_named_file wr}} | |
| {{insert_named_file wi}} | |
%mode control readonly view
| {{visit_file wv}} | |
%mode control readonly
| {{change_file wc}} | |
%mode control readonly view
| {{visit_buffer wb}} | |
%mode control readonly
| {{change_buffer wx}} | |
%mode control readonly view
| {{split_window wh}} | |
| {{delete_window wd}} | |
| {{delete_other_windows wo}} | |
| {{previous_window wp}} | |
| {{next_window wn}} | |
| {{previous_pane w\<}} | |
| {{next_pane w>}} | |
| {{enlarge_window we}} | |
| {{shrink_window ws}} | |
| {{fill_window wf}} | |
| {{equalize_windows wq}} | |
| {{set_minimum_pushed_size_of_window w\#}} | |
%mode control readonly
| {{list_buffers wl}} | |
%mode control readonly view
| {{toggle_wrap wu}} | |
| {{toggle_line_numbers wk}} | |
| {{next_page +}} | |
| {{previous_page \-}} | |
| {{switch_to_page \#}} | |
| {{display_window_status %}} | |
| {{checkpoint_modified_files !}} | |

## Keyboard macros

| | |
|---|---|
| {{start_remembering [}} | |
| {{stop_remembering ]}} | |
| {{udk_0 xm x0}} | |
| {{udk_replace_1 xr1}} {{udk_replace_2 xr2}} {{udk_replace_3 xr3}} {{udk_replace_4 xr4}} {{udk_replace_5 xr5}} {{udk_replace_6 xr6}} {{udk_replace_7 xr7}} {{udk_replace_8 xr8}} {{udk_replace_9 xr9}} | |
| {{udk_1 x1}} {{udk_2 x2}} {{udk_3 x3}} {{udk_4 x4}} {{udk_5 x5}} {{udk_6 x6}} {{udk_7 x7}} {{udk_8 x8}} {{udk_9 x9}} | |
| {{write_macros xw}} | Write all the macros to a file (`Return` for `~/.config/zilch/macros.json`, read at start-up). |
| {{read_macros xg}} | |
%mode prompt
| {{pr_read_from_user ^@ <C-S-2>}} | |

## Shell commands


| | |
|---|---|
%mode control readonly view
| {{session_shell x$ xdcl}} | |
| {{enter_dcl $ dcl}} | |
%mode control insert overstrike readonly view
| {{toggle_session_shell <A-`>}} | |

## The calculator

| | |
|---|---|
%mode control readonly view
| {{enter_calc_mode xc}} | |
%mode calc
| {{calc_digit 0-9 .}} | |
| {{calc_enter <Return>}} | |
| {{calc_plus +}} | |
| {{calc_minus \-}} | |
| {{calc_mult *}} | |
| {{calc_divide /}} | |
| {{calc_chs ~}} | |
| {{calc_invert i}} | |
| {{calc_store s}} | |
| {{calc_recall m}} | |
| {{calc_switch w}} | |
| {{calc_roll_down r}} | |
| {{calc_clear c}} | |
| {{calc_exit ^Q ` <Esc>}} | |

## Selecting

%mode control insert overstrike readonly view

Shift with a key that moves the cursor selects text, as it moves. Moving without Shift ends the selection, except that Left and Right go to its start or end. Typing, `Return` or a paste replaces it, and `Backspace` and `Delete`, alone or with Ctrl or Alt, delete it; `^Z` brings it back selected. A search selects what it finds. `Tab` in insert mode, and `^B` and `Shift+Tab`, shift its lines, and `x^` changes its case, keeping it. A selection is marks 1 and 2 too, so the region keys act on it.

| | |
|---|---|
| {{select_previous_character <S-Left>}} | |
| {{select_next_character <S-Right>}} | |
| {{select_previous_line_and_hug_column <S-Up>}} | |
| {{select_next_line_and_hug_column <S-Down>}} | |
// Ctrl+Shift+Left doesn't reach Zilch on the Pixel. The Mac's Terminal sends
// Option+Shift+Left, and Ctrl+Option+Left, as Esc then Left, which Zilch takes
// as Alt+Shift+Left on any terminal (and Right the same way).
| {{select_previous_word <C-S-Left> <A-S-Left>}} | |
| {{select_next_word <C-S-Right> <A-S-Right>}} | |
| {{select_beginning_of_text_or_line <S-Home>}} | |
| {{select_end_of_line <S-End>}} | |
| {{select_page_up <S-PageUp>}} | |
| {{select_page_down <S-PageDown>}} | |
| {{select_previous_section <C-S-Up>}} | |
| {{select_next_section <C-S-Down>}} | |
| {{select_goto_beginning_of_file <C-S-Home>}} | |
| {{select_goto_end_of_file <C-S-End>}} | |

`^C` copies the selection, or with nothing selected the line, to the system clipboard and to Zilch's `Save` buffer; `^X` cuts it, and several `^X` in a row with nothing selected collect the lines. `^V` puts in what Zilch copied, a copied line above the cursor's line; but after you've switched to another program, where you may have copied something else, it says to use the terminal's paste (`Ctrl+Shift+V`), which comes in as a paste.

| | |
|---|---|
%mode control insert overstrike readonly view
| {{select_all <A-a>}} | |
| {{copy ^C}} | |
%mode control insert overstrike
| {{cut ^X}} | |
| {{paste_copied ^V}} | Put in what was copied: at the cursor, or a copied line above the cursor's line. |
%mode control insert overstrike readonly view prompt change calc
| {{clipboard_may_be_stale <FocusLost>\|The terminal losing focus}} | So `^V` won't put in an old copy. |

## The mouse

%mode control insert overstrike readonly view

| | |
|---|---|
| {{move_to_pointer <Click>}} | |
| {{select_to_pointer <Drag> <S-Click> <S-Drag> <A-Click> <A-Drag>}} | |
| {{select_word <DoubleClick>}} | |
| {{select_line <TripleClick>}} | |
| {{switch_to_window_at_pointer <ModeLineClick>}} | |
| {{toggle_fill_window <ModeLineDoubleClick> <MaximiseClick>}} | |
%mode control
| {{enter_readonly_mode <ReadonlyClick>}} | |
%mode insert
| {{exit_insert_mode_without_popping_mappings <ReadonlyClick>}} | |
%mode overstrike
| {{exit_overstrike_mode <ReadonlyClick>}} | |
%mode readonly view
| {{exit_readonly_mode <ReadonlyClick>}} | |
%mode control insert overstrike readonly
| {{write_current_buffer <ModifiedClick>}} | |
%mode control insert overstrike readonly view
| {{split_window <SplitClick>}} | |
| {{split_pane <SplitPaneClick>}} | |
| {{equalize_windows <EqualizeClick>}} | |
| {{delete_window_at_pointer <CloseClick>}} | |
| {{move_mode_line <ModeLineDrag>}} | |
| {{move_divider <DividerDrag>}} | |
| {{scroll_up_at_pointer <WheelUp> <ModeLineWheelUp>}} | |
| {{scroll_down_at_pointer <WheelDown> <ModeLineWheelDown>}} | |

`zilch --no-mouse` leaves the mouse to the terminal. Most terminals keep Shift with the mouse for selecting text their own way, so Shift+click may not reach Zilch.

## Miscellaneous


| | |
|---|---|
%mode control readonly view
| {{repeat_count 0-9}} | |
| {{redraw r}} | |
| {{help ?}} | |
%mode running
| {{interrupt ^C}} | Stop a repeat count or keyboard macro; in the Session log, stop what the shell is running. |

## Readonly mode

For looking without changing: help, previews and the buffer list are in it, and `q` or `Return` leaves them, except that in the buffer list `Return`, or a double-click, goes to that buffer, in the window already showing it, on any page, or else a new one. `xv` puts a file in it, and takes it out again; `Return` in a file exits Zilch, as in control mode. It has control mode's keys, except those that change the text. The buffer list and help leave out those that make no sense in them, for another file or buffer in their window, the buffer list, a preview, the language and leaving readonly mode.

## Insert mode

%mode insert

| | |
|---|---|
| {{in_self_insert \40-~ <NonASCII> <S-Space>\|Any character}} | |
| {{paste <Paste>}} | |
| {{write_current_buffer ^S}} | |
| {{exit_insert_mode <Esc> `}} | Back to control mode (or on to a template's next part). |
| {{exit_insert_mode_without_popping_mappings ^Q}} | Back to control mode, keeping a template's next parts for the next `Esc`. |
| {{exit_insert_mode_without_popping_mappings <LeaveWindow>\|Moving to another window}} | Back to control mode first, as the original had you do, keeping a template's next parts. |
| {{macro <Insert> = <Esc>~}} | Overstrike mode. |
| {{newline <Return> <S-Return>}} | |
| {{delete_previous_character <Backspace> <S-Backspace>}} | |
| {{delete_next_character <Delete>}} | |
| {{kill_to_beginning_of_line ^U}} | |
| {{add_kill_before_cursor ^R}} | |
| {{add_text_before_cursor ^A}} | |
| {{delete_previous_word <A-Backspace> <C-Backspace> ^H}} | |
| {{delete_next_word <A-Delete> <C-Delete> <A-(>}} | |
| {{previous_character <Left>}} | |
| {{next_character ^L <Right>}} | |
| {{previous_line ^K}} | |
| {{next_line ^J}} | |
| {{previous_line_and_hug_column <Up>}} | |
| {{next_line_and_hug_column <Down>}} | |
// Alt+B and Alt+F: Option+Left and Option+Right on the Mac, as above.
| {{previous_word ^T <C-Left> <A-Left> <A-b>}} | |
| {{next_word ^P <C-Right> <A-Right> <A-f>}} | |
| {{beginning_of_text_or_line <Home>}} | |
| {{end_of_line <End>}} | |
| {{goto_beginning_of_file <C-Home>}} | |
| {{goto_end_of_file <C-End>}} | |
| {{page_up <PageUp>}} | |
| {{page_down <PageDown>}} | |
| {{scroll_one_line_down <C-Up>}} | |
| {{scroll_one_line_up <C-Down>}} | |
| {{goto_line <A-g>}} | |
| {{macro <F1> = ^Q\\<Return>}} | Leave insert mode and search backward again. |
| {{macro <F2> = ^Q/<Return>}} | Leave insert mode and search forward again. |
| {{in_delete_white_space ^F}} | |
| {{tab_to_indent <Tab>}} | |
| {{in_decrease_indent ^W}} | |
| {{exdent_line_in_place <S-Tab>}} | |
| {{toggle_comment <A-/> <C-/> ^_}} | |
| {{move_lines_up <A-Up> <A-S-Up>}} | |
| {{move_lines_down <A-Down> <A-S-Down>}} | |
| {{in_increase_indent ^E}} | |
| {{set_indent_at_current_column ^D}} | |
| {{get_mapping \\}} | Then a key: the language's template for that key: type the first part, then `Esc` for each next part. With no template, the key as it is (`` \` `` types a backtick). `\[` is a block; `\{` a comment; `\` and `Backspace` takes out the template just inserted. |
| {{stop_remembering ^]}} | |
| {{undo ^Z}} | |
| {{redo ^Y <C-S-z>}} | |

## Overstrike mode

%mode overstrike

| | |
|---|---|
| {{overstrike \40-~ <NonASCII> <S-Space> \\\0-\177 \\<NonASCII>\|Any character}} | Typed over the character at the cursor (after `\`, any key as it is). |
| {{paste_over <Paste>}} | |
| {{write_current_buffer ^S}} | |
| {{exit_overstrike_mode <Esc> ` ^Q}} | Back to control mode. |
| {{exit_overstrike_mode <LeaveWindow>\|Moving to another window}} | Back to control mode first, as the original had you do. |
| {{macro <Insert> = <Esc><Esc>}} | Insert mode. |
| {{newline <Return> <S-Return>}} | |
| {{overstrike_tab <Tab>}} | |
| {{exdent_line_in_place <S-Tab>}} | |
| {{toggle_comment <A-/> <C-/> ^_}} | |
| {{move_lines_up <A-Up> <A-S-Up>}} | |
| {{move_lines_down <A-Down> <A-S-Down>}} | |
| {{delete_previous_character <Backspace> <S-Backspace>}} | |
| {{delete_next_character <Delete>}} | |
| {{delete_previous_word <A-Backspace> <C-Backspace> ^H}} | |
| {{delete_next_word <A-Delete> <C-Delete> <A-(>}} | |
| {{previous_character <Left>}} | |
| {{next_character ^L <Right>}} | |
| {{previous_line_and_hug_column ^K <Up>}} | |
| {{next_line_and_hug_column ^J <Down>}} | |
// Alt+B and Alt+F: Option+Left and Option+Right on the Mac, as above.
| {{previous_word <C-Left> <A-Left> <A-b>}} | |
| {{next_word <C-Right> <A-Right> <A-f>}} | |
| {{beginning_of_text_or_line <Home>}} | |
| {{end_of_line <End>}} | |
| {{goto_beginning_of_file <C-Home>}} | |
| {{goto_end_of_file <C-End>}} | |
| {{page_up <PageUp>}} | |
| {{page_down <PageDown>}} | |
| {{scroll_one_line_down <C-Up>}} | |
| {{scroll_one_line_up <C-Down>}} | |
| {{goto_line <A-g>}} | |
| {{macro <F1> = ^Q\\<Return>}} | Leave overstrike mode and search backward again. |
| {{macro <F2> = ^Q/<Return>}} | Leave overstrike mode and search forward again. |
| {{stop_remembering ^]}} | |
| {{undo ^Z}} | |
| {{redo ^Y <C-S-z>}} | |

## Prompts

What to search for or replace can be of several lines: `^J` types a line break, shown as `<newline>`.

%mode prompt

| | |
|---|---|
| {{pr_self_insert \1-\177 <NonASCII> <S-Space>\|Any character}} | |
| {{pr_paste <Paste>}} | |
// Tab completes a file's name from the list, or an answer from the menu of
// them; without either it types a tab, as the original's did everywhere.
| {{pr_complete <Tab>}} | |
| {{pr_undo ^Z}} | |
| {{pr_redo ^Y <C-S-z>}} | |
| {{exit_prompt_mode <Return> <S-Return>}} | |
| {{pr_abort <Esc> ^C}} | |
| {{pr_previous_character ^D <Left>}} | |
| {{pr_next_character ^F <Right>}} | |
// Alt+B and Alt+F: Option+Left and Option+Right on the Mac, as above.
| {{pr_previous_word <C-Left> <A-Left> <A-b>}} | |
| {{pr_next_word <C-Right> <A-Right> <A-f>}} | |
| {{pr_beginning_of_line <Home>}} | |
| {{pr_end_of_line ^E <End>}} | |
| {{pr_previous_line <Up>}} | |
| {{pr_next_line <Down>}} | |
| {{pr_delete_previous_character <Backspace> <S-Backspace>}} | |
| {{pr_delete_next_character <Delete>}} | |
| {{pr_delete_previous_word <A-Backspace> <C-Backspace> ^H}} | |
| {{pr_delete_next_word <A-Delete> <C-Delete> <A-(>}} | |
| {{pr_kill_to_beginning_of_line ^U}} | |
| {{pr_add_text_before_cursor ^A}} | |
| {{pr_paste_copied ^V}} | |
| {{pr_special_character \\}} | |

## Query replace

%mode change

| | |
|---|---|
| {{sr_replace <Space> <S-Space> y}} | |
| {{sr_no_replace n}} | |
| {{sr_replace_all !}} | |
| {{sr_replace_and_stop .}} | |
| {{sr_return_here =}} | |
| {{sr_undo ^Z}} | |
| {{sr_redo ^Y <C-S-z>}} | |
| {{sr_scroll_one_line_down ^K <C-Up>}} | |
| {{sr_scroll_one_line_up ^J <C-Down>}} | |
| Anything else | Stop. |
