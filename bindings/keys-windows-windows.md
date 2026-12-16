# Zilch's key test

- System: linux x86_64
- Terminal: xterm-256color, Windows Terminal
- Keys come by: the kitty protocol
- Bindings: new

Keys `new` uses: 91 work, of 101 tried (there are 101).
Other keys: 175 work, of 196 tried (there are 196).

These it uses don't work here:

- Ctrl+V arrives as a paste (Put in what was copied: at the cursor, or a copied line above the cursor's line)
- Alt+R sends nothing (Redraw the screen)
- Alt+Z sends nothing (Windows, buffers, files)
- Alt++ sends nothing (Next page)
- Ctrl+Shift+K arrives as Page Down (Delete the line)
- Ctrl+Shift+2 sends nothing (In a keyboard macro: you type the answer)
- Ctrl+Shift+Up sends nothing (Back to a procedure, with the comments above it)
- Ctrl+Shift+Down sends nothing (Forward to a procedure, with the comments above it)
- Ctrl+Shift+Home sends nothing (Top of the file)
- Ctrl+Shift+End sends nothing (The very end of the file)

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
| Ctrl+V | arrives as a paste | Paste | Put in what was copied: at the cursor, or a copied line above the cursor's line |
| Ctrl+X | works |  | Cut the selection, or the line |
| Ctrl+Y | works |  | Redo |
| Ctrl+Z | works |  | Undo |
| Ctrl+Space | works |  | In a keyboard macro: you type the answer |
| Ctrl+_ | works |  | Make the line, or the selection's lines, comments; or if they all are, take that away |
| Ctrl+/ | works |  | Make the line, or the selection's lines, comments; or if they all are, take that away |

## Keys `new` uses: Alt with a letter

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+C | works |  | Then a key: that key with Alt |
| Alt+R | sends nothing |  | Redraw the screen |
| Alt+X | works |  | Macros, shell, calculator and more |
| Alt+Z | sends nothing |  | Windows, buffers, files |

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
| Alt++ | sends nothing |  | Next page |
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
| Ctrl+Shift+K | arrives as Page Down | PageDown | Delete the line |
| Ctrl+Shift+Z | works |  | Redo |
| Ctrl+Shift+2 | sends nothing |  | In a keyboard macro: you type the answer |

## Keys `new` uses: Arrows, Home, End and the like

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Up | works |  | Up a line, staying in the same column; on the first line, to its start |
| Down | works |  | Down a line, staying in the same column; on the last line, to its end |
| Left | works |  | Back one character |
| Right | works |  | Forward one character |
| Home | works |  | The line's first character that isn't a space or tab, or its start if already there |
| End | works |  | End of the line |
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
| Shift+Home | works |  | The line's first character that isn't a space or tab, or its start if already there |
| Shift+End | works |  | End of the line |
| Shift+Page Up | works |  | Up a window's height |
| Shift+Page Down | works |  | Down a window's height |
| Shift+Backspace | works |  | Delete the previous character |
| Shift+Return | works |  | End the line and start a new one with the same indentation |
| Shift+Tab | works |  | Exdent the line by 2, the cursor staying where it is in the text |
| Ctrl+Up | works |  | Scroll the text down one line |
| Ctrl+Down | works |  | Scroll the text up one line |
| Ctrl+Left | works |  | Back a word |
| Ctrl+Right | works |  | Forward a word |
| Ctrl+Home | works |  | Top of the file |
| Ctrl+End | works |  | The very end of the file |
| Ctrl+Delete | works |  | Delete the next word |
| Ctrl+Backspace | works |  | Delete the previous word |
| Alt+Up | works |  | Move the line, or the selection's lines, above the line before |
| Alt+Down | works |  | Move the line, or the selection's lines, below the line after |
| Alt+Delete | works |  | Delete the next word |
| Alt+Backspace | works |  | Delete the previous word |
| Ctrl+Shift+Up | sends nothing |  | Back to a procedure, with the comments above it |
| Ctrl+Shift+Down | sends nothing |  | Forward to a procedure, with the comments above it |
| Ctrl+Shift+Left | works |  | Back a word |
| Ctrl+Shift+Right | works |  | Forward a word |
| Ctrl+Shift+Home | sends nothing |  | Top of the file |
| Ctrl+Shift+End | sends nothing |  | The very end of the file |
| Alt+Shift+Up | works |  | Move the line, or the selection's lines, above the line before |
| Alt+Shift+Down | works |  | Move the line, or the selection's lines, below the line after |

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
| Ctrl+^ | sends nothing |  |  |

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
| Alt+Shift+D | sends nothing |  |  |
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
| Alt+Shift+O | works |  |  |
| Alt+Shift+P | works |  |  |
| Alt+Shift+Q | works |  |  |
| Alt+Shift+R | sends nothing |  |  |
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
| Alt+[ | works |  |  |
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
| Alt+_ | sends nothing |  |  |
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
| Ctrl+Shift+B | works |  |  |
| Ctrl+Shift+C | works |  |  |
| Ctrl+Shift+D | sends nothing |  |  |
| Ctrl+Shift+E | works |  |  |
| Ctrl+Shift+F | sends nothing |  |  |
| Ctrl+Shift+G | works |  |  |
| Ctrl+Shift+H | works |  |  |
| Ctrl+Shift+I | works |  |  |
| Ctrl+Shift+J | works |  |  |
| Ctrl+Shift+L | works |  |  |
| Ctrl+Shift+M | sends nothing |  |  |
| Ctrl+Shift+N | sends nothing |  |  |
| Ctrl+Shift+O | works |  |  |
| Ctrl+Shift+P | sends nothing |  |  |
| Ctrl+Shift+Q | works |  |  |
| Ctrl+Shift+R | works |  |  |
| Ctrl+Shift+S | works |  |  |
| Ctrl+Shift+T | sends nothing |  |  |
| Ctrl+Shift+U | works |  |  |
| Ctrl+Shift+V | arrives as a paste | Paste |  |
| Ctrl+Shift+W | sends nothing |  |  |
| Ctrl+Shift+X | works |  |  |
| Ctrl+Shift+Y | works |  |  |

## Other keys: Arrows, Home, End and the like

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+Space | sends nothing |  |  |
| Insert | works |  |  |
| Shift+Insert | arrives as a paste | Paste |  |
| Shift+Delete | works |  |  |
| Ctrl+Page Up | works |  |  |
| Ctrl+Page Down | works |  |  |
| Ctrl+Insert | works |  |  |
| Ctrl+Return | works |  |  |
| Ctrl+Tab | sends nothing |  |  |
| Alt+Left | works |  |  |
| Alt+Right | works |  |  |
| Alt+Home | works |  |  |
| Alt+End | works |  |  |
| Alt+Page Up | works |  |  |
| Alt+Page Down | works |  |  |
| Alt+Insert | works |  |  |
| Alt+Return | sends nothing |  |  |
| Ctrl+Shift+Page Up | sends nothing |  |  |
| Ctrl+Shift+Page Down | sends nothing |  |  |
| Ctrl+Shift+Insert | works |  |  |
| Ctrl+Shift+Delete | works |  |  |
| Ctrl+Shift+Backspace | works |  |  |
| Ctrl+Shift+Return | works |  |  |
| Ctrl+Shift+Tab | sends nothing |  |  |
| Alt+Shift+Left | works |  |  |
| Alt+Shift+Right | works |  |  |
| Alt+Shift+Home | works |  |  |
| Alt+Shift+End | works |  |  |
| Alt+Shift+Page Up | works |  |  |
| Alt+Shift+Page Down | works |  |  |
| Alt+Shift+Insert | works |  |  |
| Alt+Shift+Delete | works |  |  |
| Alt+Shift+Backspace | works |  |  |
| Alt+Shift+Return | works |  |  |
| Ctrl+Alt+Up | works |  |  |
| Ctrl+Alt+Down | works |  |  |
| Ctrl+Alt+Left | works |  |  |
| Ctrl+Alt+Right | works |  |  |
| Ctrl+Alt+Home | works |  |  |
| Ctrl+Alt+End | works |  |  |
| Ctrl+Alt+Page Up | works |  |  |
| Ctrl+Alt+Page Down | works |  |  |
| Ctrl+Alt+Insert | works |  |  |
| Ctrl+Alt+Return | works |  |  |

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
| Shift+F1 | works |  |  |
| Shift+F2 | works |  |  |
| Shift+F3 | works |  |  |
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
| Ctrl+F3 | works |  |  |
| Ctrl+F5 | works |  |  |
| Ctrl+F6 | works |  |  |
| Ctrl+F7 | works |  |  |
| Ctrl+F8 | works |  |  |
| Ctrl+F9 | works |  |  |
| Ctrl+F10 | works |  |  |
| Ctrl+F11 | works |  |  |
| Ctrl+F12 | works |  |  |

## The last things received

- asked for Ctrl+Shift+W, after 5518 ms: Char(' ')
- asked for Ctrl+Shift+X, after 2671 ms: Char('X') with Control
- asked for Ctrl+Shift+Y, after 2344 ms: Char('Y') with Control
- asked for Alt+Space, after 9483 ms: Backspace
- asked for Ctrl+Shift+Y, after 4243 ms: Char('Y') with Control
- asked for Alt+Space, after 3753 ms: FocusLost
- asked for Alt+Space, after 11567 ms: FocusGained
- asked for Alt+Space, after 3091 ms: Char(' ')
- asked for Insert, after 3098 ms: Insert
- asked for Shift+Insert, after 2812 ms: a paste of 33 characters
- asked for Shift+Delete, after 2863 ms: Delete with Shift
- asked for Ctrl+Page Up, after 5001 ms: PageUp with Control
- asked for Ctrl+Page Down, after 1227 ms: PageDown with Control
- asked for Ctrl+Insert, after 2511 ms: Insert with Control
- asked for Ctrl+Return, after 4008 ms: Enter with Control
- asked for Ctrl+Tab, after 5033 ms: FocusLost
- asked for Ctrl+Tab, after 684 ms: FocusGained
- asked for Ctrl+Tab, after 887 ms: FocusLost
- asked for Ctrl+Tab, after 263 ms: FocusGained
- asked for Ctrl+Tab, after 1233 ms: Char(' ')
- asked for Alt+Left, after 3071 ms: Left with Alt
- asked for Alt+Right, after 872 ms: Right with Alt
- asked for Alt+Home, after 2927 ms: Home with Alt
- asked for Alt+End, after 780 ms: End with Alt
- asked for Alt+Page Up, after 3284 ms: PageUp with Alt
- asked for Alt+Page Down, after 1043 ms: PageDown with Alt
- asked for Alt+Insert, after 5812 ms: Insert with Alt
- asked for Alt+Return, after 4088 ms: Resize(565, 74)
- asked for Alt+Return, after 4546 ms: Resize(139, 72)
- asked for Alt+Return, after 2189 ms: Char(' ')
- asked for Ctrl+Shift+Page Up, after 13271 ms: Char(' ')
- asked for Ctrl+Shift+Page Down, after 3568 ms: Char(' ')
- asked for Ctrl+Shift+Insert, after 2503 ms: Insert with Shift+Control
- asked for Ctrl+Shift+Delete, after 1724 ms: Delete with Shift+Control
- asked for Ctrl+Shift+Backspace, after 3476 ms: Backspace with Shift+Control
- asked for Ctrl+Shift+Return, after 3040 ms: Enter with Shift+Control
- asked for Ctrl+Shift+Tab, after 3537 ms: FocusLost
- asked for Ctrl+Shift+Tab, after 1190 ms: FocusGained
- asked for Ctrl+Shift+Tab, after 927 ms: Char(' ')
- asked for Alt+Shift+Left, after 4911 ms: Left with Shift+Alt
- asked for Alt+Shift+Right, after 924 ms: Right with Shift+Alt
- asked for Alt+Shift+Home, after 5463 ms: Home with Shift+Alt
- asked for Alt+Shift+End, after 1131 ms: End with Shift+Alt
- asked for Alt+Shift+Page Up, after 2668 ms: PageUp with Shift+Alt
- asked for Alt+Shift+Page Down, after 968 ms: PageDown with Shift+Alt
- asked for Alt+Shift+Insert, after 3175 ms: Insert with Shift+Alt
- asked for Alt+Shift+Delete, after 1052 ms: Delete with Shift+Alt
- asked for Alt+Shift+Backspace, after 3047 ms: Backspace with Shift+Alt
- asked for Alt+Shift+Return, after 3972 ms: Enter with Shift+Alt
- asked for Ctrl+Alt+Up, after 4175 ms: Up with Control+Alt
- asked for Ctrl+Alt+Down, after 1299 ms: Down with Control+Alt
- asked for Ctrl+Alt+Left, after 804 ms: Left with Control+Alt
- asked for Ctrl+Alt+Right, after 731 ms: Right with Control+Alt
- asked for Ctrl+Alt+Home, after 4156 ms: Home with Control+Alt
- asked for Ctrl+Alt+End, after 2036 ms: End with Control+Alt
- asked for Ctrl+Alt+Page Up, after 5379 ms: PageUp with Control+Alt
- asked for Ctrl+Alt+Page Down, after 764 ms: PageDown with Control+Alt
- asked for Ctrl+Alt+Insert, after 2172 ms: Insert with Control+Alt
- asked for Ctrl+Alt+Return, after 8147 ms: Enter with Control+Alt
- asked for F2, after 5099 ms: F(2)
- asked for F4, after 2071 ms: F(4)
- asked for F5, after 8680 ms: F(5)
- asked for F6, after 747 ms: F(6)
- asked for F7, after 595 ms: F(7)
- asked for F8, after 820 ms: F(8)
- asked for F9, after 927 ms: F(9)
- asked for F10, after 772 ms: F(10)
- asked for F11, after 619 ms: Resize(565, 74)
- asked for F11, after 2390 ms: Resize(139, 72)
- asked for F11, after 2462 ms: Char(' ')
- asked for F12, after 1219 ms: F(12)
- asked for Shift+F1, after 5259 ms: F(1) with Shift
- asked for Shift+F2, after 1144 ms: F(2) with Shift
- asked for Shift+F3, after 724 ms: F(3) with Shift
- asked for Shift+F4, after 771 ms: F(4) with Shift
- asked for Shift+F5, after 2535 ms: F(5) with Shift
- asked for Shift+F6, after 620 ms: F(6) with Shift
- asked for Shift+F7, after 708 ms: F(7) with Shift
- asked for Shift+F8, after 987 ms: F(8) with Shift
- asked for Shift+F9, after 899 ms: F(9) with Shift
- asked for Shift+F10, after 1056 ms: F(10) with Shift
- asked for Shift+F11, after 1252 ms: F(11) with Shift
- asked for Shift+F12, after 1103 ms: F(12) with Shift
- asked for Ctrl+F1, after 4459 ms: F(1) with Control
- asked for Ctrl+F2, after 1372 ms: F(2) with Control
- asked for Ctrl+F3, after 863 ms: F(3) with Control
- asked for Ctrl+F5, after 1687 ms: F(4) with Control
- asked for Ctrl+F6, after 1104 ms: F(5) with Control
- asked for Ctrl+F7, after 5024 ms: Backspace
- asked for Ctrl+F6, after 707 ms: Backspace
- asked for Ctrl+F5, after 6255 ms: F(5) with Control
- asked for Ctrl+F6, after 900 ms: F(6) with Control
- asked for Ctrl+F7, after 679 ms: F(7) with Control
- asked for Ctrl+F8, after 748 ms: F(8) with Control
- asked for Ctrl+F9, after 831 ms: F(9) with Control
- asked for Ctrl+F10, after 995 ms: F(10) with Control
- asked for Ctrl+F11, after 2112 ms: F(11) with Control
- asked for Ctrl+F12, after 2323 ms: F(12) with Control
