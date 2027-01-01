# Bindings files

A bindings file says which keys run which commands, and is also the help
Zilch shows for them with its `help` key. It's Markdown: ordinary text, with the keys
written in placeholders that help replaces with the keys themselves.

Zilch has one built in, [`default.md`](default.md): keys like other
editors', with a control mode where letters open the menus and an insert
mode to type in. The original Zilch's keys were a set too, `og-zilch`, until
the git tag `og-zilch-last` (`git show og-zilch-last:bindings/og-zilch.md`).
Zilch uses, in order:

1. `zilch --bindings NAME`: the built-in set `NAME` (`default`), or else the
   file `NAME`;
2. `~/.config/zilch/zilch.md`, if there is one;
3. `default`.

A file is complete in itself: Zilch doesn't add its own keys to it. To make
your own, copy `default.md` to `~/.config/zilch/zilch.md` and change it.

Press the key it gives `help` (`F1` in `default`) to see the result;
`zilch --bindings NAME` starts with any file. Problems in the file (a
misspelt command, a bad key, a key bound twice) are listed under "Errors" at
the top of help, and again when Zilch exits. Help ends with "Unbound
commands": everything your file doesn't bind, by the name you'd use to bind
it.

Terminals and systems keep some keys for themselves, and send others as
something else. `zilch --test-keys FILE` finds out which: it asks for each
key in turn, those the bindings use first (with `--bindings NAME`, that
set's), and whether the terminal says when it loses and gains focus (you
switch to another window and back), and keeps the results in FILE, with a
list of the keys the bindings use that don't work there.

## What you can bind

[`reference.md`](reference.md) lists every command that can be bound, and
what it does. Any command can be bound in any key map, apart from those for
prompts and the calculator, which only work there.

## The format

A placeholder binds keys to a command, and help shows the keys in its
place. Most go in table rows, with the description after them:

```
| {{next_word p}} | |
| {{redo ^Y <C-S-z>}} | Redo what was undone. |
```

- The command's name comes first, then its keys. Several keys are separated
  by spaces: `redo` has two, `^Y` and Ctrl+Shift+Z.
- Keys typed one after another are written together: `{{visit_file wv}}` is
  `w` then `v`.
- An empty description is filled in from `reference.md`. A row of several
  commands gets one only if they share it there.
- `udk_N` and `udk_replace_N` take the macro's number from the digit their
  keys end in, so a range binds macros 1 to 9 at once:
  `{{udk_N <MenuClick>x1-9}}`. (`udk_3` binds one.)
- `\|` and a label show the label instead of the keys, for keys that read
  badly: `{{in_self_insert \40-~ <NonASCII>\|Any character}}`.

A line `%mode NAME` says which key map the placeholders after it bind,
until the next `%mode`. It can name several, such as `%mode control
readonly`, to bind the rows after it in each; help shows them once. The first `%mode` in the file is the key map new
buffers start in: `default` starts with `%mode control insert`, so in
control mode.
`%mode` lines aren't shown in help, and nothing inside a fenced code block
(between lines of three backticks) is read, so a file can show examples.

A line that starts with `//` is a comment, for whoever reads the file: Zilch
doesn't read it, and help leaves it out. It can go between a table's rows:

```
// Many terminals send Ctrl+Backspace as ^H.
| {{delete_previous_word <C-Backspace> ^H}} | |
```

`//` further along a line, or after spaces, is ordinary text.

### Keys

| Write | For |
|---|---|
| `a`, `7`, `/` | That key. A letter matches either case: `j` is also `J` |
| `\a` | Only lower-case `a` (any character after `\` is taken as it is) |
| `^X` | Ctrl+X |
| `\177` | A character by its octal code (this is Backspace), as in the range `\40-~`, from a space to `~` |
| `\#`, `\^`, `\\`, `\-` | `#`, `^`, `\` and `-`, which otherwise mean something else |
| `<Up>` `<Down>` `<Left>` `<Right>` | The arrow keys |
| `<Home>` `<End>` `<PageUp>` `<PageDown>` | |
| `<Insert>` `<Delete>` | |
| `<Enter>` `<Tab>` `<Esc>` `<Backspace>` `<Space>` | To a terminal these are `^M`, `^I`, `^[`, `\177` and `\40`, which a file can write instead: Ctrl+M is Enter, and Ctrl+Space is `^@`; `<Return>`, as files written before have it, is `<Enter>` too |
| `<Menu>` `<Pause>` `<PrintScreen>` | Where the terminal reports them |
| `<F1>` to `<F24>` | Function keys (terminals don't all send the higher ones) |
| `<S-Up>` `<C-Left>` `<C-S-End>` `<A-F5>` | A named key held with Shift (`S-`), Ctrl (`C-`) or Alt (`A-`), in any mix |
| `<S-Tab>` | Shift+Tab, which every terminal sends (as "back tab": `<BackTab>` is the same key) |
| `<A-Backspace>` `<C-Enter>` `<C-;>` | Ctrl or Shift with Backspace, Enter, Tab or Esc, or Ctrl with a digit or symbol, only where the terminal can report it: many send Ctrl+Backspace as `^H` and Shift+Enter as Enter, and Ctrl+/ as `^_` |
| `<A-x>` `<A-X>` | Alt with a character. As with a plain letter, `<A-x>` matches either case: Alt+X, and Alt+Shift+X unless `<A-X>` is bound too, which is only that (Ctrl with a letter is `^X`). A character typed with Shift is written as it is: `<A->>` is Alt+Shift+`.` on many keyboards |
| `<C-A-x>` | Ctrl+Alt with a character; on Windows only a letter, and not one the keyboard has an AltGr character on, as those arrive as Ctrl+Alt |
| `<C-S-z>` | Ctrl+Shift with a letter, where the terminal can tell it from Ctrl+Z |
| `<NonASCII>` | Any character beyond ASCII without a binding of its own |
| `<Paste>` | Text pasted from the system (`paste`, `pr_paste`); where it isn't bound, a paste does nothing |
| `<LeaveWindow>` `<EnterWindow>` | Sent on moving to another window or buffer (see Modes) |
| `<FocusGained>` `<FocusLost>` | The terminal's window gaining or losing focus, where the terminal reports it (`default` binds `<FocusLost>` to `clipboard_may_be_stale` and `<FocusGained>` to `check_changed_files`) |
| `<Resize>` | The terminal resizing, after Zilch fits its windows to the new size (`default` leaves it unbound) |
| `<Click>` `<DoubleClick>` `<TripleClick>` `<MiddleClick>` `<RightClick>` `<Drag>` `<Release>` `<WheelUp>` `<WheelDown>` | The mouse on text; after `ModeLine` or `MessageLine` (`<ModeLineDrag>`), on those, and after `Menu`, `Split`, `SplitPane`, `Equalize`, `Maximise`, `Close`, `Readonly` or `Modified`, on the `≡`, `—`, `│`, `=`, `+` and `×` at the end of a mode line, after `Divider` on the `│` between panes, the `R` and `*` before the buffer's name, each a button there if its click is bound (a press on one is always a click); with `S-`, `C-` or `A-` if held (`<S-Click>`). Only the mouse commands (`move_to_pointer`…) use where it happened |
| `a-z` | A range: one binding for each key from `a` to `z` (or `<A-0>-<A-9>`) |

### A key bound twice

The later row wins, and the earlier row loses that key in help (and isn't
shown if it has no keys left). It's reported under "Errors", except for a
key from a range: binding every key to type itself and then giving a few of
them other jobs is how the original's files were written.

A key can't both run a command and start a longer sequence: with `wv`
bound, `w` alone can never run, which is reported too.

### Sections that are on or off

Lines from `%when NAME` to a `%when` alone count only when the option NAME
is on; otherwise Zilch skips them, and help leaves them out, text and all.
Their rows take keys bound before them without an error, which is what
they're for, and the section ends in the modes it began in, whatever its
`%mode` lines say. `default` has one, `%when ogz`: the original Zilch's
single keys, on with `zilch --ogz-keys` or `Alt+Z o z +` (`ogz_keys_on`),
and saved with the session.

```
%when ogz
%mode control readonly view
| {{next_line j}} | |
%when
```

### Modes

| `%mode` | Number | Its keys |
|---|---|---|
| `control` | `0` | The original's commands; in `default`, insert mode's keys, but letters open menus |
| `insert` | `1` | Typing text |
| `prompt` | `3` | Answering a question on the message line |
| `readonly` | `5` | Looking without changing |
| `calc` | `6` | The calculator |
| | `2`, `4`, `7`, `8`, `9` | Key maps of your own (`default` uses `8` for `view`, the buffer list and help; the original's 2 and 4 were overstrike mode and query replace) |
| `running` | `10` | Keys that act while something is running |

Each buffer has its own key map: moving to another window, or another
buffer in the same window, takes you to that buffer's map, the one it was
left in. Zilch sends two keys then, for a file to bind if it wants to:
`<LeaveWindow>`, in the map being left (the original left insert and
overstrike mode on it, as it had you do before changing windows), then `<EnterWindow>`, in the one arrived in. Unbound, they do
nothing.

While a repeat count, a keyboard macro, keys typed ahead or a shell
command is running, the keys typed wait their turn, except those bound in
`running`: they act the moment they arrive. `default` binds
`{{interrupt ^C}}` there, and every file needs a key for it, or a runaway
macro couldn't be stopped. They also act in the Session log while it has a
shell (`session_shell` or `toggle_session_shell`), unless text is selected there. Only single keys
work there, and when nothing is running `^C` is looked up in the current map
like any other key.

Previews start in the first `nowrite` map (below) the file has keys for,
`readonly` in `default`, else in the first map. Help and the buffer
list start in the map that says `views`, which `default` calls
`view`: readonly's keys, less those that make no sense there; with no such
map, they start where previews do. None of them can leave it for a map that
could change them.
`enter_readonly_mode` puts a file in readonly, and `exit_readonly_mode`
takes it back to the map it came from. Help, previews
and the buffer list are closed with `close_view` or `leave_view` instead, which
leave a file in it;
bind one of them in readonly, and in the `views` map. `exit` exits Zilch from any of them, but
in a map with none of these (or `end_selection_or_close`), it closes them.

Zilch enters prompts by itself, so every file needs keys for them (copy
`default.md`'s if you don't want to change them). A file that binds
`enter_calc_mode` needs keys for the calculator too.

`mode_N` switches to key map N: `mode_7` to one of your own, and `mode_0`
back to control mode. Prompts and the calculator are only entered by their
own commands, so `mode_3` and `mode_6` do nothing.

### Defining maps

A line `%define N NAME SETTINGS` says what map N is like:

```
%define 1 insert indicator=I insert=split exit=control
%define 7 edit cursor=bar
```

| Setting | Means |
|---|---|
| `nowrite` (or `write`) | Commands can't change the text of a buffer in this map: they fail, saying so. Previews and readonly files are in the first such map, and help and the buffer list too, unless a map says `views` |
| `views` | Help and the buffer list start in this map, which is `nowrite` too |
| `indicator=I` | Shown before the buffer's name on the mode line of each window showing a buffer in this map (nothing after `=`: nothing shown); a single character, in place of the `R` that's there when `<ReadonlyClick>` is bound |
| `insert=split` (or `nosplit`) | While inserting, the rest of the line shows on the next row, as the original's insert mode did |
| `exit=previous` or `exit=NAME` | Where `end_selection_or_exit_insert_mode`, `exit_insert_mode_without_popping_mappings` and `exit_readonly_mode` go from it: the map the buffer was in before (if it began in this one, it stays), or the map named |
| `line=tint` (or `plain`) | The cursor's line is highlighted in the current window while in this map (not in the Session log), as `default`'s insert mode does: a shade of the terminal's background where its colours are known; `toggle_insert_line` turns it off and on everywhere |
| `cursor=block`, `bar`, `underline` or `default` | The terminal's cursor in this map, where the terminal can change it (`default`: its own); `blinking-block`, `blinking-bar` and `blinking-underline` blink |
| `menu` | After a key that begins longer sequences, such as `Alt+Z` in `default`, a menu of the keys that can follow pops up at once (with `zilch --no-popup-menu` they open only when asked for, by a click), with what the file's rows or the reference say they do (none unless given). While it's up, the arrows, Home, End, the page keys, Enter and Esc are the menu's: the page keys move by as much as shows (to the end or the top of a menu that isn't scrolled), Right goes into the menu an entry leads to, or across a column, Left goes back a level, or closes it at the first. A click outside it closes it and does what it does there, but on a button with no menu only closes it. It starts with nothing selected, so Enter does nothing, unless its key or click again does something: then that's the first entry, selected. A key that doesn't go on with those typed but begins longer sequences itself switches to its menu. In such a map, choosing a language (`change_mappings`) shows a menu of them too, at once: typing selects the first one that begins so |

What a line doesn't say is the first of each: write, no indicator,
`insert=nosplit`, `line=plain`, `exit=previous`, `cursor=default`. A map
the file doesn't define is as the original had it: insert shows `I`, goes
back to control mode and splits the line; readonly is `nowrite`. Maps 0,
1, 3, 5, 6 and 10 keep their names; 2, 4 and 7 to 9 can be given one, which
`%mode` and `exit=` then use, after the `%define`. Prompts, the calculator and `running`
take no settings but `cursor=`, as Zilch runs them itself. `default` defines
every map it uses, at the top of the file.

### Keyboard macros

A key can type other keys, as if you had typed them:

```
| {{macro <F1> = ^Q\\<Enter>}} | Leave insert mode and search backward again. |
```

The keys that run it come before `=`, and the keys it types after. Here, in
insert mode, `^Q` leaves insert mode, then `\` and Enter search backward for
the last string. Macro keys are exact: letters don't match the other case. A
macro isn't in `reference.md`, so its row needs a description.

If the keys end partway through a command, the next key typed goes on with
it; and in a map with `menu` (above), the menu of those that can follow
opens at once. From a click, the keys are for the window clicked on, which
becomes current first:

```
| {{macro <MenuClick> = ^K}} | The menu of everything on Alt, for that window. |
```

`<ReadonlyClick>` and `<ModifiedClick>` are clicks on the `R` and the `*`
before a mode line's buffer name (each pane of a window split side by side has
its own). The `R` is there when its click is bound, bright in a `nowrite` map;
a map with an `indicator` of one character shows that instead, bright too, and
its click can leave that map. The `*` is there when its click is bound, bright
once the buffer's changed. The window, or pane, clicked on becomes current
first, so it's its own map that's used.

`<SplitClick>`, `<SplitPaneClick>` and the clicks on the other buttons can
begin longer sequences, as keys can: `<SplitClick>v`. A click then opens the
menu of what can follow, at once. A second click on the button does what
`<SplitClick><SplitClick>` is bound to, which the menu leaves out; if that
isn't bound it closes the menu, which starts with nothing selected.

`<NameClick>` is a click on a buffer's name, whose window or pane becomes
current first. If it's bound the name is drawn as a button, and doesn't drag
the mode line or take its double-clicks. `{window}` in the `%menu` line of a
click is `pane` in a window split side by side, else `window`; `{file}` there
and in a row's description is `file` in its menu for a buffer with a file,
else `buffer`, as previews, diffs, help and the buffer list are. Such a menu leaves out `write_named_file` for a buffer with
no file or a preview, whose Save asks for a name, `preview` for one that
can't have a preview, and `change_mappings` for a preview, and `toggle_wrap` for one that isn't a diff, whose wrapping is its file's. Any menu leaves out
`ogz_keys_on` when the original Zilch's keys are on, and `ogz_keys_off`
when they're off.

`<MenuClick>` is a click on the `≡` near the end of a mode line, there when
it's bound. In the menu, a key that begins longer sequences shows the description
they share, or else the headings they're under; a `%menu` line gives it a
name instead, which its own menu has as its title, followed by the keys that
open it. In such a named menu, and a button's, each entry also shows a key
that does the same without the menu, if there is one (`default`'s Editing menu,
`Alt+Z e`, is made this way); the key that opens it, typed again, closes it.
A menu within a menu is where its `%menu` line is among the bindings:

```
%menu <C-A-e> Editing
%menu <C-A-e>m Move
```

A `%click` line makes a key a click on a button of the current pane's mode
line, one whose click opens a menu: the menu opens at once, by the button,
its title followed by the key, and the key again does what a second click
does, or closes the menu.

```
%click <C-A-s> <ModifiedClick>
```

These are different from the keys you remember with `start_remembering`
and `stop_remembering` and run with `udk_0` (`F4` in `default`), which
`udk_N` and `udk_replace_N` bind.

## An example

A section added at the end of a copy of `default.md`: a key of one's own,
and a map of arrow keys entered with F5.

```markdown
%mode control

## My keys

| | |
|---|---|
| {{goto_end_of_file \E}} | The very end of the file. |
| {{mode_7 <F5>}} | Key map 7, for the arrow keys. |

%mode 7

## Key map 7

| | |
|---|---|
| {{next_line <Down>}} | |
| {{previous_line <Up>}} | |
| {{next_word <Right>}} | |
| {{previous_word <Left>}} | |
| {{mode_0 <F5>}} | Back to control mode. |

%mode insert

## More insert-mode keys

| | |
|---|---|
| {{next_word <F6>}} | |
```

`\E` is only upper-case `E`: written `E`, it would match `e` too, and take it
from the Editing menu, which `e` opens in control mode. In key map 7, any key not bound there rings
the bell until F5 goes back.

To change a key `default` already binds, change its row rather than adding
another: two rows binding `^K` are an error, and only the later one works.
