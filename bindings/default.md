// Lines that start with // are comments: why a key is what it is, say. Zilch
// doesn't read them, and help leaves them out. Which keys reach Zilch on which
// terminal is in the keys-*.md files, made by `zilch --test-keys`.

%define 0 control write indicator=C insert=nosplit exit=previous cursor=default menu
%define 1 insert write indicator=I insert=nosplit line=tint exit=control cursor=blinking-bar menu
%define 3 prompt cursor=blinking-bar
%define 5 readonly nowrite indicator=R insert=nosplit exit=previous cursor=default menu
%define 6 calc
%define 8 view views indicator=R insert=nosplit exit=previous cursor=default menu
%define 10 running
%menu <SplitClick> This window
%menu <SplitPaneClick> This pane
%menu <NameClick> This {file}
%menu <MenuClick> Zilch
// The menus of the mode line's buttons, from the keyboard.
%click <A-z> <MenuClick>
%mode control insert

# Zilch keys

Type `q`, Esc or Enter to leave this help. Move around it with the usual keys; `^F` searches it.

A file starts in control mode, `C` at the start of its mode line, where letters open menus; Esc goes to insert mode, `I`, where what you type goes into the text, and back (below). Commands are on Ctrl, Alt and the other keys, and in menus. `Alt+Z` opens Zilch's menu, the `≡` button's on a mode line, which has the others first: `w` this window's, `p` this pane's and `b` this file's, the menus of the other buttons on a mode line, then `e` the Editing menu, of what's done to the text and in it, and `x` the Macros menu. In control mode the letters open them as they are, so `Alt+Z w n` and `w n` both go to the next window. Each entry has its own key beside it. Pick from a menu with its letters, the arrow keys and `Enter`, or the mouse; `Page Up` and `Page Down` go to its top and end, or by a page if it scrolls; Right goes into a menu that an entry leads to, Left back from it, another menu's key switches to it, and Esc, or Left from the first, closes it; so does a click anywhere else, which then does what it does there, unless it's on a button with no menu. With `zilch --no-popup-menu`, a menu opens only when its button is clicked, and its keys work as ever without it: `Alt+Z e u` undoes. These are Zilch's keys, the `default` bindings; the original Zilch's are in its source, `KEY1.BND`, and in the `og-zilch` bindings up to the git tag `og-zilch-last`. Commands with no key are listed at the end, by the name a bindings file of your own would use for them.

## On a Mac

Alt is the Option key. The Mac's own Terminal needs some settings before all the keys here reach Zilch. In Terminal > Settings > Profiles, choose your profile, then Keyboard:

- Turn on "Use Option as Meta key", or Option with a letter, digit or symbol types another symbol instead.
- Turn on "Scroll alternate screen", or Home, End, Page Up and Page Down do nothing.
- Add these keys with the `+` button, each with the action Send Text:

// From keys-mac-meta-noscroll.md: what Terminal sends for these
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

## On Windows

Windows takes Ctrl+Alt with a key to be AltGr, the right-hand Alt key, on keyboards that type characters with AltGr (on a German one `Ctrl+Alt+Q` types `@`), and those keys then don't reach Zilch. Here that's only `Ctrl+Alt+,` and `Ctrl+Alt+.`, which `Alt+,` and `Alt+.` do too. In Windows Terminal, turn it off for your profile in Settings > Open JSON file, by adding `"altGrAliasing": false` to it; AltGr goes on typing those characters. In the older console window it can't be turned off.

## Control mode

Files and buffers start in control mode, `C` on the mode line (`zilch --initial-edit-mode insert` starts them in insert mode). Its keys move, select, delete and the rest as in insert mode, `I`, but don't type: instead the letters open the menus, as `Alt+Z` with them does, `w` this window's, `p` this pane's, `b` this file's (for buffer), `e` Editing and `z` Zilch's, and `x` the Macros menu; digits are a repeat count, as `Alt` with a digit is everywhere, and `q` exits, as `^Q` does. Esc, `` ` `` or Insert goes to insert mode, to type (Esc ends a selection first, as it does in insert mode); so do Space, Enter, Backspace and Delete, typing a space or a line break, or deleting. Esc in insert mode comes back, once nothing is selected. Readonly mode has the menus' letters too.

%mode control

| | |
|---|---|
| {{end_selection_or_enter_insert_mode <Esc>}} | |
| {{enter_insert_mode ` <Insert>}} | |
| {{macro <Space> <S-Space> = <Insert><Space>}} | Insert mode, typing a space. |
| {{macro <Enter> <S-Enter> = <Insert><Enter>}} | Insert mode, starting a new line. |
| {{delete_and_enter_insert_mode <Backspace> <S-Backspace>}} | |
| {{delete_next_character_and_enter_insert_mode <Delete>}} | |
| {{exit q}} | Exit Zilch, as `^Q` does. |
| {{say_control_mode \42 \44-) \54 \56-/ :-< \76 \100-A C-D F-N R-V Y [-] _ a c-d f-n r-v y {-~ <NonASCII> <Tab>\|Typing}} | |
%mode control readonly view
| {{repeat_count 0-9}} | A repeat count for the next command, as `Alt` with a digit is everywhere. |
| {{macro w = <SplitClick>}} | This window's menu. |
| {{macro p = <SplitPaneClick>}} | This pane's menu. |
| {{macro b = <NameClick>}} | This file/buffer's menu. |
| {{macro e = <MenuClick>e}} | The Editing menu. |
| {{macro z = <A-z>}} | Zilch's menu. |
| {{macro x = <MenuClick>x}} | The Macros menu. |
| {{macro o = <MenuClick>o}} | The Other menu: other actions and settings. |
// The original's keys for what isn't a menu's, as Alt with them.
| {{next_page +}} | |
| {{previous_page \-}} | |
| {{switch_to_page \#}} | |
| {{save_location =}} | |
| {{exchange_dot_and_save_location *}} | |
| {{goto_save_location \^}} | |
| {{help ?}} | |
| {{checkpoint_modified_files !}} | |


%mode control insert

## Typing

| | |
|---|---|
%mode insert
| {{in_self_insert \40-~ <NonASCII> <S-Space>\|Any character}} | |
// As the original (the user's, 2026-12-31, for now).
| {{get_mapping \\}} | Then a key: the language's template for that key, all of it, from the line's indentation, with the cursor in its first field: `Tab` goes to the next, `Shift+Tab` back, `Esc` ends it. With a selection, it goes in the template: select lines and `\i` for an `if` around them, or part of a line for its first field. With no template, the key as it is (`\\` types a backslash). `\[` is a block; `\{` a comment; `\` and `Backspace` takes out the template just inserted. `\0` and octal digits type a character by its code, `\0351` for `é`, ended by the next key; `\?` has a menu of characters, where typing words finds one (`e acute`, `arrow`) and `Enter` types it. |
| {{type_closing_bracket \175 \51 \135}} | |
| {{newline_and_indent <Enter> <S-Enter>}} | |
| {{tab_to_expected_indent <Tab>}} | |
| {{delete_previous_character <Backspace> <S-Backspace>}} | |
| {{delete_next_character <Delete>}} | |
%mode control insert
| {{exdent_line_in_place <S-Tab>}} | |
// Many terminals send Ctrl+Backspace as ^H. The Mac's Terminal sends it as plain
// Backspace, so there it's Alt (Option) that deletes a word, as in Mac programs.
| {{delete_previous_word <C-Backspace> <A-Backspace> ^H}} | |
// The Mac's Terminal sends Option+Forward Delete as Alt+(.
| {{delete_next_word <C-Delete> <A-Delete> <A-(>}} | |
| {{delete_line ^D <C-S-k>}} | |
| {{delete_to_end_of_line ^K}} | |
// ^\ reaches Zilch on every terminal tried; Alt+\ (Emacs's) not on the Mac's.
| {{delete_white_space ^\}} | |
| {{delete_to_beginning_of_line ^U}} | |
| {{undo ^Z}} | |
| {{redo ^Y <C-S-z>}} | |
// Many terminals send Ctrl+/ as ^_, and some send nothing.
| {{toggle_comment <C-/> ^_ <A-/>}} | |
// With Shift too, as some terminals (on the Pixel) send Alt+Up and Alt+Down as
// Ctrl+Up and Ctrl+Down.
| {{move_lines_up <A-Up> <A-S-Up>}} | |
| {{move_lines_down <A-Down> <A-S-Down>}} | |

## Moving the cursor

%mode control insert readonly view

| | |
|---|---|
| {{previous_character <Left>}} | |
| {{next_character <Right>}} | |
| {{previous_line_and_hug_column <Up>}} | |
| {{next_line_and_hug_column <Down>}} | |
// The Mac's Terminal sends Option+Left and Option+Right as Alt+B and Alt+F, and
// nothing for Ctrl+Left and Ctrl+Right.
| {{previous_word <C-Left> <A-Left> <A-b>}} | |
| {{next_word <C-Right> <A-Right> <A-f>}} | |
| {{beginning_of_text_or_line <Home>}} | |
| {{end_of_line <End>}} | |
| {{ends_of_line <A-m>}} | |
// Page Up and Page Down are the original's y and n (the user's,
// 2026-12-30; they went to the window's top first, WOOD/VT.BND's WTY and
// WTN): the first Page Down brings the cursor's line to the top.
| {{previous_screen <PageUp>}} | |
| {{next_screen <PageDown>}} | |
// Alt+H and Alt+E too, where Ctrl+Home and Ctrl+End don't arrive, as in
// macOS's Terminal, or take Fn as well (the user's, 2026-12-27); first, so
// help and the menus name them, as they arrive everywhere tried (the
// user's, 2026-12-29).
| {{goto_beginning_of_file <A-h> <C-Home>}} | |
| {{goto_end_of_file <A-e> <C-End>}} | |
| {{goto_line ^G}} | |
// Alt+{ and Alt+}: out to the brackets around the cursor, further each
// time; from the other kind of bracket, or with a selection, they select
// (the user's, 2026-12-30; they replace ^] and Alt+]).
| {{goto_opening_bracket <A-{>}} | |
| {{goto_closing_bracket <A-}>}} | |
| {{scroll_one_line_down <C-Up>}} | |
| {{scroll_one_line_up <C-Down>}} | |
// A tap on a `$` scrolls a screen that way; a double tap, all the way.
| {{scroll_screen_left <C-A-Left> <LeftDollarClick>}} | |
| {{scroll_screen_right <C-A-Right> <RightDollarClick>}} | |
| {{scroll_sideways_to_start <LeftDollarDoubleClick>}} | |
| {{scroll_sideways_to_end <RightDollarDoubleClick>}} | |
// Not the original's f and v with Alt: Alt+V doesn't reach Zilch on the Pixel.
// Alt+N and Alt+P, as they reach Zilch on every terminal tried; no longer
// Ctrl+Alt+, and Ctrl+Alt+. and Alt+, and Alt+., as Alt+. doesn't on the
// Pixel or the Googlebook's Android terminal (the user's, 2026-12-29).
| {{previous_section <A-p>}} | |
| {{next_section <A-n>}} | |
| {{save_location <A-=>}} | |
| {{goto_save_location <A-^>}} | |
| {{exchange_dot_and_save_location <A-*>}} | |

## Selecting

Shift with a key that moves the cursor selects text, as it moves. Moving without Shift ends the selection, except that Left and Right go to its start or end. Typing, `Enter` or a paste replaces it, and `Backspace` and `Delete`, alone or with Ctrl or Alt, delete it; `^Z` brings it back selected. A search selects what it finds. `Tab` and `Shift+Tab` shift its lines, keeping it.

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
| {{select_previous_screen <S-PageUp>}} | |
| {{select_next_screen <S-PageDown>}} | |
// Alt+Shift+P and N; no longer Alt+< and Alt+>, nor Ctrl+Shift+Up and
// Down, which looked like Ctrl+Up and Down's, which scroll (the user's,
// 2026-12-29).
| {{select_previous_section <A-P>}} | |
| {{select_next_section <A-N>}} | |
// With Shift, the Alt keys for them: Alt+H, Alt+E and Alt+M (the user's,
// 2026-12-29), first too (Ctrl+Shift+Home and End send nothing in WSL).
| {{select_goto_beginning_of_file <A-H> <C-S-Home>}} | |
| {{select_goto_end_of_file <A-E> <C-S-End>}} | |
| {{select_ends_of_line <A-M>}} | |
| {{select_all ^A}} | |
%mode insert
| {{end_selection_or_exit_insert_mode <Esc>}} | In insert mode, end a template being filled in, or the selection; with neither, go back to control mode. |
%mode readonly view
| {{end_selection_or_close <Esc>}} | In readonly mode, help and the buffer list, end the selection; with nothing selected, close help, the buffer list or a preview. A file stays in readonly mode. |
%mode control insert readonly view

`^C` copies the selection, or with nothing selected the line, to the system clipboard as well as for `^V`; `^X` cuts it, and several `^X` in a row with nothing selected collect the lines. `^V` puts in what was copied, a copied line above the cursor's line: where Zilch can read the system clipboard (on Windows, on a Mac, and on Linux with wl-clipboard, `xclip` or `xsel`, but not over ssh), what's on it, copied here or elsewhere; otherwise what Zilch copied, and after you've switched to another program, where you may have copied something else, it says to use the terminal's paste (`Ctrl+Shift+V`), which comes in as a paste. Writing the selection to a file and changing its case are in the name's Marks menu, `Alt+Z b k`.

| | |
|---|---|
| {{copy ^C}} | |
%mode control insert
| {{cut ^X}} | |
| {{paste_copied ^V}} | Put in what was copied: at the cursor, or a copied line above the cursor's line. |
| {{paste <Paste>\|The terminal's paste}} | |
%mode control insert readonly view prompt calc
| {{clipboard_may_be_stale <FocusLost>\|The terminal losing focus}} | So `^V` won't put in an old copy. |
| {{check_changed_files <FocusGained>\|The terminal gaining focus}} | Look at once for files changed outside Zilch. |

## Finding and replacing

%mode control insert readonly view

| | |
|---|---|
| {{find ^F}} | |
| {{find_previous ^R}} | Open the find box, looking back from the cursor. |
// F3 forward and F2 back (the user's, 2026-12-30; F3 went the way the last
// search went, which the Find menu's a still does).
| {{search_again_forward <F3>}} | |
| {{search_again_backward <F2>}} | |

## The Editing menu

`Alt+Z e` opens a menu of what's done to the text and in it, each with its own key beside it: undoing, copying, selecting all, deleting, lines, moving (with Shift, or a Shift+click, selecting) and finding. What everyone knows, the arrows, `Home`, `End`, the page keys, `Backspace`, `Delete`, `Enter` and `Tab`, isn't in it, nor what the buttons' menus have.

%mode control insert

| | |
|---|---|
| {{undo <MenuClick>eu}} | Undo. |
| {{redo <MenuClick>er}} | Redo. |
%mode control insert readonly view
| {{copy <MenuClick>ec}} | Copy the selection, or the line. |
| {{select_all <MenuClick>ea}} | Select all. |
%mode control insert
| {{cut <MenuClick>ex}} | Cut the selection, or the line. |
| {{paste_copied <MenuClick>ev}} | Paste what was copied. |
%menu <MenuClick>ed Delete
| {{delete_previous_word <MenuClick>edb}} | The word before the cursor. |
| {{delete_next_word <MenuClick>edf}} | The word after the cursor. |
| {{delete_line <MenuClick>edl}} | The line, or the selection's lines. |
| {{delete_to_end_of_line <MenuClick>ede}} | To the end of the line. |
| {{delete_to_beginning_of_line <MenuClick>eds}} | Back to the start of the line. |
| {{delete_white_space <MenuClick>edw}} | The spaces and tabs around the cursor. |
%menu <MenuClick>el Lines
| {{toggle_comment <MenuClick>elc}} | Make the lines comments, or not. |
| {{move_lines_up <MenuClick>elu}} | Move the lines up. |
| {{move_lines_down <MenuClick>eld}} | Move the lines down. |
%mode control insert readonly view
// With Shift, a move selects (the user's, 2026-12-30: it was a Select
// menu of its own, es); a Shift+click on it too.
%menu <MenuClick>em Move
| {{previous_word <MenuClick>em\b}}{{select_previous_word <MenuClick>em\B\|}} | Back a word (shift selects). |
| {{next_word <MenuClick>em\f}}{{select_next_word <MenuClick>em\F\|}} | Forward a word (shift selects). |
| {{previous_section <MenuClick>em\p}}{{select_previous_section <MenuClick>em\P\|}} | Previous procedure (shift selects). |
| {{next_section <MenuClick>em\n}}{{select_next_section <MenuClick>em\N\|}} | Next procedure (shift selects). |
| {{goto_beginning_of_file <MenuClick>em\t}}{{select_goto_beginning_of_file <MenuClick>em\T\|}} | To the top of the file (shift selects). |
| {{goto_end_of_file <MenuClick>em\e}}{{select_goto_end_of_file <MenuClick>em\E\|}} | To the end of the file (shift selects). |
| {{ends_of_line <MenuClick>em\m}}{{select_ends_of_line <MenuClick>em\M\|}} | Begin/End of line (shift selects). |
| {{goto_line <MenuClick>emg}} | To a line, by its number. |
| {{goto_opening_bracket <MenuClick>em\173}} | To opening bracket. |
| {{goto_closing_bracket <MenuClick>em\175}} | To closing bracket. |
| {{scroll_one_line_down <MenuClick>emd}} | Scroll the text down a line. |
| {{scroll_one_line_up <MenuClick>emu}} | Scroll the text up a line. |
| {{scroll_screen_left <MenuClick>eml}} | Scroll a screen to the left. |
| {{scroll_screen_right <MenuClick>emr}} | Scroll a screen to the right. |
| {{next_page <MenuClick>em+}} | To the next page. |
| {{previous_page <MenuClick>em\-}} | To the previous page. |
| {{switch_to_page <MenuClick>em\#}} | To a page, by its number. |
%menu <MenuClick>ef Find
| {{find <MenuClick>ef/}} | Find and replace. |
| {{find_previous <MenuClick>ef\\}} | Find and replace, looking back. |
%mode control insert
| {{find_to_replace <MenuClick>efc}} | Replace: the find box, in its replace field. |
%mode control insert readonly view
| {{search_again_forward <MenuClick>eff}} | Search again, forward. |
| {{search_again_backward <MenuClick>efb}} | Search again, back. |
| {{search_again <MenuClick>efa}} | Search again, the same way. |

## Files, windows and buffers

A buffer holds a file, or other text. Most of what's done with them is in the menus of the mode line's buttons: `Alt+Z b` this file, `Alt+Z w` this window, `Alt+Z p` this pane and `Alt+Z` Zilch.

%mode control insert readonly view

| | |
|---|---|
| {{write_current_buffer ^S}} | |
| {{visit_file ^O}} | |
// From help too, switching to it.
| {{list_buffers ^P}} | |
// Alt+Page Up and Down too: Windows Terminal and the Googlebook's App Lab
// send nothing for Alt++ and Alt+-, and the Ctrl of Ctrl+Page Up, but these.
// Up for the next, as a stack of pages (the user's, 2026-12-29: Down was
// next, as tabs go). `--help` pairs the two rows' keys in order.
| {{next_page <A-+> <A-PageUp>}} | |
| {{previous_page <A--> <A-PageDown>}} | |
| {{switch_to_page <A-#>}} | |
%mode control insert readonly
%mode control insert readonly view
| {{checkpoint_modified_files <A-!>}} | |
| {{exit ^Q}} | Exit Zilch, asking whether to save the file if it's changed, or if others are, whether to save them all. |
| {{write_all_modified_files_and_exit <A-q>}} | |
%mode control insert

## Readonly mode

For looking without changing: help, previews and the buffer list are in it. `q`, Esc or `Enter` closes them, except that in a preview `Enter` goes to that place in the file, and in the buffer list `Enter`, or a double-click, goes to that buffer, in the window already showing it, on any page, or else a new one. It has the keys above and below that don't change the text; the buffer list and help leave out those that make no sense in them, for another file or buffer in their window, the buffer list, a preview, the language and leaving readonly mode. In a file, the name's menu (`Alt+Z b`) has `r` to make it readonly or writable, as a click on the mode's letter does: on `C` or `I` it makes it readonly, and on the `R` writable again, back in the mode it came from. A file that started readonly goes to the mode files start in. Esc doesn't leave readonly mode. The letters open the menus here as in control mode, and digits are a repeat count.

%mode control insert

| | |
|---|---|
%mode readonly view
| {{say_readonly \42 \44-) \54 \56-/ :-< \76 \100-A C-D F-L N R-V Y [-] _-a c-d f-l n r-v y {-~ <NonASCII> <Tab> <S-Tab> <Backspace> <S-Backspace> <Delete> <C-Backspace> <A-Backspace> ^H <C-Delete> <A-Delete> <A-(> ^\ ^D <C-S-k> ^K ^U ^Z ^Y <C-S-z> <C-/> ^_ <A-/> <A-Up> <A-Down> <A-S-Up> <A-S-Down> ^X ^V <Paste>\|Typing, and the other editing keys}} | Say how to leave readonly mode, or a preview or help. |
%mode readonly
%mode readonly view
| {{close_view_or_exit q}} | |
| {{leave_view <Enter> <S-Enter>}} | |
// Space pages down, as in less, and Shift+Space up, as in browsers, where
// the terminal tells it from Space (the kitty protocol, Windows).
| {{next_screen <Space>}} | |
| {{previous_screen <S-Space>}} | |

## Keyboard macros

`F4` runs the remembered keys. The rest is in the Macros menu, `Alt+Z x` (`x` in control mode, as the original's `x` keys were): start and stop remembering, macros 1 to 9, renaming macro 0 to one of them, saving them all to a file (`Enter` for `~/.config/zilch/macros.json`, read at start-up) and getting them from one, and what does the same thing every time, for a macro to use. At a prompt, `\@` in a macro has you type the answer, up to `Enter`, when it runs. While remembering, you type a sample there, which the macro goes on with but leaves out; written in a macro by hand, it shows as `<prompt>` (`\0` types the character `^@`).

%mode control insert readonly view

| | |
|---|---|
| {{udk_0 <F4>}} | Run the remembered keys, macro 0. |
// The Macros menu, with what does the same thing every time,
// for a macro, which can't know where it'll start: Home and the arrows
// depend on the column, + on what was done before.
| {{start_remembering <MenuClick>x[}} | Start remembering keys. |
| {{stop_remembering <MenuClick>x]}} | Stop remembering keys. |
| {{udk_0 <MenuClick>x0}} | Run the remembered keys, macro 0. |
| {{udk_N <MenuClick>x1-9}} | |
| {{udk_replace_N <MenuClick>xr1-9}} | Rename macro 0 to macro 1 to 9. |
| {{write_macros <MenuClick>xw}} | Save the macros to a file. |
| {{read_macros <MenuClick>xg}} | Get the macros from a file. |
| {{beginning_of_line <MenuClick>xh}} | Start of the line. |
| {{next_line <MenuClick>xj}} | Down a line, to its start. |
| {{previous_line <MenuClick>xk}} | Up a line, to its start. |
| {{end_of_whole_line <MenuClick>xe}} | End of the line. |
| {{end_selection <MenuClick>xs}} | End the selection. |
// Control mode, keeping the selection, as Esc doesn't; from readonly mode
// too, making the file writable, so that a macro gets there wherever it
// starts.
%mode control insert readonly
| {{enter_control_mode <MenuClick>xc}} | Control mode, keeping the selection. |

## The mouse

A click on the mode's letter, first on a mode line, makes the file readonly from control or insert mode (`C`, `I`), and writable again from readonly mode (`R`), back in the mode it came from (or for a file that started readonly, the mode files start in: `zilch --initial-edit-mode`). The menus of the buttons on a mode line open from the keyboard too, for the pane you're in: `Alt+Z` the `≡`, `Alt+Z w` the `—`, `Alt+Z p` the `│`, and `Alt+Z b` the name. A second click does the menu's first entry, selected when it opens, or closes the menu: two clicks on the `│` split the pane, and two on the name list the buffers. A click on the `*` saves.

%mode control insert readonly view

| | |
|---|---|
| {{move_to_pointer <Click>}} | |
| {{select_to_pointer <Drag> <S-Click> <S-Drag> <A-Click> <A-Drag>}} | |
| {{select_word <DoubleClick>}} | |
| {{select_line <TripleClick>}} | |
| {{switch_to_window_at_pointer <ModeLineClick>}} | |
| {{toggle_fill_window <ModeLineDoubleClick> <MaximiseClick>}} | |
// The mode's letter, first on a mode line: C and I to readonly, R back to
// the mode it came from.
%mode control insert
| {{enter_readonly_mode <ReadonlyClick>}} | |
%mode readonly view
| {{exit_readonly_mode <ReadonlyClick>}} | |
%mode control insert readonly view
// A click on * saves. The name, — and │ have menus, a second click on one
// of them doing the first entry.
| {{list_buffers <NameClick><NameClick> <NameClick>l}} | List the buffers, to go to one. |
%mode control insert readonly
| {{write_current_buffer <ModifiedClick> <NameClick>s}} | Save this {file}. |
| {{write_named_file <NameClick>a}} | Save this file as… |
| {{preview <NameClick>p}} | Open a preview: a Markdown file laid out for reading. |
// The diffs (the user's, 2026-12-29: they were bd, bc and bt). Short,
// what they share in "Previews and diffs" below (the user's, 2026-12-31:
// they were long, and said it again and again).
%menu <NameClick>d Diff
| {{diff_with_file <NameClick>ds}} | Diff with saved copy. |
| {{compare_with_file <NameClick>df}} | Diff with another file. |
| {{compare_with_buffer <NameClick>db}} | Diff with another buffer. |
| {{diff_with_git <NameClick>dg}} | Diff with git. From a commit that changed the file, picked or found by words of its message, to show what it and those since changed; or HEAD, or a number of commits back. |
| {{next_change <NameClick>dn}} | Next change. |
| {{previous_change <NameClick>dp}} | Previous change. |
| {{reread_diff <NameClick>dr}} | Redo the diffs: from the file, all of them; from a diff, that one. |
| {{swap_diffs <NameClick>dw}} | Swap old and new. This file's lines red and the other's green, or back. |
| {{toggle_diff_view <NameClick>dt}} | Side by side, or inline. Side by side is for a single diff. |
| {{change_mappings <NameClick>m}} | Change the {file}'s mapping: its language. |
// Help and the buffer list have these, and what's about every file.
%mode view
| {{write_current_buffer <NameClick>s}} | Save this {file}. |
%mode control insert readonly view
| {{toggle_wrap <NameClick>w}} | Wrap long lines, or not. |
%menu <NameClick>k Marks
| {{save_location <NameClick>kr}} | Remember the cursor's place. |
| {{goto_save_location <NameClick>kb}} | Back to the remembered place. |
| {{exchange_dot_and_save_location <NameClick>ks}} | Swap the cursor and the remembered place. |
| {{set_mark1 <NameClick>k1}} | Set mark 1. |
| {{set_mark2 <NameClick>k2}} | Set mark 2. |
| {{select_between_marks <NameClick>km}} | Select between the marks. |
| {{write_text <NameClick>kw}} | Write the selected or marked text to a file. |
%mode control insert
| {{read_named_file <NameClick>o}} | Overwrite text from a file. |
| {{insert_named_file <NameClick>i}} | Insert a file at the cursor. |
| {{toggle_buffer_case <NameClick>\^}} | Type in upper case, or not. |
| {{change_case <NameClick>k\^}} | Change the case of the selected or marked text. |
| {{enter_readonly_mode <NameClick>r}} | Make this {file} readonly. |
%mode readonly
| {{exit_readonly_mode <NameClick>r}} | Make this {file} writable. |
%mode control insert readonly
| {{revert_buffer <NameClick>v}} | Revert to the saved file. |
%mode control insert readonly view
| {{split_window <SplitClick><SplitClick> <SplitClick>h}} | Split the window in half, one below the other. |
| {{visit_file <SplitClick>v}} | Visit a file in a new window. |
| {{visit_buffer <SplitClick>b}} | Visit a buffer in a new window. |
%mode control insert readonly
| {{change_file <SplitClick>c}} | Show another file here. |
| {{change_buffer <SplitClick>x}} | Show another buffer here. |
%mode control insert readonly view
| {{next_window <SplitClick>n}} | Go to the next window. |
| {{previous_window <SplitClick>p}} | Go to the previous window. |
| {{enlarge_window <SplitClick>e}} | Enlarge the window by one line. |
| {{shrink_window <SplitClick>s}} | Shrink the window by one line. |
| {{fill_window <SplitClick>f}} | Fit the window to the file. |
| {{beginning_of_window <SplitClick>t}} | Cursor to the window's top line. |
| {{equalize_windows <SplitClick>q}} | Make all windows equal in size. |
| {{set_minimum_pushed_size_of_window <SplitClick>\#}} | Keep this window's size when others push. |
| {{delete_other_windows <SplitClick>o}} | Close the other windows. |
| {{delete_whole_window <SplitClick>d}} | Close this window. |
| {{toggle_session_shell <SplitClick>$}} | The Session log and its shell, or back. |
| {{display_window_status <SplitClick>\%}} | Where the cursor is: line, column, position, and the file's size. |
| {{split_pane <SplitPaneClick><SplitPaneClick> <SplitPaneClick>h}} | Split the pane in half, side by side. |
| {{visit_file_beside <SplitPaneClick>v}} | Visit a file in a new pane. |
| {{visit_buffer_beside <SplitPaneClick>b}} | Visit a buffer in a new pane. |
%mode control insert readonly
| {{change_file <SplitPaneClick>c}} | Show another file here. |
| {{change_buffer <SplitPaneClick>x}} | Show another buffer here. |
%mode control insert readonly view
| {{next_pane <SplitPaneClick>n}} | Go to the next pane. |
| {{previous_pane <SplitPaneClick>p}} | Go to the previous pane. |
| {{enlarge_pane <SplitPaneClick>e}} | Enlarge the pane by one column. |
| {{shrink_pane <SplitPaneClick>s}} | Shrink the pane by one column. |
| {{fill_pane <SplitPaneClick>f}} | Fit the pane to the file's widest line. |
| {{equalize_panes <SplitPaneClick>q}} | Make the panes equal in width. |
| {{set_minimum_pushed_size_of_pane <SplitPaneClick>\#}} | Keep this pane's width when others push. |
| {{delete_other_panes <SplitPaneClick>o}} | Close the other panes. |
| {{delete_window <SplitPaneClick>d}} | Close this pane. |
| {{delete_window_at_pointer <CloseClick>}} | |
| {{move_mode_line <ModeLineDrag>}} | |
| {{move_divider <DividerDrag>}} | |
| {{drag_scroll_marker <ScrollMarkerDrag>\|Dragging the scroll marker}} | |
| {{drag_side_marker <SideMarkerDrag>\|Dragging the sideways marker}} | |
// The wheel at questions too, the find box's among them.
%mode control insert readonly view prompt
| {{scroll_up_at_pointer <WheelUp> <ModeLineWheelUp>}} | |
| {{scroll_down_at_pointer <WheelDown> <ModeLineWheelDown>}} | |
| {{scroll_left_at_pointer <WheelLeft> <S-WheelUp>}} | |
| {{scroll_right_at_pointer <WheelRight> <S-WheelDown>}} | |
%mode control insert readonly view

`zilch --no-mouse` leaves the mouse to the terminal. Most terminals keep Shift with the mouse for selecting text their own way, so Shift+click may not reach Zilch.

## Previews and diffs

A preview shows a Markdown file laid out for reading. A diff shows what's changed between this file and another copy: the saved one, another file or buffer, or git's. Both are always of the file, even when asked for from a preview or a diff, and open just to the right of the pane they're asked for from, the window's panes then made as wide; there's room for several, another each time. They follow the file's cursor; `Enter` goes to that place in the file, and `q` or Esc closes one.

In a diff, `-` marks lines taken out, `+` lines added and `~` lines changed, with the words taken out struck through, tinted red and green behind the language's colours. What it compares with is read once, till it's redone, so it goes on showing all that's changed since it opened; the mode line says (stale) when that has changed on disk since. A file open in Zilch is compared with its unsaved changes too, and again as either changes; a buffer can be one with no file. A diff with git keeps to its commit, the mode line saying how far back that is now. Side by side, a diff shows the other copy, what it has that this file hasn't tinted red, level with the file, where what's added is tinted green, and with line numbers on, the other copy's numbers. A diff wraps as the file does.

Neither is made of a file over 15 MB, and one closes if its file grows past that.

With no diff open, a file marks where it's changed since saved, once typing pauses: with line numbers on, a line put in has its number tinted green and one changed yellow, and lines taken out leave a red line under the number before them; and its scroll column marks where in the whole file, as a diff's does. Side by side with a diff, the diff's marks are there instead, and the numbers have none. `Alt+Z o g` turns them off and on.

## The ≡ menu

The `≡` on a mode line, or `Alt+Z`, has Zilch's menu, for that window. Every other menu is in it, first, by the letters control mode has for them: `w` this window's, `p` this pane's and `b` this file's, the menus of the mode line's other buttons, then `e` Editing and `x` Macros, whose keys are in their own sections above, and `o` Other, of other actions and settings: `z` the original Zilch's keys, to turn them on or off, then line numbers, change marks, the insert line's highlight and true colour, and what's useful with the mouse in hand. So `Alt+Z w n` goes to the next window, as `w n` does in control mode, and `Alt+Z o n` turns line numbers on or off, as `o n` does, and Left goes back from a menu to the one it's in. `Alt+Shift+Z` and `Alt+X` open it too, but in the find box, where `Alt+X` switches regular expressions.

// The user's, 2026-12-29: the menus first, and no Ctrl+Alt keys of their
// own. Alt+Z, Alt+Shift+Z and Alt+X to try them and keep one.
%mode control insert readonly view
| {{macro <MenuClick>w = <SplitClick>}} | This window. |
| {{macro <MenuClick>p = <SplitPaneClick>}} | This pane. |
| {{macro <MenuClick>b = <NameClick>}} | This file/buffer. |
// Menus within it, here in it (their keys are below).
%menu <MenuClick>e Editing
%menu <MenuClick>x Macros
// The rest in Other (the user's, 2027-01-01: they were in this one).
%menu <MenuClick>o Other actions and settings
%menu <MenuClick>oz Original Zilch compatibility
// Both always bound, so a macro knows where it ends; the menu shows the one
// that changes something.
| {{ogz_keys_on <MenuClick>oz+}} | On: the original Zilch's single keys, such as `j` and `k`, `/` and `\`, in control mode. |
| {{ogz_keys_off <MenuClick>oz\-}} | Off: the original Zilch's keys. |
// Then line numbers, change marks and the insert line, and Zilch. A
// toggle's entry in a menu says which way it goes: "Turn ... off".
| {{toggle_line_numbers <MenuClick>on}} | Line numbers on or off, in every window. |
| {{toggle_change_marks <MenuClick>og}} | Change marks on or off, in every window. |
| {{toggle_insert_line <MenuClick>oh}} | The insert line's highlight on or off. |
| {{toggle_true_colour <MenuClick>ot}} | True colour on or off: every colour, for a terminal that shows them but doesn't say so. |
| {{enter_calc_mode <MenuClick>oc}} | The calculator. |
| {{redraw <MenuClick>or}} | Redraw the screen. |
| {{help <MenuClick>o?}} | The help screen: every key and what it does. |
// What's about every file (the user's, 2026-12-29: from the file's menu,
// where they were e and !).
| {{write_all_modified_files <MenuClick>om}} | Save every modified file. |
| {{checkpoint_modified_files <MenuClick>o!}} | Write checkpoints of the changed files now. |
| {{write_all_modified_files_and_exit <MenuClick>os}} | Save all modified files and exit. |
| {{exit <MenuClick>oq}} | Exit Zilch, asking about changed files. |
| {{macro <A-Z> <A-x> = <A-z>}} | This menu. |

## Miscellaneous

%mode control insert readonly view

| | |
|---|---|
| {{repeat_count <A-0>-<A-9>}} | |
| {{toggle_session_shell ^J <A-`>}} | |
| {{redraw ^L}} | |
// Some terminals and keyboards have no F1.
| {{help <F1> <A-?>}} | |
%mode running
| {{interrupt ^C}} | Stop a repeat count or keyboard macro; in the Session log, stop what the shell is running. |

## Prompts

What's typed at a question is edited with the text's keys, as a line of a file is: the arrows, Home and End, the word keys, `Backspace` and `Delete`, `^D` (all of it), `^K` and `^U`; with Shift they select, and `^A` selects it all; typing or a paste replaces what's selected. `^C` copies what's selected, or with nothing selected cancels the question, as Esc does; `^X` cuts what's selected, or all of it. `Up` and `Down` bring back earlier answers. What to search for or replace can be of several lines: `\n` types a line break, shown as `<newline>`, and `\t` a tab. A key that isn't bound here rings the bell; `\` before a key types it as it is, and `\` with octal digits a character by its code (`\177`, or `\0351` for `é`, as in the text, shown as typed until another key ends it); `\?` has a menu of characters, as in the text. A click in the answer puts the cursor there, and a drag selects; a click in the text cancels the question, and does what it does, and so does a key that opens a menu (`Alt+Z`): the question is cancelled, or the find box closed, and the menu opens.

%mode prompt

| | |
|---|---|
| {{pr_self_insert \40-~ <NonASCII> <S-Space>\|Any character}} | |
| {{pr_paste <Paste>}} | |
| {{pr_paste_copied ^V}} | |
| {{pr_complete <Tab>}} | Complete a file's name; in the find box, go to the other field. |
| {{pr_undo ^Z}} | |
| {{pr_redo ^Y <C-S-z>}} | |
| {{exit_prompt_mode <Enter> <S-Enter>}} | |
| {{pr_abort <Esc>}} | |
| {{pr_copy_or_abort ^C}} | |
| {{pr_previous_line <Up>}} | |
| {{pr_next_line <Down>}} | |
| {{pr_special_character \\}} | |

The text's keys, doing the same here:

| | |
|---|---|
| {{previous_character <Left>}} | |
| {{next_character <Right>}} | |
// Alt+B and Alt+F: Option+Left and Option+Right on the Mac, as above.
| {{previous_word <C-Left> <A-Left> <A-b>}} | |
| {{next_word <C-Right> <A-Right> <A-f>}} | |
| {{beginning_of_text_or_line <Home>}} | |
| {{end_of_line <End>}} | |
| {{delete_previous_character <Backspace> <S-Backspace>}} | |
| {{delete_next_character <Delete>}} | |
| {{delete_previous_word <C-Backspace> <A-Backspace> ^H}} | |
| {{delete_next_word <C-Delete> <A-Delete> <A-(>}} | |
| {{delete_line ^D <C-S-k>}} | |
| {{delete_to_end_of_line ^K}} | |
| {{delete_to_beginning_of_line ^U}} | |
| {{select_previous_character <S-Left>}} | |
| {{select_next_character <S-Right>}} | |
| {{select_previous_word <C-S-Left> <A-S-Left>}} | |
| {{select_next_word <C-S-Right> <A-S-Right>}} | |
| {{select_beginning_of_text_or_line <S-Home>}} | |
| {{select_end_of_line <S-End>}} | |
| {{select_all ^A}} | |
| {{cut ^X}} | |

## The find box

`^F` opens the find box at the top right of the window, going forward, and `^R` going back; where it would hide text, it takes rows of its own above it. Its fields, Find and Replace, say so dimly while they're empty. It starts with the text selected, if that's on one line, or else what was looked for last, selected so typing replaces it. It searches as you type: the match is selected, the others the window shows are highlighted, and it counts them. `Enter` goes to the next match the way it's going, round past the end; in the box `^F` and `F3` go forward and `^R` and `F2` back, and so does `Enter` from then on; or click `↑` and `↓`. Esc closes it and leaves the match selected, and `F3` goes on from there, `F2` back, or with `^\` pressed earlier, comes back to where that was, as og-zilch's `=` does when replacing. Lines selected when it opens are where it looks, and stay so after it closes, however it closes, until the cursor leaves them. A click in the text closes it too, and puts the cursor there. The wheel scrolls the text, up and down or sideways, leaving the match where it is; if that's out of sight, the next key only brings it back. Its fields take the text's keys, as any answer does (Prompts, above), each with its own undo. `Up` and `Down` bring back what was looked for before, and a click in what's typed puts the cursor there, and a drag selects.

Its toggles, which a click turns on or off too: `Aa` capitals count; `|ab|` whole words only; `.*` a regular expression, as the regex crate has them, where `\` types itself (it quotes the next key otherwise, as at any question); `Sel` only in the selection. A selection of several lines is where it looks when it opens.

Its second row is what replaces each match, starting with what replaced last; `Tab` and `Shift+Tab` go from one field to the other. `Enter` there, or the `Once` button, replaces the match selected and goes to the next the way it's going; `Alt+N`, or `Next`, goes on to the next without replacing it; `Alt+Enter` (or `Ctrl+Alt+Enter`) there, or `All`, replaces every one, or every one in the selection, as one change; when there are some before the match and some after it, the button says `End` (`Beg` going back) and replaces only to the end (or from the beginning), and then `All` for the rest. What's been replaced shows in green, and the message says how many of how many. Once `Enter` or a click has gone to a match or replaced, `^Z` and `^Y` undo and redo what it's replaced, until you type in a field again: `^Z` goes back to the match, selected to replace again, and `^Y` goes on to the next, the count and the green following them; what was done before it opened is undone once it's closed. With `.*` on, `$1` puts in what the first group matched (`${1}` before a letter or digit, `${name}` a named one, `$0` the whole match, `$$` a `$`), and `\n` a line break, `\t` a tab and `\\` a `\`, as typed there. `AB`, on at first, keeps the case: a match with a capital first letter gets one, and one starting with two capitals is all capitals; otherwise it goes in as typed.

%mode prompt

| | |
|---|---|
// VS Code's Ctrl+Alt+Enter, and Alt+Enter where the Ctrl is lost;
// Windows Terminal keeps Alt+Enter.
| {{find_replace_all <A-Enter> <C-A-Enter>}} | |
// VS Code's keys, and others for where they don't arrive: Alt+W on the
// Pixel, Alt+R in Windows Terminal.
| {{find_match_case <A-c>}} | |
| {{find_whole_word <A-o> <A-w>}} | |
| {{find_regex <A-x> <A-r>}} | |
| {{find_in_selection <A-l>}} | |
| {{find_keep_case <A-p>}} | |
// The original's n in query replace.
| {{find_skip <A-n>}} | |
// The original's = in query replace.
| {{find_come_back_here ^\}} | |
| {{find_other_field <S-Tab>}} | |

## The calculator

%mode calc

| | |
|---|---|
| {{calc_digit 0-9 .}} | |
| {{calc_enter <Enter>}} | |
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

// The original Zilch's single keys, where control mode leaves them free:
// Alt+Z o z + or --ogz-keys (the user's, 2026-12-30). Last, so they win
// over the say_ keys' ranges, and without an error. Not o t g, whose other
// halves p e b open menus here, nor what has gone (~ ^U ^R ^E ^D ^A).
%when ogz

## The original Zilch's keys

On, with `Alt+Z o z +` or `zilch --ogz-keys`: the original Zilch's single keys, in control mode where it leaves them free, and in readonly mode and views but for `c`. With Shift, the moves select. `Alt+Z o z -` turns them off, and `Alt+Z o z` lists them.

| | |
|---|---|
// With Shift, each selects, as Shift with the arrows does (the user's);
// help leaves its key out, the description saying so.
%mode control readonly view
| {{previous_character \h}}{{select_previous_character \H\|}} | Back one character (shift selects). |
| {{next_character \l}}{{select_next_character \L\|}} | Forward one character (shift selects). |
| {{previous_line \k}}{{select_previous_line \K\|}} | Up a line, to its start, past the rows a wrapped line goes on over (shift selects). |
| {{next_line \j}}{{select_next_line \J\|}} | Down a line, to its start, past the rows a wrapped line goes on over (shift selects). |
| {{previous_line_and_hug_column \i}}{{select_previous_line_and_hug_column \I\|}} | Up a line, staying in the same column; on the first line, to its start (shift selects). |
| {{next_line_and_hug_column \u}}{{select_next_line_and_hug_column \U\|}} | Down a line, staying in the same column; on the last line, to its end (shift selects). |
| {{previous_section \f}}{{select_previous_section \F\|}} | Previous procedure, with the comments above it (a heading in Markdown, a paragraph in text) (shift selects). |
| {{next_section \v}}{{select_next_section \V\|}} | Next procedure, with the comments above it (shift selects). |
| {{ends_of_line \m}}{{select_ends_of_line \M\|}} | Begin/End of line (shift selects). |
| {{previous_screen \y}}{{select_previous_screen \Y\|}} | Up a window's height, less one line (shift selects). |
| {{next_screen \n}}{{select_next_screen \N\|}} | The cursor's line to the top of the window; at the top, the bottom line to the top (shift selects). |
| {{set_mark1 \< ,}} | |
| {{set_mark2 > .}} | |
| {{macro s = <NameClick>km^C}} | Copy the text between the marks, leaving it selected. |
| {{start_remembering [}} | |
| {{stop_remembering ]}} | |
| {{display_window_status %}} | |
| {{toggle_session_shell $}} | |
| {{find /}} | |
| {{find_previous \\}} | |
| {{write_current_buffer ^T}} | |
%mode control
| {{find_to_replace c}} | |
%mode control readonly view
| {{previous_character <MenuClick>oz\h}}{{select_previous_character <MenuClick>oz\H\|}} | Back a character (shift selects). |
| {{next_character <MenuClick>oz\l}}{{select_next_character <MenuClick>oz\L\|}} | Forward a character (shift selects). |
| {{previous_line <MenuClick>oz\k}}{{select_previous_line <MenuClick>oz\K\|}} | Up a line, to its start (shift selects). |
| {{next_line <MenuClick>oz\j}}{{select_next_line <MenuClick>oz\J\|}} | Down a line, to its start (shift selects). |
| {{previous_line_and_hug_column <MenuClick>oz\i}}{{select_previous_line_and_hug_column <MenuClick>oz\I\|}} | Up a line (shift selects). |
| {{next_line_and_hug_column <MenuClick>oz\u}}{{select_next_line_and_hug_column <MenuClick>oz\U\|}} | Down a line (shift selects). |
| {{previous_section <MenuClick>oz\f}}{{select_previous_section <MenuClick>oz\F\|}} | Previous procedure (shift selects). |
| {{next_section <MenuClick>oz\v}}{{select_next_section <MenuClick>oz\V\|}} | Next procedure (shift selects). |
| {{ends_of_line <MenuClick>oz\m}}{{select_ends_of_line <MenuClick>oz\M\|}} | Begin/End of line (shift selects). |
| {{previous_screen <MenuClick>oz\y}}{{select_previous_screen <MenuClick>oz\Y\|}} | Up a screen (shift selects). |
| {{next_screen <MenuClick>oz\n}}{{select_next_screen <MenuClick>oz\N\|}} | Down a screen (shift selects). |
| {{set_mark1 <MenuClick>oz\< <MenuClick>oz,}} | Set mark 1. |
| {{set_mark2 <MenuClick>oz> <MenuClick>oz.}} | Set mark 2. |
| {{macro <MenuClick>ozs = <NameClick>km^C}} | Copy the text between the marks. |
| {{start_remembering <MenuClick>oz[}} | Start remembering keys. |
| {{stop_remembering <MenuClick>oz]}} | Stop remembering keys. |
| {{display_window_status <MenuClick>oz\%}} | Where the cursor is. |
| {{toggle_session_shell <MenuClick>oz$}} | The Session log and its shell, or back. |
| {{find <MenuClick>oz/}} | Find and replace. |
| {{find_previous <MenuClick>oz\\}} | Find and replace, looking back. |
| {{write_current_buffer <MenuClick>oz^T}} | Save this {file}. |
%mode control
| {{find_to_replace <MenuClick>ozc}} | Replace. |
%when
