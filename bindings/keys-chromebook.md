# Zilch's key test

- System: linux aarch64
- Terminal: xterm-256color
- Keys come by: control characters and escape sequences
- Brought up to date with the bindings since: the results are from the run on this terminal
- Bindings: default

Keys `default` uses: 110 work, of 126 tried (there are 126).
Other keys: 127 work, of 210 tried (there are 210).

Of the 16 keys it uses that don't work here, 10 have another that does what they do, wherever they do it (going through a menu doesn't count).

With no key that works here, 6 things:

- Save the current location (Alt+= sends nothing, in insert mode)
- Select from the bracket at the cursor to the one that matches it, both included; inside brackets, select them and what's between (Alt+] sends nothing)
- Select: the line's first character that isn't a space or tab, or its start if already there; in a line that wraps, from a later row, that row's start first (Shift+Home sends nothing)
- Select: end of the line; in a line that wraps, the end of the cursor's row first (Shift+End sends nothing)
- Select: up a window's height (Shift+Page Up sends nothing)
- Select: down a window's height (Shift+Page Down sends nothing)

These do what another key does instead, as they arrive as it: Ctrl+/ (as Ctrl+_), Shift+Backspace (as Backspace), Shift+Enter (as Enter), Ctrl+Backspace (as Ctrl+H), Ctrl+Alt+Enter (as Alt+Enter).

These it uses don't work here, and the keys that do what they do:

- Ctrl+/ arrives as Ctrl+_ (Make the line, or the selection's lines, comments; or if they all are, take that away): Ctrl+_ and Alt+/ work
- Alt+- sends nothing (Previous page): - and Alt+Page Down work
- Alt+= sends nothing (Save the current location): = works, but no key in insert mode
- Alt+] sends nothing (Select from the bracket at the cursor to the one that matches it, both included; inside brackets, select them and what's between): no other key
- Ctrl+Shift+K sends nothing (Delete the line): Ctrl+D works
- Ctrl+Shift+Z sends nothing (Redo): Ctrl+Y works
- Insert sends nothing (Insert mode): ` works
- Shift+Home sends nothing (Select: the line's first character that isn't a space or tab, or its start if already there; in a line that wraps, from a later row, that row's start first): no other key
- Shift+End sends nothing (Select: end of the line; in a line that wraps, the end of the cursor's row first): no other key
- Shift+Page Up sends nothing (Select: up a window's height): no other key
- Shift+Page Down sends nothing (Select: down a window's height): no other key
- Shift+Backspace arrives as Backspace (Delete the previous character and enter insert mode): Backspace works
- Shift+Enter arrives as Enter (Insert mode, starting a new line): Enter works
- Ctrl+Backspace arrives as Ctrl+H (Delete the previous word): Alt+Backspace and Ctrl+H work
- Ctrl+Alt+Enter arrives as Alt+Enter (In the find box's replace field, replace every match, or every one in the selection): Alt+Enter works
- Shift+Space sends nothing (Insert mode, typing a space): Space works; Up a window's height: Page Up works

## Keys `default` uses: Ctrl with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+A | works |  | Select the whole file, the cursor staying where it is |
| Ctrl+C | works |  | Copy the selection, or with nothing selected the cursor's line |
| Ctrl+D | works |  | Delete the line |
| Ctrl+F | works |  | Open the find box at the top of the window, searching forward as you type; in it, the next match, and the way is forward |
| Ctrl+G | works |  | Go to a line by its number |
| Ctrl+H | works |  | Delete the previous word |
| Ctrl+J | works |  | Go to the Session log window, where your shell is running, or from there close it and go back; the shell keeps running |
| Ctrl+K | works |  | Delete to the end of the line, leaving the line break, without keeping it to put back |
| Ctrl+L | works |  | Redraw the screen |
| Ctrl+O | works |  | Visit a file in a new window, or several: after a comma, on the same page; after a space, on a new one |
| Ctrl+P | works |  | List the buffers, to go to one |
| Ctrl+Q | works |  | Exit Zilch, asking whether to save the file if it's changed, or if others are, whether to save them all |
| Ctrl+R | works |  | Open the find box, looking back from the cursor |
| Ctrl+S | works |  | Save the current file |
| Ctrl+U | works |  | Delete back to the start of the line, without keeping it to put back |
| Ctrl+V | works |  | Put in what was copied: at the cursor, or a copied line above the cursor's line |
| Ctrl+X | works |  | Cut the selection, or the line |
| Ctrl+Y | works |  | Redo |
| Ctrl+Z | works |  | Undo |
| Ctrl+\ | works |  | Delete spaces and tabs around the cursor and enter insert mode |
| Ctrl+] | works |  | To the bracket that matches the one at the cursor, or just before it; inside brackets, to the one that closes them |
| Ctrl+_ | works |  | Make the line, or the selection's lines, comments; or if they all are, take that away |
| Ctrl+/ | arrives as Ctrl+_ | Char('7') with Control | Make the line, or the selection's lines, comments; or if they all are, take that away |

## Keys `default` uses: Alt with a letter

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+B | works |  | Back a word |
| Alt+C | works |  | In the find box, whether capitals count |
| Alt+E | works |  | The very end of the file |
| Alt+F | works |  | Forward a word |
| Alt+H | works |  | Top of the file |
| Alt+L | works |  | In the find box, whether it looks only in the selection it opened with |
| Alt+M | works |  | Start of the line, or its end if already there |
| Alt+N | works |  | Next procedure, with the comments above it |
| Alt+O | works |  | In the find box, whether only whole words match |
| Alt+P | works |  | Previous procedure, with the comments above it |
| Alt+Q | works |  | Save all modified files and exit, asking first about the text here if it's changed and has no file |
| Alt+R | works |  | In the find box, whether it's a regular expression |
| Alt+W | works |  | In the find box, whether only whole words match |
| Alt+X | works |  | This menu |
| Alt+Z | works |  | Opens a menu: Zilch |

## Keys `default` uses: Alt+Shift with a letter

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+Shift+E | works |  | Select: the very end of the file |
| Alt+Shift+H | works |  | Select: top of the file |
| Alt+Shift+M | works |  | Select: start of the line, or its end if already there |
| Alt+Shift+N | works |  | Select: next procedure, with the comments above it |
| Alt+Shift+P | works |  | Select: previous procedure, with the comments above it |
| Alt+Shift+Z | works |  | This menu |

## Keys `default` uses: Alt with a digit or symbol

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+1 | works |  | A repeat count for the next command |
| Alt+2 | works |  | A repeat count for the next command |
| Alt+3 | works |  | A repeat count for the next command |
| Alt+4 | works |  | A repeat count for the next command |
| Alt+5 | works |  | A repeat count for the next command |
| Alt+6 | works |  | A repeat count for the next command |
| Alt+7 | works |  | A repeat count for the next command |
| Alt+8 | works |  | A repeat count for the next command |
| Alt+9 | works |  | A repeat count for the next command |
| Alt+0 | works |  | A repeat count for the next command |
| Alt+- | sends nothing |  | Previous page |
| Alt+= | sends nothing |  | Save the current location |
| Alt+] | sends nothing |  | Select from the bracket at the cursor to the one that matches it, both included; inside brackets, select them and what's between |
| Alt+/ | works |  | Make the line, or the selection's lines, comments; or if they all are, take that away |
| Alt+` | works |  | Go to the Session log window, where your shell is running, or from there close it and go back; the shell keeps running |
| Alt+! | works |  | Write checkpoints |
| Alt+# | works |  | Go to a page by number; a new page starts as a copy of this one |
| Alt+^ | works |  | Go to the saved location |
| Alt+* | works |  | Go to the saved location and save the current one |
| Alt+( | works |  | Delete the next word |
| Alt++ | works |  | Next page |
| Alt+? | works |  | The help screen: every key and what it does |

## Keys `default` uses: Ctrl+Shift with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+Shift+K | sends nothing |  | Delete the line |
| Ctrl+Shift+Z | sends nothing |  | Redo |

## Keys `default` uses: Arrows, Home, End and the like

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Up | works |  | Up a line, staying in the same column; on the first line, to its start |
| Down | works |  | Down a line, staying in the same column; on the last line, to its end |
| Left | works |  | Back one character |
| Right | works |  | Forward one character |
| Home | works |  | The line's first character that isn't a space or tab, or its start if already there; in a line that wraps, from a later row, that row's start first |
| End | works |  | End of the line; in a line that wraps, the end of the cursor's row first |
| Page Up | works |  | Up a window's height |
| Page Down | works |  | Down a window's height |
| Insert | sends nothing |  | Insert mode |
| Delete | works |  | Delete the next character and enter insert mode |
| Backspace | works |  | Delete the previous character and enter insert mode |
| Enter | works |  | Insert mode, starting a new line |
| Tab | works |  | Say which key goes to insert mode, to type |
| Shift+Up | works |  | Select: up a line, staying in the same column; on the first line, to its start |
| Shift+Down | works |  | Select: down a line, staying in the same column; on the last line, to its end |
| Shift+Left | works |  | Select: back one character |
| Shift+Right | works |  | Select: forward one character |
| Shift+Home | sends nothing |  | Select: the line's first character that isn't a space or tab, or its start if already there; in a line that wraps, from a later row, that row's start first |
| Shift+End | sends nothing |  | Select: end of the line; in a line that wraps, the end of the cursor's row first |
| Shift+Page Up | sends nothing |  | Select: up a window's height |
| Shift+Page Down | sends nothing |  | Select: down a window's height |
| Shift+Backspace | arrives as Backspace | Backspace | Delete the previous character and enter insert mode |
| Shift+Enter | arrives as Enter | Enter | Insert mode, starting a new line |
| Shift+Tab | works |  | Exdent the line by 2, the cursor staying where it is in the text |
| Ctrl+Up | works |  | Scroll the text down one line |
| Ctrl+Down | works |  | Scroll the text up one line |
| Ctrl+Left | works |  | Back a word |
| Ctrl+Right | works |  | Forward a word |
| Ctrl+Home | works |  | Top of the file |
| Ctrl+End | works |  | The very end of the file |
| Ctrl+Delete | works |  | Delete the next word |
| Ctrl+Backspace | arrives as Ctrl+H | Char('h') with Control | Delete the previous word |
| Alt+Up | works |  | Move the line, or the selection's lines, above the line before |
| Alt+Down | works |  | Move the line, or the selection's lines, below the line after |
| Alt+Left | works |  | Back a word |
| Alt+Right | works |  | Forward a word |
| Alt+Page Up | works |  | Next page |
| Alt+Page Down | works |  | Previous page |
| Alt+Delete | works |  | Delete the next word |
| Alt+Backspace | works |  | Delete the previous word |
| Alt+Enter | works |  | In the find box's replace field, replace every match, or every one in the selection |
| Ctrl+Shift+Left | works |  | Select: back a word |
| Ctrl+Shift+Right | works |  | Select: forward a word |
| Ctrl+Shift+Home | works |  | Select: top of the file |
| Ctrl+Shift+End | works |  | Select: the very end of the file |
| Alt+Shift+Up | works |  | Move the line, or the selection's lines, above the line before |
| Alt+Shift+Down | works |  | Move the line, or the selection's lines, below the line after |
| Alt+Shift+Left | works |  | Select: back a word |
| Alt+Shift+Right | works |  | Select: forward a word |
| Ctrl+Alt+Left | works |  | In a file whose lines don't wrap, scroll every line a screen to the left, the cursor coming along if it would leave what's shown |
| Ctrl+Alt+Right | works |  | In a file whose lines don't wrap, scroll every line a screen to the right, no further than the longest line shown needs, the cursor coming along if it would leave what's shown |
| Ctrl+Alt+Enter | arrives as Alt+Enter | Enter with Alt | In the find box's replace field, replace every match, or every one in the selection |
| Shift+Space | sends nothing |  | Insert mode, typing a space |

## Keys `default` uses: Function keys

| Key | | Terminal sent | Used for |
|---|---|---|---|
| F1 | works |  | The help screen: every key and what it does |
| F3 | works |  | Search again, forward or backward as the last search went; with lines selected, only in them, from their start |
| F4 | works |  | Run the remembered keys, macro 0 |

## Keys `default` uses: The terminal's focus

| Key | | Terminal sent | Used for |
|---|---|---|---|
| The terminal losing focus | works |  | So ^V won't put in an old copy |
| The terminal gaining focus | works |  | Look at once for files changed outside Zilch |

## Other keys: Ctrl with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+B | works |  |  |
| Ctrl+E | works |  |  |
| Ctrl+N | works |  |  |
| Ctrl+T | sends nothing |  |  |
| Ctrl+W | works |  |  |
| Ctrl+Space | sends nothing |  |  |
| Ctrl+^ | sends nothing |  |  |
| Ctrl+1 | arrives as 1 | Char('1') |  |
| Ctrl+2 | arrives as Ctrl+Space | Char(' ') with Control |  |
| Ctrl+3 | sends nothing |  |  |
| Ctrl+4 | arrives as Ctrl+\ | Char('4') with Control |  |
| Ctrl+5 | arrives as Ctrl+] | Char('5') with Control |  |
| Ctrl+6 | arrives as Ctrl+^ | Char('6') with Control |  |
| Ctrl+7 | arrives as Ctrl+_ | Char('7') with Control |  |
| Ctrl+8 | sends nothing |  |  |
| Ctrl+9 | arrives as 9 | Char('9') |  |
| Ctrl+0 | sends nothing |  |  |
| Ctrl+- | sends nothing |  |  |
| Ctrl+= | sends nothing |  |  |
| Ctrl+; | sends nothing |  |  |
| Ctrl+' | sends nothing |  |  |
| Ctrl+, | sends nothing |  |  |
| Ctrl+. | sends nothing |  |  |
| Ctrl+` | sends nothing |  |  |

## Other keys: Alt with a letter

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+A | works |  |  |
| Alt+D | works |  |  |
| Alt+G | works |  |  |
| Alt+I | works |  |  |
| Alt+J | works |  |  |
| Alt+K | works |  |  |
| Alt+S | works |  |  |
| Alt+T | works |  |  |
| Alt+U | works |  |  |
| Alt+V | works |  |  |
| Alt+Y | works |  |  |

## Other keys: Alt+Shift with a letter

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+Shift+A | works |  |  |
| Alt+Shift+B | works |  |  |
| Alt+Shift+C | works |  |  |
| Alt+Shift+D | works |  |  |
| Alt+Shift+F | works |  |  |
| Alt+Shift+G | works |  |  |
| Alt+Shift+I | sends nothing |  |  |
| Alt+Shift+J | works |  |  |
| Alt+Shift+K | works |  |  |
| Alt+Shift+L | works |  |  |
| Alt+Shift+O | arrives as O | Char('O') with Shift |  |
| Alt+Shift+Q | works |  |  |
| Alt+Shift+R | works |  |  |
| Alt+Shift+S | works |  |  |
| Alt+Shift+T | works |  |  |
| Alt+Shift+U | works |  |  |
| Alt+Shift+V | works |  |  |
| Alt+Shift+W | works |  |  |
| Alt+Shift+X | works |  |  |
| Alt+Shift+Y | works |  |  |

## Other keys: Alt with a digit or symbol

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+[ | sends nothing |  |  |
| Alt+\ | works |  |  |
| Alt+; | works |  |  |
| Alt+' | works |  |  |
| Alt+, | works |  |  |
| Alt+. | works |  |  |
| Alt+@ | works |  |  |
| Alt+$ | works |  |  |
| Alt+% | works |  |  |
| Alt+& | works |  |  |
| Alt+) | works |  |  |
| Alt+_ | works |  |  |
| Alt+{ | works |  |  |
| Alt+} | works |  |  |
| Alt+\| | works |  |  |
| Alt+: | works |  |  |
| Alt+" | works |  |  |
| Alt+< | works |  |  |
| Alt+> | works |  |  |
| Alt+~ | works |  |  |

## Other keys: Ctrl+Alt with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+Alt+A | works |  |  |
| Ctrl+Alt+B | works |  |  |
| Ctrl+Alt+C | works |  |  |
| Ctrl+Alt+D | works |  |  |
| Ctrl+Alt+E | works |  |  |
| Ctrl+Alt+F | works |  |  |
| Ctrl+Alt+G | works |  |  |
| Ctrl+Alt+H | works |  |  |
| Ctrl+Alt+J | works |  |  |
| Ctrl+Alt+K | works |  |  |
| Ctrl+Alt+L | works |  |  |
| Ctrl+Alt+N | works |  |  |
| Ctrl+Alt+O | works |  |  |
| Ctrl+Alt+P | works |  |  |
| Ctrl+Alt+Q | works |  |  |
| Ctrl+Alt+R | works |  |  |
| Ctrl+Alt+S | works |  |  |
| Ctrl+Alt+T | works |  |  |
| Ctrl+Alt+U | works |  |  |
| Ctrl+Alt+V | works |  |  |
| Ctrl+Alt+W | works |  |  |
| Ctrl+Alt+X | works |  |  |
| Ctrl+Alt+Y | works |  |  |
| Ctrl+Alt+Z | sends nothing |  |  |
| Ctrl+Alt+1 | arrives as Alt+1 | Char('1') with Alt |  |
| Ctrl+Alt+2 | arrives as Alt+2 | Char('2') with Alt |  |
| Ctrl+Alt+3 | arrives as Alt+3 | Char('3') with Alt |  |
| Ctrl+Alt+4 | arrives as Alt+4 | Char('4') with Alt |  |
| Ctrl+Alt+5 | arrives as Alt+5 | Char('5') with Alt |  |
| Ctrl+Alt+6 | arrives as Alt+6 | Char('6') with Alt |  |
| Ctrl+Alt+7 | arrives as Alt+7 | Char('7') with Alt |  |
| Ctrl+Alt+8 | arrives as Alt+8 | Char('8') with Alt |  |
| Ctrl+Alt+9 | arrives as Alt+9 | Char('9') with Alt |  |
| Ctrl+Alt+0 | arrives as Alt+0 | Char('0') with Alt |  |
| Ctrl+Alt+- | arrives as Alt+- | Char('-') with Alt |  |
| Ctrl+Alt+= | arrives as Alt+= | Char('=') with Alt |  |
| Ctrl+Alt+] | arrives as Alt+] | Char(']') with Alt |  |
| Ctrl+Alt+\ | arrives as Alt+\ | Char('\\') with Alt |  |
| Ctrl+Alt+; | arrives as Alt+; | Char(';') with Alt |  |
| Ctrl+Alt+' | arrives as Alt+' | Char('\'') with Alt |  |
| Ctrl+Alt+, | arrives as Alt+, | Char(',') with Alt |  |
| Ctrl+Alt+. | sends nothing |  |  |
| Ctrl+Alt+/ | arrives as Alt+/ | Char('/') with Alt |  |
| Ctrl+Alt+` | arrives as Alt+` | Char('`') with Alt |  |

## Other keys: Ctrl+Shift with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+Shift+A | sends nothing |  |  |
| Ctrl+Shift+B | sends nothing |  |  |
| Ctrl+Shift+C | arrives as Ctrl+C | Char('c') with Control |  |
| Ctrl+Shift+D | sends nothing |  |  |
| Ctrl+Shift+E | sends nothing |  |  |
| Ctrl+Shift+F | sends nothing |  |  |
| Ctrl+Shift+G | sends nothing |  |  |
| Ctrl+Shift+H | sends nothing |  |  |
| Ctrl+Shift+I | sends nothing |  |  |
| Ctrl+Shift+J | sends nothing |  |  |
| Ctrl+Shift+L | sends nothing |  |  |
| Ctrl+Shift+M | sends nothing |  |  |
| Ctrl+Shift+N | sends nothing |  |  |
| Ctrl+Shift+O | sends nothing |  |  |
| Ctrl+Shift+P | sends nothing |  |  |
| Ctrl+Shift+Q | sends nothing |  |  |
| Ctrl+Shift+R | sends nothing |  |  |
| Ctrl+Shift+S | sends nothing |  |  |
| Ctrl+Shift+T | sends nothing |  |  |
| Ctrl+Shift+U | sends nothing |  |  |
| Ctrl+Shift+V | arrives as a paste | Paste |  |
| Ctrl+Shift+W | sends nothing |  |  |
| Ctrl+Shift+X | sends nothing |  |  |
| Ctrl+Shift+Y | sends nothing |  |  |

## Other keys: Arrows, Home, End and the like

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+Space | works |  |  |
| Shift+Insert | sends nothing |  |  |
| Shift+Delete | works |  |  |
| Ctrl+Page Up | works |  |  |
| Ctrl+Page Down | works |  |  |
| Ctrl+Insert | sends nothing |  |  |
| Ctrl+Enter | arrives as Enter | Enter |  |
| Ctrl+Tab | sends nothing |  |  |
| Alt+Home | works |  |  |
| Alt+End | works |  |  |
| Alt+Insert | sends nothing |  |  |
| Ctrl+Shift+Up | works |  |  |
| Ctrl+Shift+Down | works |  |  |
| Ctrl+Shift+Page Up | works |  |  |
| Ctrl+Shift+Page Down | works |  |  |
| Ctrl+Shift+Insert | sends nothing |  |  |
| Ctrl+Shift+Delete | works |  |  |
| Ctrl+Shift+Backspace | arrives as Ctrl+H | Char('h') with Control |  |
| Ctrl+Shift+Enter | arrives as Enter | Enter |  |
| Ctrl+Shift+Tab | sends nothing |  |  |
| Alt+Shift+Home | works |  |  |
| Alt+Shift+End | works |  |  |
| Alt+Shift+Page Up | works |  |  |
| Alt+Shift+Page Down | works |  |  |
| Alt+Shift+Insert | sends nothing |  |  |
| Alt+Shift+Delete | works |  |  |
| Alt+Shift+Backspace | arrives as Alt+Backspace | Backspace with Alt |  |
| Alt+Shift+Enter | arrives as Alt+Enter | Enter with Alt |  |
| Ctrl+Alt+Up | works |  |  |
| Ctrl+Alt+Down | works |  |  |
| Ctrl+Alt+Home | works |  |  |
| Ctrl+Alt+End | works |  |  |
| Ctrl+Alt+Page Up | works |  |  |
| Ctrl+Alt+Page Down | works |  |  |
| Ctrl+Alt+Insert | sends nothing |  |  |

## Other keys: Function keys

| Key | | Terminal sent | Used for |
|---|---|---|---|
| F2 | works |  |  |
| F5 | works |  |  |
| F6 | works |  |  |
| F7 | works |  |  |
| F8 | works |  |  |
| F9 | works |  |  |
| F10 | works |  |  |
| F11 | works |  |  |
| F12 | works |  |  |
| Shift+F1 | works |  |  |
| Shift+F2 | works |  |  |
| Shift+F3 | sends nothing |  |  |
| Shift+F4 | works |  |  |
| Shift+F5 | works |  |  |
| Shift+F6 | works |  |  |
| Shift+F7 | works |  |  |
| Shift+F8 | works |  |  |
| Shift+F9 | works |  |  |
| Shift+F10 | works |  |  |
| Shift+F11 | works |  |  |
| Shift+F12 | works |  |  |
| Ctrl+F1 | works |  |  |
| Ctrl+F2 | works |  |  |
| Ctrl+F3 | sends nothing |  |  |
| Ctrl+F5 | works |  |  |
| Ctrl+F6 | works |  |  |
| Ctrl+F7 | works |  |  |
| Ctrl+F8 | works |  |  |
| Ctrl+F9 | works |  |  |
| Ctrl+F10 | works |  |  |
| Ctrl+F11 | works |  |  |
| Ctrl+F12 | works |  |  |

## The last things received

- asked for Ctrl+Shift+O, after 0 ms: FocusGained
- asked for Ctrl+Shift+O, after 3004 ms: Char(' ')
- asked for Ctrl+Shift+P, after 481 ms: Char(' ')
- asked for Ctrl+Shift+Q, after 489 ms: Char(' ')
- asked for Ctrl+Shift+R, after 759 ms: Char(' ')
- asked for Ctrl+Shift+S, after 3144 ms: Char(' ')
- asked for Ctrl+Shift+T, after 746 ms: Char(' ')
- asked for Ctrl+Shift+U, after 1371 ms: Char(' ')
- asked for Ctrl+Shift+V, after 6254 ms: a paste of 0 characters
- asked for Ctrl+Shift+W, after 1864 ms: Char(' ')
- asked for Ctrl+Shift+X, after 2336 ms: Char(' ')
- asked for Ctrl+Shift+Y, after 2280 ms: Char(' ')
- asked for Alt+Space, after 4004 ms: Char(' ') with Alt
- asked for Shift+Insert, after 4477 ms: Char(' ')
- asked for Shift+Delete, after 4618 ms: Delete with Shift
- asked for Ctrl+Page Up, after 6470 ms: PageUp with Control
- asked for Ctrl+Page Down, after 1156 ms: PageDown with Control
- asked for Ctrl+Insert, after 2262 ms: Char(' ')
- asked for Ctrl+Enter, after 2641 ms: Enter
- asked for Ctrl+Tab, after 3690 ms: FocusLost
- asked for Ctrl+Tab, after 2039 ms: FocusGained
- asked for Ctrl+Tab, after 1043 ms: Char(' ')
- asked for Alt+Home, after 3936 ms: Home with Alt
- asked for Alt+End, after 1029 ms: End with Alt
- asked for Alt+Insert, after 2125 ms: Char(' ')
- asked for Ctrl+Shift+Page Up, after 7162 ms: PageUp with Shift+Control
- asked for Ctrl+Shift+Page Down, after 553 ms: PageUp with Shift+Control
- asked for Ctrl+Shift+Insert, after 1411 ms: PageUp with Shift+Control
- asked for Ctrl+Shift+Delete, after 2983 ms: Backspace
- asked for Ctrl+Shift+Insert, after 385 ms: Backspace
- asked for Ctrl+Shift+Page Down, after 274 ms: Backspace
- asked for Ctrl+Shift+Page Up, after 1938 ms: PageUp with Shift+Control
- asked for Ctrl+Shift+Page Down, after 855 ms: PageDown with Shift+Control
- asked for Ctrl+Shift+Insert, after 2089 ms: Char(' ')
- asked for Ctrl+Shift+Delete, after 3624 ms: Delete with Shift+Control
- asked for Ctrl+Shift+Backspace, after 5757 ms: Char('h') with Control
- asked for Ctrl+Shift+Enter, after 7489 ms: Enter
- asked for Ctrl+Shift+Tab, after 4109 ms: FocusLost
- asked for Ctrl+Shift+Tab, after 2618 ms: FocusGained
- asked for Ctrl+Shift+Tab, after 1556 ms: Char(' ')
- asked for Alt+Shift+Home, after 8415 ms: Home with Shift+Alt
- asked for Alt+Shift+End, after 2052 ms: End with Shift+Alt
- asked for Alt+Shift+Page Up, after 6648 ms: PageUp with Shift+Alt
- asked for Alt+Shift+Page Down, after 1531 ms: PageDown with Shift+Alt
- asked for Alt+Shift+Insert, after 2000 ms: Char(' ')
- asked for Alt+Shift+Delete, after 2997 ms: Delete with Shift+Alt
- asked for Alt+Shift+Backspace, after 5245 ms: Backspace with Alt
- asked for Alt+Shift+Enter, after 7701 ms: Enter with Alt
- asked for Ctrl+Alt+Up, after 7658 ms: Up with Control+Alt
- asked for Ctrl+Alt+Down, after 1264 ms: Down with Control+Alt
- asked for Ctrl+Alt+Home, after 3239 ms: Home with Control+Alt
- asked for Ctrl+Alt+End, after 1125 ms: End with Control+Alt
- asked for Ctrl+Alt+Page Up, after 3232 ms: PageUp with Control+Alt
- asked for Ctrl+Alt+Page Down, after 1284 ms: PageDown with Control+Alt
- asked for Ctrl+Alt+Insert, after 4186 ms: Char(' ')
- asked for F2, after 4321 ms: F(2)
- asked for F5, after 1871 ms: F(5)
- asked for F6, after 891 ms: F(6)
- asked for F7, after 752 ms: F(7)
- asked for F8, after 668 ms: F(8)
- asked for F9, after 687 ms: F(9)
- asked for F10, after 1475 ms: F(10)
- asked for F11, after 1480 ms: F(11)
- asked for F12, after 1280 ms: F(12)
- asked for Shift+F1, after 4618 ms: F(1) with Shift
- asked for Shift+F2, after 1606 ms: F(2) with Shift
- asked for Shift+F3, after 3821 ms: Char(' ')
- asked for Shift+F4, after 965 ms: F(4) with Shift
- asked for Shift+F5, after 914 ms: F(5) with Shift
- asked for Shift+F6, after 1098 ms: F(6) with Shift
- asked for Shift+F7, after 953 ms: F(7) with Shift
- asked for Shift+F8, after 866 ms: F(8) with Shift
- asked for Shift+F9, after 780 ms: F(9) with Shift
- asked for Shift+F10, after 2500 ms: F(10) with Shift
- asked for Shift+F11, after 3006 ms: F(10) with Shift
- asked for Shift+F12, after 2972 ms: Backspace
- asked for Shift+F11, after 789 ms: Backspace
- asked for Shift+F10, after 2407 ms: F(10) with Shift
- asked for Shift+F11, after 698 ms: F(11) with Shift
- asked for Shift+F12, after 910 ms: F(12) with Shift
- asked for Ctrl+F1, after 4375 ms: F(1) with Control
- asked for Ctrl+F2, after 940 ms: F(2) with Control
- asked for Ctrl+F3, after 2484 ms: Char(' ')
- asked for Ctrl+F5, after 1013 ms: F(4) with Control
- asked for Ctrl+F6, after 1937 ms: Backspace
- asked for Ctrl+F5, after 5954 ms: F(5) with Control
- asked for Ctrl+F6, after 825 ms: F(6) with Control
- asked for Ctrl+F7, after 771 ms: F(7) with Control
- asked for Ctrl+F8, after 881 ms: F(8) with Control
- asked for Ctrl+F9, after 1501 ms: F(9) with Control
- asked for Ctrl+F10, after 945 ms: F(10) with Control
- asked for Ctrl+F11, after 2095 ms: F(11) with Control
- asked for Ctrl+F12, after 3111 ms: F(12) with Control
