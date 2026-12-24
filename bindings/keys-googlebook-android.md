# Zilch's key test

- System: linux aarch64
- Terminal: xterm-256color
- Keys come by: control characters and escape sequences
- Bindings: new

Keys `new` uses: 100 work, of 117 tried (there are 117).
Other keys: 93 work, of 181 tried (there are 181).

These it uses don't work here:

- Ctrl+Space sends nothing (In a keyboard macro: you type the answer)
- Ctrl+_ sends nothing (Make the line, or the selection's lines, comments; or if they all are, take that away)
- Ctrl+/ sends nothing (Make the line, or the selection's lines, comments; or if they all are, take that away)
- Ctrl+Shift+K sends nothing (Delete the line)
- Ctrl+Shift+Z sends nothing (Redo)
- Ctrl+Shift+2 arrives as Ctrl+Space (In a keyboard macro: you type the answer)
- Shift+Page Up sends nothing (Up a window's height)
- Shift+Page Down sends nothing (Down a window's height)
- Shift+Backspace arrives as Backspace (Delete the previous character)
- Shift+Return arrives as Return (End the line and start a new one with the same indentation)
- Ctrl+Backspace arrives as Ctrl+H (Delete the previous word)
- Alt+Up arrives as Ctrl+Up (Move the line, or the selection's lines, above the line before)
- Alt+Down arrives as Ctrl+Down (Move the line, or the selection's lines, below the line after)
- Alt+Left arrives as Ctrl+Left (Back a word)
- Alt+Right arrives as Ctrl+Right (Forward a word)
- Ctrl+Shift+Left sends nothing (Back a word)
- Shift+Space sends nothing (Up a window's height)

## Keys `new` uses: Ctrl with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+A | works |  | Select the whole file, the cursor staying where it is |
| Ctrl+C | works |  | Copy the selection, or with nothing selected the cursor's line |
| Ctrl+D | works |  | Delete the line |
| Ctrl+E | works |  | End of the answer |
| Ctrl+F | works |  | Search forward, selecting the match |
| Ctrl+G | works |  | Go to a line by its number |
| Ctrl+H | works |  | Delete the previous word |
| Ctrl+J | works |  | Go to the Session log window, where your shell is running, or from there close it and go back; the shell keeps running |
| Ctrl+K | works |  | Delete to the end of the line, leaving the line break |
| Ctrl+L | works |  | Redraw the screen |
| Ctrl+O | works |  | Visit a file in a new window, or several: after a comma, on the same page; after a space, on a new one |
| Ctrl+P | works |  | List the buffers, to go to one |
| Ctrl+Q | works |  | Exit Zilch, asking whether to save the file if it's changed, or if others are, whether to save them all |
| Ctrl+R | works |  | Query replace one string with another, starting with any text selected |
| Ctrl+S | works |  | Save the current file |
| Ctrl+U | works |  | Delete back to the start |
| Ctrl+V | works |  | Put in what was copied: at the cursor, or a copied line above the cursor's line |
| Ctrl+X | works |  | Cut the selection, or the line |
| Ctrl+Y | works |  | Redo |
| Ctrl+Z | works |  | Undo |
| Ctrl+Space | sends nothing |  | In a keyboard macro: you type the answer |
| Ctrl+\ | works |  | Search backward, selecting the match |
| Ctrl+] | works |  | To the bracket that matches the one at the cursor, or just before it; inside brackets, to the one that closes them |
| Ctrl+_ | sends nothing |  | Make the line, or the selection's lines, comments; or if they all are, take that away |
| Ctrl+/ | sends nothing |  | Make the line, or the selection's lines, comments; or if they all are, take that away |

## Keys `new` uses: Alt with a letter

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+B | works |  | Back a word |
| Alt+F | works |  | Forward a word |
| Alt+Q | works |  | Save all modified files and exit, asking first about the text here if it's changed and has no file |
| Alt+R | works |  | Redraw the screen |

## Keys `new` uses: Alt+Shift with a letter

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+Shift+E | works |  | Enlarge the window by one line, as dragging its mode line down would, squashing others to their mode lines if it must |
| Alt+Shift+N | works |  | Go to the window below, or the top one from the bottom, to the pane last used in it |
| Alt+Shift+P | works |  | Go to the window above, or the bottom one from the top, to the pane last used in it |
| Alt+Shift+S | works |  | Shrink the window by one line, giving it back where it came from |

## Keys `new` uses: Alt with a digit or symbol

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
| Alt+- | works |  | Previous page |
| Alt+= | works |  | Save the current location |
| Alt+] | works |  | Select from the bracket at the cursor to the one that matches it, both included; inside brackets, select them and what's between |
| Alt+/ | works |  | Make the line, or the selection's lines, comments; or if they all are, take that away |
| Alt+` | works |  | Go to the Session log window, where your shell is running, or from there close it and go back; the shell keeps running |
| Alt+! | works |  | Write checkpoints |
| Alt+# | works |  | Go to a page by number; a new page starts as a copy of this one |
| Alt+% | works |  | Query replace one string with another, starting with any text selected |
| Alt+^ | works |  | Go to the saved location |
| Alt+* | works |  | Go to the saved location and save the current one |
| Alt+( | works |  | Delete the next word |
| Alt++ | works |  | Next page |
| Alt+< | works |  | Back to a procedure, with the comments above it |
| Alt+> | works |  | Forward to a procedure, with the comments above it |
| Alt+? | works |  | The help screen: every key and what it does |

## Keys `new` uses: Ctrl+Alt with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+Alt+E | works |  | Editing |
| Ctrl+Alt+F | works |  | Opens a menu: This file |
| Ctrl+Alt+P | works |  | Opens a menu: This pane |
| Ctrl+Alt+W | works |  | Opens a menu: This window |
| Ctrl+Alt+Z | works |  | Opens a menu: Zilch |

## Keys `new` uses: Ctrl+Shift with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+Shift+K | sends nothing |  | Delete the line |
| Ctrl+Shift+Z | sends nothing |  | Redo |
| Ctrl+Shift+2 | arrives as Ctrl+Space | Char(' ') with Control | In a keyboard macro: you type the answer |

## Keys `new` uses: Arrows, Home, End and the like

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
| Delete | works |  | Delete the next character |
| Backspace | works |  | Delete the previous character |
| Return | works |  | End the line and start a new one with the same indentation |
| Tab | works |  | To the indent if before it, else the next tab stop |
| Shift+Up | works |  | Up a line, staying in the same column; on the first line, to its start |
| Shift+Down | works |  | Down a line, staying in the same column; on the last line, to its end |
| Shift+Left | works |  | Back one character |
| Shift+Right | works |  | Forward one character |
| Shift+Home | works |  | The line's first character that isn't a space or tab, or its start if already there; in a line that wraps, from a later row, that row's start first |
| Shift+End | works |  | End of the line; in a line that wraps, the end of the cursor's row first |
| Shift+Page Up | sends nothing |  | Up a window's height |
| Shift+Page Down | sends nothing |  | Down a window's height |
| Shift+Backspace | arrives as Backspace | Backspace | Delete the previous character |
| Shift+Return | arrives as Return | Enter | End the line and start a new one with the same indentation |
| Shift+Tab | works |  | Exdent the line by 2, the cursor staying where it is in the text |
| Ctrl+Up | works |  | Scroll the text down one line |
| Ctrl+Down | works |  | Scroll the text up one line |
| Ctrl+Left | works |  | Back a word |
| Ctrl+Right | works |  | Forward a word |
| Ctrl+Home | works |  | Top of the file |
| Ctrl+End | works |  | The very end of the file |
| Ctrl+Delete | works |  | Delete the next word |
| Ctrl+Backspace | arrives as Ctrl+H | Char('h') with Control | Delete the previous word |
| Alt+Up | arrives as Ctrl+Up | Up with Control | Move the line, or the selection's lines, above the line before |
| Alt+Down | arrives as Ctrl+Down | Down with Control | Move the line, or the selection's lines, below the line after |
| Alt+Left | arrives as Ctrl+Left | Left with Control | Back a word |
| Alt+Right | arrives as Ctrl+Right | Right with Control | Forward a word |
| Alt+Delete | works |  | Delete the next word |
| Alt+Backspace | works |  | Delete the previous word |
| Ctrl+Shift+Up | works |  | Back to a procedure, with the comments above it |
| Ctrl+Shift+Down | works |  | Forward to a procedure, with the comments above it |
| Ctrl+Shift+Left | sends nothing |  | Back a word |
| Ctrl+Shift+Right | works |  | Forward a word |
| Ctrl+Shift+Home | works |  | Top of the file |
| Ctrl+Shift+End | works |  | The very end of the file |
| Alt+Shift+Up | works |  | Move the line, or the selection's lines, above the line before |
| Alt+Shift+Down | works |  | Move the line, or the selection's lines, below the line after |
| Alt+Shift+Left | works |  | Back a word |
| Alt+Shift+Right | works |  | Forward a word |
| Shift+Space | sends nothing |  | Up a window's height |

## Keys `new` uses: Function keys

| Key | | Terminal sent | Used for |
|---|---|---|---|
| F1 | works |  | The help screen: every key and what it does |
| F3 | works |  | Search again, forward or backward as the last search went |
| F4 | works |  | Run the remembered keys, macro 0 |

## Other keys: Ctrl with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+B | works |  |  |
| Ctrl+N | works |  |  |
| Ctrl+T | works |  |  |
| Ctrl+W | works |  |  |
| Ctrl+^ | sends nothing |  |  |

## Other keys: Alt with a letter

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+A | works |  |  |
| Alt+C | works |  |  |
| Alt+D | sends nothing |  |  |
| Alt+E | works |  |  |
| Alt+G | works |  |  |
| Alt+H | works |  |  |
| Alt+I | works |  |  |
| Alt+J | works |  |  |
| Alt+K | sends nothing |  |  |
| Alt+L | works |  |  |
| Alt+M | works |  |  |
| Alt+N | works |  |  |
| Alt+O | works |  |  |
| Alt+P | works |  |  |
| Alt+S | sends nothing |  |  |
| Alt+T | sends nothing |  |  |
| Alt+U | works |  |  |
| Alt+V | sends nothing |  |  |
| Alt+W | sends nothing |  |  |
| Alt+X | works |  |  |
| Alt+Y | works |  |  |
| Alt+Z | works |  |  |

## Other keys: Alt+Shift with a letter

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+Shift+A | works |  |  |
| Alt+Shift+B | works |  |  |
| Alt+Shift+C | works |  |  |
| Alt+Shift+D | works |  |  |
| Alt+Shift+F | works |  |  |
| Alt+Shift+G | works |  |  |
| Alt+Shift+H | works |  |  |
| Alt+Shift+I | works |  |  |
| Alt+Shift+J | works |  |  |
| Alt+Shift+K | works |  |  |
| Alt+Shift+L | works |  |  |
| Alt+Shift+M | works |  |  |
| Alt+Shift+O | sends nothing |  |  |
| Alt+Shift+Q | works |  |  |
| Alt+Shift+R | works |  |  |
| Alt+Shift+T | works |  |  |
| Alt+Shift+U | works |  |  |
| Alt+Shift+V | works |  |  |
| Alt+Shift+W | works |  |  |
| Alt+Shift+X | works |  |  |
| Alt+Shift+Y | works |  |  |
| Alt+Shift+Z | works |  |  |

## Other keys: Alt with a digit or symbol

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+[ | sends nothing |  |  |
| Alt+\ | works |  |  |
| Alt+; | works |  |  |
| Alt+' | arrives as Alt+` | Char('`') with Alt |  |
| Alt+, | works |  |  |
| Alt+. | sends nothing |  |  |
| Alt+@ | works |  |  |
| Alt+$ | works |  |  |
| Alt+& | works |  |  |
| Alt+) | works |  |  |
| Alt+_ | works |  |  |
| Alt+{ | works |  |  |
| Alt+} | works |  |  |
| Alt+\| | works |  |  |
| Alt+: | works |  |  |
| Alt+" | arrives as Alt+~ | Char('~') with Alt |  |
| Alt+~ | works |  |  |

## Other keys: Ctrl+Alt with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+Alt+A | works |  |  |
| Ctrl+Alt+B | works |  |  |
| Ctrl+Alt+C | works |  |  |
| Ctrl+Alt+D | works |  |  |
| Ctrl+Alt+G | works |  |  |
| Ctrl+Alt+H | works |  |  |
| Ctrl+Alt+J | works |  |  |
| Ctrl+Alt+K | works |  |  |
| Ctrl+Alt+L | works |  |  |
| Ctrl+Alt+N | works |  |  |
| Ctrl+Alt+O | works |  |  |
| Ctrl+Alt+Q | works |  |  |
| Ctrl+Alt+R | works |  |  |
| Ctrl+Alt+S | works |  |  |
| Ctrl+Alt+T | works |  |  |
| Ctrl+Alt+U | works |  |  |
| Ctrl+Alt+V | works |  |  |
| Ctrl+Alt+X | works |  |  |
| Ctrl+Alt+Y | works |  |  |

## Other keys: Ctrl+Shift with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+Shift+A | sends nothing |  |  |
| Ctrl+Shift+B | sends nothing |  |  |
| Ctrl+Shift+C | sends nothing |  |  |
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
| Alt+Space | sends nothing |  |  |
| Insert | sends nothing |  |  |
| Shift+Insert | sends nothing |  |  |
| Shift+Delete | arrives as Delete | Delete |  |
| Ctrl+Page Up | arrives as Page Up | PageUp |  |
| Ctrl+Page Down | arrives as Page Down | PageDown |  |
| Ctrl+Insert | sends nothing |  |  |
| Ctrl+Return | arrives as Return | Enter |  |
| Ctrl+Tab | sends nothing |  |  |
| Alt+Home | works |  |  |
| Alt+End | works |  |  |
| Alt+Page Up | arrives as Page Up | PageUp |  |
| Alt+Page Down | arrives as Page Down | PageDown |  |
| Alt+Insert | sends nothing |  |  |
| Alt+Return | works |  |  |
| Ctrl+Shift+Page Up | arrives as Page Up | PageUp |  |
| Ctrl+Shift+Page Down | arrives as Page Down | PageDown |  |
| Ctrl+Shift+Insert | sends nothing |  |  |
| Ctrl+Shift+Delete | arrives as Delete | Delete |  |
| Ctrl+Shift+Backspace | arrives as Ctrl+H | Char('h') with Control |  |
| Ctrl+Shift+Return | arrives as Return | Enter |  |
| Ctrl+Shift+Tab | sends nothing |  |  |
| Alt+Shift+Home | arrives as Home | Home |  |
| Alt+Shift+End | arrives as Alt+End | End with Alt |  |
| Alt+Shift+Page Up | arrives as Page Up | PageUp |  |
| Alt+Shift+Page Down | arrives as Page Down | PageDown |  |
| Alt+Shift+Insert | sends nothing |  |  |
| Alt+Shift+Delete | arrives as Delete | Delete |  |
| Alt+Shift+Backspace | arrives as Alt+Backspace | Backspace with Alt |  |
| Alt+Shift+Return | arrives as Alt+Return | Enter with Alt |  |
| Ctrl+Alt+Up | works |  |  |
| Ctrl+Alt+Down | works |  |  |
| Ctrl+Alt+Left | works |  |  |
| Ctrl+Alt+Right | works |  |  |
| Ctrl+Alt+Home | works |  |  |
| Ctrl+Alt+End | works |  |  |
| Ctrl+Alt+Page Up | works |  |  |
| Ctrl+Alt+Page Down | works |  |  |
| Ctrl+Alt+Insert | sends nothing |  |  |
| Ctrl+Alt+Return | arrives as Alt+Return | Enter with Alt |  |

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
| Shift+F1 | arrives as F1 | F(1) |  |
| Shift+F2 | arrives as F2 | F(2) |  |
| Shift+F3 | arrives as F3 | F(3) |  |
| Shift+F4 | arrives as F4 | F(4) |  |
| Shift+F5 | arrives as F5 | F(5) |  |
| Shift+F6 | arrives as F6 | F(6) |  |
| Shift+F7 | arrives as F7 | F(7) |  |
| Shift+F8 | arrives as F8 | F(8) |  |
| Shift+F9 | arrives as F9 | F(9) |  |
| Shift+F10 | arrives as F10 | F(10) |  |
| Shift+F11 | arrives as F11 | F(11) |  |
| Shift+F12 | arrives as F12 | F(12) |  |
| Ctrl+F1 | arrives as F1 | F(1) |  |
| Ctrl+F2 | arrives as F2 | F(2) |  |
| Ctrl+F3 | arrives as F3 | F(3) |  |
| Ctrl+F5 | arrives as F5 | F(5) |  |
| Ctrl+F6 | arrives as F6 | F(6) |  |
| Ctrl+F7 | arrives as F7 | F(7) |  |
| Ctrl+F8 | arrives as F8 | F(8) |  |
| Ctrl+F9 | arrives as F9 | F(9) |  |
| Ctrl+F10 | arrives as F10 | F(10) |  |
| Ctrl+F11 | arrives as F11 | F(11) |  |
| Ctrl+F12 | arrives as F12 | F(12) |  |

## The last things received

- asked for Ctrl+Shift+T, after 5013 ms: FocusLost
- asked for Ctrl+Shift+T, after 45 ms: FocusGained
- asked for Ctrl+Shift+T, after 1714 ms: Char(' ')
- asked for Ctrl+Shift+U, after 2856 ms: Char(' ')
- asked for Ctrl+Shift+V, after 1316 ms: a paste of 0 characters
- asked for Ctrl+Shift+W, after 8845 ms: Char(' ')
- asked for Ctrl+Shift+X, after 4534 ms: Char(' ')
- asked for Ctrl+Shift+Y, after 2388 ms: Char(' ')
- asked for Alt+Space, after 7802 ms: Char(' ')
- asked for Insert, after 1026832 ms: Delete
- asked for Shift+Insert, after 28306 ms: Backspace
- asked for Insert, after 20780 ms: Delete
- asked for Shift+Insert, after 8944 ms: Delete with Shift
- asked for Shift+Delete, after 7475 ms: Backspace
- asked for Shift+Insert, after 12921 ms: Backspace
- asked for Insert, after 1358 ms: Char(' ')
- asked for Shift+Insert, after 1040 ms: Char(' ')
- asked for Shift+Delete, after 4417 ms: Backspace
- asked for Shift+Insert, after 8521 ms: Char(' ')
- asked for Shift+Delete, after 9636 ms: Backspace
- asked for Shift+Insert, after 10723 ms: Char(' ')
- asked for Shift+Delete, after 4139 ms: Delete
- asked for Ctrl+Page Up, after 8987 ms: PageUp
- asked for Ctrl+Page Down, after 5633 ms: PageDown
- asked for Ctrl+Insert, after 3511 ms: Char(' ')
- asked for Ctrl+Return, after 3651 ms: Enter
- asked for Ctrl+Tab, after 3831 ms: FocusLost
- asked for Ctrl+Tab, after 3037 ms: FocusLost
- asked for Ctrl+Tab, after 54 ms: FocusGained
- asked for Ctrl+Tab, after 2181 ms: Char(' ')
- asked for Alt+Home, after 6270 ms: Home with Alt
- asked for Alt+End, after 1166 ms: End with Alt
- asked for Alt+Page Up, after 1718 ms: PageUp
- asked for Alt+Page Down, after 6603 ms: PageDown
- asked for Alt+Insert, after 2264 ms: Char(' ')
- asked for Alt+Return, after 2857 ms: Enter with Alt
- asked for Ctrl+Shift+Page Up, after 13968 ms: PageUp
- asked for Ctrl+Shift+Page Down, after 3489 ms: PageDown
- asked for Ctrl+Shift+Insert, after 3091 ms: Char(' ')
- asked for Ctrl+Shift+Delete, after 6666 ms: Delete
- asked for Ctrl+Shift+Backspace, after 6094 ms: Char('h') with Control
- asked for Ctrl+Shift+Return, after 5540 ms: Enter
- asked for Ctrl+Shift+Tab, after 4100 ms: FocusLost
- asked for Ctrl+Shift+Tab, after 2471 ms: FocusLost
- asked for Ctrl+Shift+Tab, after 49 ms: FocusGained
- asked for Ctrl+Shift+Tab, after 2081 ms: Char(' ')
- asked for Alt+Shift+Home, after 9071 ms: Home
- asked for Alt+Shift+End, after 2491 ms: End with Alt
- asked for Alt+Shift+Page Up, after 2517 ms: PageUp
- asked for Alt+Shift+Page Down, after 1672 ms: PageDown
- asked for Alt+Shift+Insert, after 2451 ms: Char(' ')
- asked for Alt+Shift+Delete, after 5653 ms: Delete
- asked for Alt+Shift+Backspace, after 4644 ms: Backspace with Alt
- asked for Alt+Shift+Return, after 2831 ms: Enter with Alt
- asked for Ctrl+Alt+Up, after 4806 ms: Up with Control+Alt
- asked for Ctrl+Alt+Down, after 795 ms: Down with Control+Alt
- asked for Ctrl+Alt+Left, after 1433 ms: Left with Control+Alt
- asked for Ctrl+Alt+Right, after 820 ms: Right with Control+Alt
- asked for Ctrl+Alt+Home, after 3037 ms: Home with Control+Alt
- asked for Ctrl+Alt+End, after 1011 ms: End with Control+Alt
- asked for Ctrl+Alt+Page Up, after 1963 ms: PageUp with Control+Alt
- asked for Ctrl+Alt+Page Down, after 1025 ms: PageDown with Control+Alt
- asked for Ctrl+Alt+Insert, after 2876 ms: Char(' ')
- asked for Ctrl+Alt+Return, after 6601 ms: Enter with Alt
- asked for F2, after 3878 ms: Backspace
- asked for Ctrl+Alt+Return, after 4751 ms: Enter with Alt
- asked for F2, after 14438 ms: F(2)
- asked for F5, after 2215 ms: F(5)
- asked for F6, after 1554 ms: F(6)
- asked for F7, after 612 ms: F(7)
- asked for F8, after 1917 ms: F(8)
- asked for F9, after 839 ms: F(9)
- asked for F10, after 1934 ms: F(10)
- asked for F11, after 740 ms: F(11)
- asked for F12, after 1760 ms: F(12)
- asked for Shift+F1, after 4096 ms: F(1)
- asked for Shift+F2, after 3449 ms: F(2)
- asked for Shift+F3, after 1184 ms: F(3)
- asked for Shift+F4, after 3506 ms: F(4)
- asked for Shift+F5, after 1394 ms: F(5)
- asked for Shift+F6, after 877 ms: F(6)
- asked for Shift+F7, after 1151 ms: F(7)
- asked for Shift+F8, after 1207 ms: F(8)
- asked for Shift+F9, after 1586 ms: F(9)
- asked for Shift+F10, after 549 ms: F(10)
- asked for Shift+F11, after 831 ms: F(11)
- asked for Shift+F12, after 2288 ms: F(12)
- asked for Ctrl+F1, after 7056 ms: F(1)
- asked for Ctrl+F2, after 1610 ms: F(2)
- asked for Ctrl+F3, after 729 ms: F(3)
- asked for Ctrl+F5, after 824 ms: F(4)
- asked for Ctrl+F6, after 2842 ms: Backspace
- asked for Ctrl+F5, after 3196 ms: F(5)
- asked for Ctrl+F6, after 1402 ms: F(6)
- asked for Ctrl+F7, after 1191 ms: F(7)
- asked for Ctrl+F8, after 712 ms: F(8)
- asked for Ctrl+F9, after 1389 ms: F(9)
- asked for Ctrl+F10, after 1232 ms: F(10)
- asked for Ctrl+F11, after 1495 ms: F(11)
- asked for Ctrl+F12, after 4167 ms: F(12)
