# Zilch's key test

- System: linux aarch64
- Terminal: xterm-256color
- Keys come by: the kitty protocol
- Bindings: new

Keys `new` uses: 101 work, of 108 tried (there are 108).
Other keys: 174 work, of 190 tried (there are 190).

These it uses don't work here:

- Alt+- sends nothing (Previous page)
- Alt++ sends nothing (Next page)
- Ctrl+Shift+2 arrives as Ctrl+Space (In a keyboard macro: you type the answer)
- Ctrl+Home arrives as Home (Top of the file)
- Ctrl+End arrives as End (The very end of the file)
- Ctrl+Delete arrives as Delete (Delete the next word)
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
| Ctrl+J | works |  | Scroll the text up one line |
| Ctrl+K | works |  | Scroll the text down one line |
| Ctrl+L | works |  | Redraw the screen |
| Ctrl+O | works |  | Visit a file in a new window, or several: after a comma, on the same page; after a space, on a new one |
| Ctrl+P | works |  | List the buffers, to go to one |
| Ctrl+Q | works |  | Exit Zilch, asking whether to save the file if it's changed, or if others are, whether to save them all |
| Ctrl+R | works |  | Query replace one string with another, starting with any text selected |
| Ctrl+S | works |  | Write the current file |
| Ctrl+U | works |  | Delete back to the start |
| Ctrl+V | works |  | Put in what was copied: at the cursor, or a copied line above the cursor's line |
| Ctrl+X | works |  | Cut the selection, or the line |
| Ctrl+Y | works |  | Redo |
| Ctrl+Z | works |  | Undo |
| Ctrl+Space | works |  | In a keyboard macro: you type the answer |
| Ctrl+_ | works |  | Make the line, or the selection's lines, comments; or if they all are, take that away |
| Ctrl+/ | works |  | Make the line, or the selection's lines, comments; or if they all are, take that away |

## Keys `new` uses: Alt with a letter

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+B | works |  | Back a word |
| Alt+C | works |  | Then a key: that key with Alt |
| Alt+F | works |  | Forward a word |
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
| Alt+- | sends nothing |  | Previous page |
| Alt+= | works |  | Save the current location |
| Alt+\ | works |  | Search backward, selecting the match |
| Alt+/ | works |  | Make the line, or the selection's lines, comments; or if they all are, take that away |
| Alt+! | works |  | Write checkpoints |
| Alt+# | works |  | Go to a page by number; a new page starts as a copy of this one |
| Alt+$ | works |  | A shell, until you type exit |
| Alt+% | works |  | Show buffer information |
| Alt+^ | works |  | Go to the saved location |
| Alt+* | works |  | Go to the saved location and save the current one |
| Alt+( | works |  | Delete the next word |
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
| Ctrl+Shift+K | works |  | Delete the line |
| Ctrl+Shift+Z | works |  | Redo |
| Ctrl+Shift+2 | arrives as Ctrl+Space | Char('@') with Control | In a keyboard macro: you type the answer |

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
| Ctrl+Home | arrives as Home | Home | Top of the file |
| Ctrl+End | arrives as End | End | The very end of the file |
| Ctrl+Delete | arrives as Delete | Delete | Delete the next word |
| Ctrl+Backspace | works |  | Delete the previous word |
| Alt+Up | works |  | Move the line, or the selection's lines, above the line before |
| Alt+Down | works |  | Move the line, or the selection's lines, below the line after |
| Alt+Left | works |  | Back a word |
| Alt+Right | works |  | Forward a word |
| Alt+Delete | works |  | Delete the next word |
| Alt+Backspace | works |  | Delete the previous word |
| Ctrl+Shift+Up | works |  | Back to a procedure, with the comments above it |
| Ctrl+Shift+Down | works |  | Forward to a procedure, with the comments above it |
| Ctrl+Shift+Left | works |  | Back a word |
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
| F3 | works |  | Search forward again, as ^F Return does |

## Other keys: Ctrl with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+B | works |  |  |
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
| Alt+D | works |  |  |
| Alt+E | works |  |  |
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
| Alt+Shift+O | works |  |  |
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
| Alt+[ | works |  |  |
| Alt+] | works |  |  |
| Alt+; | works |  |  |
| Alt+' | works |  |  |
| Alt+, | works |  |  |
| Alt+. | works |  |  |
| Alt+` | works |  |  |
| Alt+@ | works |  |  |
| Alt+& | works |  |  |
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
| Ctrl+Shift+A | works |  |  |
| Ctrl+Shift+B | works |  |  |
| Ctrl+Shift+C | sends nothing |  |  |
| Ctrl+Shift+D | works |  |  |
| Ctrl+Shift+E | works |  |  |
| Ctrl+Shift+F | sends nothing |  |  |
| Ctrl+Shift+G | works |  |  |
| Ctrl+Shift+H | works |  |  |
| Ctrl+Shift+I | works |  |  |
| Ctrl+Shift+J | works |  |  |
| Ctrl+Shift+L | works |  |  |
| Ctrl+Shift+M | works |  |  |
| Ctrl+Shift+N | works |  |  |
| Ctrl+Shift+O | works |  |  |
| Ctrl+Shift+P | works |  |  |
| Ctrl+Shift+Q | works |  |  |
| Ctrl+Shift+R | works |  |  |
| Ctrl+Shift+S | works |  |  |
| Ctrl+Shift+T | sends nothing |  |  |
| Ctrl+Shift+U | works |  |  |
| Ctrl+Shift+V | sends nothing |  |  |
| Ctrl+Shift+W | sends nothing |  |  |
| Ctrl+Shift+X | works |  |  |
| Ctrl+Shift+Y | works |  |  |

## Other keys: Arrows, Home, End and the like

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+Space | works |  |  |
| Insert | sends nothing |  |  |
| Shift+Insert | sends nothing |  |  |
| Shift+Delete | works |  |  |
| Ctrl+Page Up | arrives as Page Up | PageUp |  |
| Ctrl+Page Down | arrives as Page Down | PageDown |  |
| Ctrl+Insert | sends nothing |  |  |
| Ctrl+Return | works |  |  |
| Ctrl+Tab | sends nothing |  |  |
| Alt+Home | works |  |  |
| Alt+End | works |  |  |
| Alt+Page Up | works |  |  |
| Alt+Page Down | works |  |  |
| Alt+Insert | sends nothing |  |  |
| Alt+Return | works |  |  |
| Ctrl+Shift+Page Up | works |  |  |
| Ctrl+Shift+Page Down | works |  |  |
| Ctrl+Shift+Insert | sends nothing |  |  |
| Ctrl+Shift+Delete | works |  |  |
| Ctrl+Shift+Backspace | works |  |  |
| Ctrl+Shift+Return | works |  |  |
| Ctrl+Shift+Tab | sends nothing |  |  |
| Alt+Shift+Home | works |  |  |
| Alt+Shift+End | works |  |  |
| Alt+Shift+Page Up | works |  |  |
| Alt+Shift+Page Down | works |  |  |
| Alt+Shift+Insert | sends nothing |  |  |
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
| Ctrl+Alt+Insert | sends nothing |  |  |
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
| F11 | works |  |  |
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

- asked for Alt+Home, after 5794 ms: Home
- asked for Alt+End, after 3185 ms: End with Alt
- asked for Alt+Page Up, after 3197 ms: Backspace
- asked for Alt+End, after 602 ms: Backspace
- asked for Alt+Home, after 4977 ms: Home with Alt
- asked for Alt+End, after 4523 ms: Backspace
- asked for Alt+Home, after 608 ms: Backspace
- asked for Ctrl+Tab, after 8724 ms: Char(' ')
- asked for Alt+Home, after 4353 ms: Home
- asked for Alt+End, after 4381 ms: Backspace
- asked for Alt+Home, after 3956 ms: Home
- asked for Alt+End, after 2198 ms: Backspace
- asked for Alt+Home, after 2588 ms: Home with Alt
- asked for Alt+End, after 1013 ms: End with Alt
- asked for Alt+Page Up, after 2016 ms: PageUp with Alt
- asked for Alt+Page Down, after 775 ms: PageDown with Alt
- asked for Alt+Insert, after 2400 ms: Char(' ')
- asked for Alt+Return, after 3136 ms: Enter with Alt
- asked for Ctrl+Shift+Page Up, after 5395 ms: Up with Shift+Control
- asked for Ctrl+Shift+Page Down, after 8008 ms: Backspace
- asked for Ctrl+Shift+Page Up, after 3026 ms: PageUp
- asked for Ctrl+Shift+Page Down, after 4306 ms: PageDown with Shift+Control
- asked for Ctrl+Shift+Insert, after 2164 ms: Backspace
- asked for Ctrl+Shift+Page Down, after 641 ms: Backspace
- asked for Ctrl+Shift+Page Up, after 6413 ms: PageUp with Shift+Control
- asked for Ctrl+Shift+Page Down, after 1433 ms: PageDown with Shift+Control
- asked for Ctrl+Shift+Insert, after 2235 ms: Char(' ')
- asked for Ctrl+Shift+Delete, after 3491 ms: Delete
- asked for Ctrl+Shift+Backspace, after 2264 ms: Left
- asked for Ctrl+Shift+Return, after 2347 ms: Backspace
- asked for Ctrl+Shift+Backspace, after 434 ms: Backspace
- asked for Ctrl+Shift+Return, after 7425 ms: Backspace
- asked for Ctrl+Shift+Backspace, after 2426 ms: Char('b')
- asked for Ctrl+Shift+Delete, after 4944 ms: Delete with Shift+Control
- asked for Ctrl+Shift+Backspace, after 7623 ms: Backspace with Shift+Control
- asked for Ctrl+Shift+Return, after 2902 ms: Enter with Shift+Control
- asked for Ctrl+Shift+Tab, after 8618 ms: Char(' ')
- asked for Alt+Shift+Home, after 6985 ms: Home with Alt
- asked for Alt+Shift+End, after 2140 ms: Left
- asked for Alt+Shift+Page Up, after 2583 ms: Backspace
- asked for Alt+Shift+End, after 466 ms: Backspace
- asked for Alt+Shift+Home, after 28238 ms: Home with Shift+Alt
- asked for Alt+Shift+End, after 3051 ms: End with Shift+Alt
- asked for Alt+Shift+Page Up, after 2173 ms: PageUp with Shift+Alt
- asked for Alt+Shift+Page Down, after 664 ms: PageDown with Shift+Alt
- asked for Alt+Shift+Insert, after 2954 ms: Char(' ')
- asked for Alt+Shift+Delete, after 3798 ms: Delete with Shift
- asked for Alt+Shift+Backspace, after 4955 ms: Backspace with Shift
- asked for Alt+Shift+Return, after 3635 ms: Backspace
- asked for Alt+Shift+Backspace, after 523 ms: Char('b')
- asked for Alt+Shift+Delete, after 6106 ms: Delete with Shift+Alt
- asked for Alt+Shift+Backspace, after 3613 ms: Backspace with Shift+Alt
- asked for Alt+Shift+Return, after 2629 ms: Enter with Shift+Alt
- asked for Ctrl+Alt+Up, after 4718 ms: Up with Control+Alt
- asked for Ctrl+Alt+Down, after 911 ms: Down with Control+Alt
- asked for Ctrl+Alt+Left, after 1057 ms: Left with Control+Alt
- asked for Ctrl+Alt+Right, after 583 ms: Right with Control+Alt
- asked for Ctrl+Alt+Home, after 3537 ms: Home with Control+Alt
- asked for Ctrl+Alt+End, after 857 ms: End with Control+Alt
- asked for Ctrl+Alt+Page Up, after 2310 ms: PageUp with Control+Alt
- asked for Ctrl+Alt+Page Down, after 545 ms: PageDown with Control+Alt
- asked for Ctrl+Alt+Insert, after 2395 ms: Char(' ')
- asked for Ctrl+Alt+Return, after 8237 ms: Enter with Control+Alt
- asked for F2, after 4796 ms: F(2)
- asked for F4, after 2729 ms: F(4)
- asked for F5, after 545 ms: F(5)
- asked for F6, after 529 ms: F(6)
- asked for F7, after 611 ms: F(7)
- asked for F8, after 710 ms: F(8)
- asked for F9, after 858 ms: F(9)
- asked for F10, after 1396 ms: F(10)
- asked for F11, after 1077 ms: F(11)
- asked for F12, after 1086 ms: F(12)
- asked for Shift+F1, after 5122 ms: F(1) with Shift
- asked for Shift+F2, after 1076 ms: F(2) with Shift
- asked for Shift+F3, after 620 ms: F(3) with Shift
- asked for Shift+F4, after 628 ms: F(4) with Shift
- asked for Shift+F5, after 1122 ms: F(5) with Shift
- asked for Shift+F6, after 656 ms: F(6) with Shift
- asked for Shift+F7, after 784 ms: F(7) with Shift
- asked for Shift+F8, after 1241 ms: F(8) with Shift
- asked for Shift+F9, after 2720 ms: F(9) with Shift
- asked for Shift+F10, after 1205 ms: F(10) with Shift
- asked for Shift+F11, after 783 ms: F(11) with Shift
- asked for Shift+F12, after 722 ms: F(12) with Shift
- asked for Ctrl+F1, after 5826 ms: F(1) with Control
- asked for Ctrl+F2, after 684 ms: F(2) with Control
- asked for Ctrl+F3, after 555 ms: F(3) with Control
- asked for Ctrl+F5, after 885 ms: F(4) with Control
- asked for Ctrl+F6, after 1177 ms: F(5) with Control
- asked for Ctrl+F7, after 3917 ms: Backspace
- asked for Ctrl+F6, after 590 ms: Backspace
- asked for Ctrl+F5, after 5611 ms: F(5) with Control
- asked for Ctrl+F6, after 1426 ms: F(6) with Control
- asked for Ctrl+F7, after 837 ms: F(7) with Control
- asked for Ctrl+F8, after 1368 ms: F(8) with Control
- asked for Ctrl+F9, after 2155 ms: F(9) with Control
- asked for Ctrl+F10, after 711 ms: F(10) with Control
- asked for Ctrl+F11, after 1295 ms: F(11) with Control
- asked for Ctrl+F12, after 3333 ms: F(12) with Control
