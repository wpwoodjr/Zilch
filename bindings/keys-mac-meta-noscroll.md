# Zilch's key test

- System: macos x86_64
- Terminal: Apple_Terminal, 433, xterm-256color
- Keys come by: control characters and escape sequences
- Bindings: new

Keys `new` uses: 67 work, of 101 tried (there are 101).
Other keys: 105 work, of 196 tried (there are 196).

These it uses don't work here:

- Ctrl+/ sends nothing (Make the line, or the selection's lines, comments; or if they all are, take that away)
- Ctrl+Shift+K sends nothing (Delete the line)
- Ctrl+Shift+Z sends nothing (Redo)
- Ctrl+Shift+2 arrives as Ctrl+Space (In a keyboard macro: you type the answer)
- Home sends nothing (The line's first character that isn't a space or tab, or its start if already there)
- End sends nothing (End of the line)
- Page Up sends nothing (Up a window's height)
- Page Down sends nothing (Down a window's height)
- Shift+Up arrives as Up (Up a line, staying in the same column; on the first line, to its start)
- Shift+Down arrives as Down (Down a line, staying in the same column; on the last line, to its end)
- Shift+Home arrives as Home (The line's first character that isn't a space or tab, or its start if already there)
- Shift+End arrives as End (End of the line)
- Shift+Page Up arrives as Page Up (Up a window's height)
- Shift+Page Down arrives as Page Down (Down a window's height)
- Shift+Backspace arrives as Backspace (Delete the previous character)
- Shift+Return arrives as Return (End the line and start a new one with the same indentation)
- Ctrl+Up sends nothing (Scroll the text down one line)
- Ctrl+Down sends nothing (Scroll the text up one line)
- Ctrl+Left sends nothing (Back a word)
- Ctrl+Right sends nothing (Forward a word)
- Ctrl+Home sends nothing (Top of the file)
- Ctrl+End sends nothing (The very end of the file)
- Ctrl+Backspace arrives as Backspace (Delete the previous word)
- Alt+Up arrives as Esc then Up (Move the line, or the selection's lines, above the line before)
- Alt+Down arrives as Esc then Down (Move the line, or the selection's lines, below the line after)
- Alt+Delete arrives as Alt+( (Delete the next word)
- Ctrl+Shift+Up arrives as Up (Back to a procedure, with the comments above it)
- Ctrl+Shift+Down arrives as Down (Forward to a procedure, with the comments above it)
- Ctrl+Shift+Left arrives as Left (Back a word)
- Ctrl+Shift+Right arrives as Right (Forward a word)
- Ctrl+Shift+Home arrives as Home (Top of the file)
- Ctrl+Shift+End arrives as End (The very end of the file)
- Alt+Shift+Up arrives as Esc then Up (Move the line, or the selection's lines, above the line before)
- Alt+Shift+Down arrives as Esc then Down (Move the line, or the selection's lines, below the line after)

## Keys `new` uses: Ctrl with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+A | works |  | Select the whole file, the cursor staying where it is |
| Ctrl+B | works |  | Recall an earlier answer |
| Ctrl+C | works |  | Copy the selection, or with nothing selected the cursor's line |
| Ctrl+D | works |  | Delete the line |
| Ctrl+E | works |  | End of the answer |
| Ctrl+F | works |  | Search forward, selecting the match |
| Ctrl+G | works |  | Go to a line by its number |
| Ctrl+H | works |  | Delete the previous word |
| Ctrl+J | works |  | Scroll the text up one line |
| Ctrl+K | works |  | Scroll the text down one line |
| Ctrl+L | works |  | Redraw the screen |
| Ctrl+O | works |  | Visit a file in a new window |
| Ctrl+P | works |  | List the buffers, to go to one |
| Ctrl+Q | works |  | Exit Zilch, asking whether to save the file if it's changed, or if others are, whether to save them all |
| Ctrl+R | works |  | Query replace one string with another |
| Ctrl+S | works |  | Write the current file |
| Ctrl+U | works |  | Delete back to the start |
| Ctrl+V | works |  | Put in what was copied: at the cursor, or a copied line above the cursor's line |
| Ctrl+X | works |  | Cut the selection, or the line |
| Ctrl+Y | works |  | Redo |
| Ctrl+Z | works |  | Undo |
| Ctrl+Space | works |  | In a keyboard macro: you type the answer |
| Ctrl+_ | works |  | Make the line, or the selection's lines, comments; or if they all are, take that away |
| Ctrl+/ | sends nothing |  | Make the line, or the selection's lines, comments; or if they all are, take that away |

## Keys `new` uses: Alt with a letter

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+C | works |  | Then a key: that key with Alt |
| Alt+R | works |  | Redraw the screen |
| Alt+X | works |  | Macros, shell, calculator and more |
| Alt+Z | works |  | Windows, buffers, files |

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
| Alt+\ | works |  | Search backward, selecting the match |
| Alt+/ | works |  | Make the line, or the selection's lines, comments; or if they all are, take that away |
| Alt+! | works |  | Write checkpoints |
| Alt+# | works |  | Go to a page by number; a new page starts as a copy of this one |
| Alt+$ | works |  | A shell, until you type exit |
| Alt+% | works |  | Show buffer information |
| Alt+^ | works |  | Go to the saved location |
| Alt+* | works |  | Go to the saved location and save the current one |
| Alt++ | works |  | Next page |
| Alt+< | works |  | Back to a procedure, with the comments above it |
| Alt+> | works |  | Forward to a procedure, with the comments above it |
| Alt+? | works |  | The help screen: every key and what it does |

## Keys `new` uses: Ctrl+Alt with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+Alt+C | works |  | Then a key: that key with Ctrl |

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
| Home | sends nothing |  | The line's first character that isn't a space or tab, or its start if already there |
| End | sends nothing |  | End of the line |
| Page Up | sends nothing |  | Up a window's height |
| Page Down | sends nothing |  | Down a window's height |
| Delete | works |  | Delete the next character |
| Backspace | works |  | Delete the previous character |
| Return | works |  | End the line and start a new one with the same indentation |
| Tab | works |  | To the indent if before it, else the next tab stop |
| Shift+Up | arrives as Up | Up | Up a line, staying in the same column; on the first line, to its start |
| Shift+Down | arrives as Down | Down | Down a line, staying in the same column; on the last line, to its end |
| Shift+Left | works |  | Back one character |
| Shift+Right | works |  | Forward one character |
| Shift+Home | arrives as Home | Home | The line's first character that isn't a space or tab, or its start if already there |
| Shift+End | arrives as End | End | End of the line |
| Shift+Page Up | arrives as Page Up | PageUp | Up a window's height |
| Shift+Page Down | arrives as Page Down | PageDown | Down a window's height |
| Shift+Backspace | arrives as Backspace | Backspace | Delete the previous character |
| Shift+Return | arrives as Return | Enter | End the line and start a new one with the same indentation |
| Shift+Tab | works |  | Exdent the line by 2, the cursor staying where it is in the text |
| Ctrl+Up | sends nothing |  | Scroll the text down one line |
| Ctrl+Down | sends nothing |  | Scroll the text up one line |
| Ctrl+Left | sends nothing |  | Back a word |
| Ctrl+Right | sends nothing |  | Forward a word |
| Ctrl+Home | sends nothing |  | Top of the file |
| Ctrl+End | sends nothing |  | The very end of the file |
| Ctrl+Delete | works |  | Delete the next word |
| Ctrl+Backspace | arrives as Backspace | Backspace | Delete the previous word |
| Alt+Up | arrives as Esc then Up | Esc, Up | Move the line, or the selection's lines, above the line before |
| Alt+Down | arrives as Esc then Down | Esc, Down | Move the line, or the selection's lines, below the line after |
| Alt+Delete | arrives as Alt+( | Char('(') with Option | Delete the next word |
| Alt+Backspace | works |  | Delete the previous word |
| Ctrl+Shift+Up | arrives as Up | Up | Back to a procedure, with the comments above it |
| Ctrl+Shift+Down | arrives as Down | Down | Forward to a procedure, with the comments above it |
| Ctrl+Shift+Left | arrives as Left | Left | Back a word |
| Ctrl+Shift+Right | arrives as Right | Right | Forward a word |
| Ctrl+Shift+Home | arrives as Home | Home | Top of the file |
| Ctrl+Shift+End | arrives as End | End | The very end of the file |
| Alt+Shift+Up | arrives as Esc then Up | Esc, Up | Move the line, or the selection's lines, above the line before |
| Alt+Shift+Down | arrives as Esc then Down | Esc, Down | Move the line, or the selection's lines, below the line after |

## Keys `new` uses: Function keys

| Key | | Terminal sent | Used for |
|---|---|---|---|
| F1 | works |  | The help screen: every key and what it does |
| F3 | works |  | Search forward again, as ^F Return does |

## Other keys: Ctrl with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+N | works |  |  |
| Ctrl+T | works |  |  |
| Ctrl+W | works |  |  |
| Ctrl+\ | works |  |  |
| Ctrl+] | works |  |  |
| Ctrl+^ | works |  |  |

## Other keys: Alt with a letter

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+A | works |  |  |
| Alt+B | works |  |  |
| Alt+D | works |  |  |
| Alt+E | works |  |  |
| Alt+F | works |  |  |
| Alt+G | works |  |  |
| Alt+H | works |  |  |
| Alt+I | works |  |  |
| Alt+J | works |  |  |
| Alt+K | works |  |  |
| Alt+L | works |  |  |
| Alt+M | works |  |  |
| Alt+N | works |  |  |
| Alt+O | works |  |  |
| Alt+P | works |  |  |
| Alt+Q | works |  |  |
| Alt+S | works |  |  |
| Alt+T | works |  |  |
| Alt+U | works |  |  |
| Alt+V | works |  |  |
| Alt+W | works |  |  |
| Alt+Y | works |  |  |

## Other keys: Alt+Shift with a letter

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+Shift+A | works |  |  |
| Alt+Shift+B | works |  |  |
| Alt+Shift+C | works |  |  |
| Alt+Shift+D | works |  |  |
| Alt+Shift+E | works |  |  |
| Alt+Shift+F | works |  |  |
| Alt+Shift+G | works |  |  |
| Alt+Shift+H | works |  |  |
| Alt+Shift+I | works |  |  |
| Alt+Shift+J | works |  |  |
| Alt+Shift+K | works |  |  |
| Alt+Shift+L | works |  |  |
| Alt+Shift+M | works |  |  |
| Alt+Shift+N | works |  |  |
| Alt+Shift+O | sends nothing |  |  |
| Alt+Shift+P | works |  |  |
| Alt+Shift+Q | works |  |  |
| Alt+Shift+R | works |  |  |
| Alt+Shift+S | works |  |  |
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
| Alt+] | works |  |  |
| Alt+; | works |  |  |
| Alt+' | works |  |  |
| Alt+, | works |  |  |
| Alt+. | works |  |  |
| Alt+` | works |  |  |
| Alt+@ | works |  |  |
| Alt+& | works |  |  |
| Alt+( | works |  |  |
| Alt+) | works |  |  |
| Alt+_ | works |  |  |
| Alt+{ | works |  |  |
| Alt+} | works |  |  |
| Alt+\| | works |  |  |
| Alt+: | works |  |  |
| Alt+" | works |  |  |
| Alt+~ | works |  |  |

## Other keys: Ctrl+Alt with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+Alt+A | works |  |  |
| Ctrl+Alt+B | works |  |  |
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
| Ctrl+Alt+Z | works |  |  |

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
| Ctrl+Shift+V | sends nothing |  |  |
| Ctrl+Shift+W | sends nothing |  |  |
| Ctrl+Shift+X | sends nothing |  |  |
| Ctrl+Shift+Y | sends nothing |  |  |

## Other keys: Arrows, Home, End and the like

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+Space | works |  |  |
| Insert | sends nothing |  |  |
| Shift+Insert | sends nothing |  |  |
| Shift+Delete | works |  |  |
| Ctrl+Page Up | sends nothing |  |  |
| Ctrl+Page Down | sends nothing |  |  |
| Ctrl+Insert | sends nothing |  |  |
| Ctrl+Return | arrives as Return | Enter |  |
| Ctrl+Tab | arrives as Tab | Tab |  |
| Alt+Left | arrives as Alt+B | Char('b') with Option |  |
| Alt+Right | arrives as Alt+F | Char('f') with Option |  |
| Alt+Home | sends nothing |  |  |
| Alt+End | sends nothing |  |  |
| Alt+Page Up | sends nothing |  |  |
| Alt+Page Down | sends nothing |  |  |
| Alt+Insert | sends nothing |  |  |
| Alt+Return | works |  |  |
| Ctrl+Shift+Page Up | arrives as Page Up | PageUp |  |
| Ctrl+Shift+Page Down | arrives as Page Down | PageDown |  |
| Ctrl+Shift+Insert | sends nothing |  |  |
| Ctrl+Shift+Delete | sends nothing |  |  |
| Ctrl+Shift+Backspace | arrives as Backspace | Backspace |  |
| Ctrl+Shift+Return | arrives as Return | Enter |  |
| Ctrl+Shift+Tab | arrives as Shift+Tab | BackTab with Shift |  |
| Alt+Shift+Left | arrives as Esc then Left | Esc, Left |  |
| Alt+Shift+Right | arrives as Esc then Right | Esc, Right |  |
| Alt+Shift+Home | arrives as Ctrl+Alt+A | Char('a') with Control+Option |  |
| Alt+Shift+End | arrives as Ctrl+Alt+D | Char('d') with Control+Option |  |
| Alt+Shift+Page Up | arrives as Ctrl+Alt+K | Char('k') with Control+Option |  |
| Alt+Shift+Page Down | arrives as Ctrl+Alt+L | Char('l') with Control+Option |  |
| Alt+Shift+Insert | sends nothing |  |  |
| Alt+Shift+Delete | arrives as Alt+Backspace | Backspace with Option |  |
| Alt+Shift+Backspace | arrives as Ctrl+Alt+H | Char('h') with Control+Option |  |
| Alt+Shift+Return | arrives as Alt+Return | Enter with Option |  |
| Ctrl+Alt+Up | arrives as Esc then Up | Esc, Up |  |
| Ctrl+Alt+Down | arrives as Esc then Down | Esc, Down |  |
| Ctrl+Alt+Left | arrives as Esc then Left | Esc, Left |  |
| Ctrl+Alt+Right | arrives as Esc then Right | Esc, Right |  |
| Ctrl+Alt+Home | sends nothing |  |  |
| Ctrl+Alt+End | sends nothing |  |  |
| Ctrl+Alt+Page Up | sends nothing |  |  |
| Ctrl+Alt+Page Down | sends nothing |  |  |
| Ctrl+Alt+Insert | sends nothing |  |  |
| Ctrl+Alt+Return | arrives as Alt+Return | Enter with Option |  |

## Other keys: Function keys

| Key | | Terminal sent | Used for |
|---|---|---|---|
| F2 | works |  |  |
| F4 | works |  |  |
| F5 | works |  |  |
| F6 | works |  |  |
| F7 | works |  |  |
| F8 | works |  |  |
| F9 | works |  |  |
| F10 | works |  |  |
| F11 | sends nothing |  |  |
| F12 | works |  |  |
| Shift+F1 | sends nothing |  |  |
| Shift+F2 | sends nothing |  |  |
| Shift+F3 | sends nothing |  |  |
| Shift+F4 | sends nothing |  |  |
| Shift+F5 | arrives as F13 | F(13) |  |
| Shift+F6 | arrives as F14 | F(14) |  |
| Shift+F7 | arrives as F13 | F(13) |  |
| Shift+F8 | arrives as F14 | F(14) |  |
| Shift+F9 | arrives as F14 | F(14) |  |
| Shift+F10 | arrives as F15 | F(15) |  |
| Shift+F11 | arrives as F16 | F(16) |  |
| Shift+F12 | arrives as F17 | F(17) |  |
| Ctrl+F1 | sends nothing |  |  |
| Ctrl+F2 | sends nothing |  |  |
| Ctrl+F3 | sends nothing |  |  |
| Ctrl+F5 | sends nothing |  |  |
| Ctrl+F6 | sends nothing |  |  |
| Ctrl+F7 | sends nothing |  |  |
| Ctrl+F8 | sends nothing |  |  |
| Ctrl+F9 | sends nothing |  |  |
| Ctrl+F10 | sends nothing |  |  |
| Ctrl+F11 | sends nothing |  |  |
| Ctrl+F12 | sends nothing |  |  |

## The last things received

- asked for Ctrl+Shift+S, after 2504 ms: Char(' ')
- asked for Ctrl+Shift+T, after 1423 ms: Char(' ')
- asked for Ctrl+Shift+U, after 1608 ms: Char(' ')
- asked for Ctrl+Shift+V, after 1935 ms: Char(' ')
- asked for Ctrl+Shift+W, after 2935 ms: Char(' ')
- asked for Ctrl+Shift+X, after 2200 ms: Char(' ')
- asked for Ctrl+Shift+Y, after 4015 ms: Char(' ')
- asked for Alt+Space, after 3824 ms: Char(' ') with Option
- asked for Insert, after 13190 ms: FocusLost
- asked for Insert, after 32758 ms: FocusGained
- asked for Insert, after 3523 ms: Char(' ')
- asked for Shift+Insert, after 1961 ms: Char(' ')
- asked for Shift+Delete, after 3926 ms: Delete with Shift
- asked for Ctrl+Page Up, after 14288 ms: Char(' ')
- asked for Ctrl+Page Down, after 1843 ms: Char(' ')
- asked for Ctrl+Insert, after 1989 ms: Char(' ')
- asked for Ctrl+Return, after 4288 ms: Enter
- asked for Ctrl+Tab, after 3785 ms: Tab
- asked for Alt+Left, after 4582 ms: Char('b') with Option
- asked for Alt+Right, after 3807 ms: Char('f') with Option
- asked for Alt+Home, after 17059 ms: Char(' ')
- asked for Alt+End, after 1416 ms: Char(' ')
- asked for Alt+Page Up, after 6167 ms: Char(' ')
- asked for Alt+Page Down, after 1209 ms: Char(' ')
- asked for Alt+Insert, after 1934 ms: Char(' ')
- asked for Alt+Return, after 3294 ms: Enter with Option
- asked for Ctrl+Shift+Page Up, after 8005 ms: PageUp
- asked for Ctrl+Shift+Page Down, after 1815 ms: PageDown
- asked for Ctrl+Shift+Insert, after 1992 ms: Char(' ')
- asked for Ctrl+Shift+Delete, after 10242 ms: Char(' ')
- asked for Ctrl+Shift+Backspace, after 2400 ms: Backspace
- asked for Ctrl+Shift+Return, after 4047 ms: Enter
- asked for Ctrl+Shift+Tab, after 4848 ms: BackTab with Shift
- asked for Alt+Shift+Left, after 9490 ms: Esc
- asked for Alt+Shift+Left, after 0 ms: Left
- asked for Alt+Shift+Right, after 3096 ms: Esc
- asked for Alt+Shift+Right, after 0 ms: Right
- asked for Alt+Shift+Home, after 7576 ms: Char('a') with Control+Option
- asked for Alt+Shift+End, after 8600 ms: Char('d') with Control+Option
- asked for Alt+Shift+Page Up, after 11629 ms: Char('k') with Control+Option
- asked for Alt+Shift+Page Down, after 3823 ms: Char('l') with Control+Option
- asked for Alt+Shift+Insert, after 5344 ms: Char(' ')
- asked for Alt+Shift+Delete, after 3663 ms: Backspace with Option
- asked for Alt+Shift+Backspace, after 5968 ms: Char('h') with Control+Option
- asked for Alt+Shift+Return, after 6775 ms: Enter with Option
- asked for Ctrl+Alt+Up, after 7399 ms: Esc
- asked for Ctrl+Alt+Up, after 0 ms: Up
- asked for Ctrl+Alt+Down, after 3039 ms: Esc
- asked for Ctrl+Alt+Down, after 0 ms: Down
- asked for Ctrl+Alt+Left, after 3072 ms: Esc
- asked for Ctrl+Alt+Left, after 0 ms: Left
- asked for Ctrl+Alt+Right, after 1559 ms: Esc
- asked for Ctrl+Alt+Right, after 0 ms: Right
- asked for Ctrl+Alt+Home, after 7071 ms: Char(' ')
- asked for Ctrl+Alt+End, after 1419 ms: Char(' ')
- asked for Ctrl+Alt+Page Up, after 3453 ms: Char(' ')
- asked for Ctrl+Alt+Page Down, after 769 ms: Char(' ')
- asked for Ctrl+Alt+Insert, after 3190 ms: Char(' ')
- asked for Ctrl+Alt+Return, after 5286 ms: Enter with Option
- asked for F2, after 5618 ms: F(2)
- asked for F4, after 1271 ms: F(4)
- asked for F5, after 704 ms: F(5)
- asked for F6, after 2823 ms: F(6)
- asked for F7, after 799 ms: F(7)
- asked for F8, after 696 ms: F(8)
- asked for F9, after 927 ms: F(9)
- asked for F10, after 1576 ms: F(10)
- asked for F11, after 5096 ms: Char(' ')
- asked for F12, after 1431 ms: F(12)
- asked for Shift+F1, after 8416 ms: Char(' ')
- asked for Shift+F2, after 2096 ms: Char(' ')
- asked for Shift+F3, after 2039 ms: Char(' ')
- asked for Shift+F4, after 1664 ms: Char(' ')
- asked for Shift+F5, after 1167 ms: F(13)
- asked for Shift+F6, after 5287 ms: F(14)
- asked for Shift+F7, after 2088 ms: F(13)
- asked for Shift+F8, after 2135 ms: F(14)
- asked for Shift+F9, after 1959 ms: F(14)
- asked for Shift+F10, after 911 ms: F(15)
- asked for Shift+F11, after 2472 ms: F(16)
- asked for Shift+F12, after 2423 ms: F(17)
- asked for Ctrl+F1, after 13073 ms: Char(' ')
- asked for Ctrl+F2, after 6288 ms: Char(' ')
- asked for Ctrl+F3, after 2113 ms: FocusLost
- asked for Ctrl+F3, after 1277 ms: FocusGained
- asked for Ctrl+F3, after 3 ms: FocusLost
- asked for Ctrl+F3, after 7203 ms: FocusGained
- asked for Ctrl+F3, after 690 ms: Char(' ')
- asked for Ctrl+F5, after 8047 ms: Char(' ')
- asked for Ctrl+F6, after 3183 ms: Char(' ')
- asked for Ctrl+F7, after 2239 ms: Char(' ')
- asked for Ctrl+F8, after 1577 ms: FocusLost
- asked for Ctrl+F8, after 8202 ms: FocusGained
- asked for Ctrl+F8, after 3416 ms: FocusLost
- asked for Ctrl+F8, after 3257 ms: FocusGained
- asked for Ctrl+F8, after 1467 ms: Char(' ')
- asked for Ctrl+F9, after 4007 ms: Char(' ')
- asked for Ctrl+F10, after 3784 ms: Char(' ')
- asked for Ctrl+F11, after 3295 ms: Char(' ')
- asked for Ctrl+F12, after 3815 ms: Char(' ')
