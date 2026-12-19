# Zilch's key test

- System: linux aarch64
- Terminal: xterm-256color
- Keys come by: control characters and escape sequences
- Bindings: new

Keys `new` uses: 91 work, of 108 tried (there are 108).
Other keys: 0 work, of 0 tried (there are 190).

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
| Ctrl+Space | sends nothing |  | In a keyboard macro: you type the answer |
| Ctrl+_ | sends nothing |  | Make the line, or the selection's lines, comments; or if they all are, take that away |
| Ctrl+/ | sends nothing |  | Make the line, or the selection's lines, comments; or if they all are, take that away |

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
| Alt+( | works |  | Delete the next word |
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
| F3 | works |  | Search forward again, as ^F Return does |

## The last things received

- asked for Alt+2, after 477 ms: Char('2') with Alt
- asked for Alt+3, after 538 ms: Char('3') with Alt
- asked for Alt+4, after 520 ms: Char('4') with Alt
- asked for Alt+5, after 521 ms: Char('5') with Alt
- asked for Alt+6, after 606 ms: Char('6') with Alt
- asked for Alt+7, after 574 ms: Char('7') with Alt
- asked for Alt+8, after 572 ms: Char('8') with Alt
- asked for Alt+9, after 1295 ms: Char('9') with Alt
- asked for Alt+0, after 911 ms: Char('0') with Alt
- asked for Alt+-, after 9105 ms: Char('-') with Alt
- asked for Alt+=, after 1978 ms: Char('=') with Alt
- asked for Alt+\, after 2332 ms: Char('\\') with Alt
- asked for Alt+/, after 1716 ms: Char('/') with Alt
- asked for Alt+!, after 1958 ms: Char('!') with Alt
- asked for Alt+#, after 2047 ms: Char('#') with Alt
- asked for Alt+$, after 738 ms: Char('$') with Alt
- asked for Alt+%, after 1234 ms: Char('%') with Alt
- asked for Alt+^, after 2025 ms: Char('^') with Alt
- asked for Alt+*, after 1654 ms: Char('*') with Alt
- asked for Alt+(, after 1886 ms: Char('(') with Alt
- asked for Alt++, after 2314 ms: Char('+') with Alt
- asked for Alt+<, after 2485 ms: Char('<') with Alt
- asked for Alt+>, after 1202 ms: Char('>') with Alt
- asked for Alt+?, after 2206 ms: Char('?') with Alt
- asked for Ctrl+Alt+C, after 4668 ms: Char('c') with Control+Alt
- asked for Ctrl+Shift+K, after 6848 ms: Char(' ')
- asked for Ctrl+Shift+Z, after 2401 ms: Char(' ')
- asked for Ctrl+Shift+2, after 7790 ms: Char(' ') with Control
- asked for Up, after 6138 ms: Up
- asked for Down, after 1327 ms: Down
- asked for Left, after 430 ms: Left
- asked for Right, after 547 ms: Right
- asked for Home, after 2716 ms: Home
- asked for End, after 670 ms: End
- asked for Page Up, after 529 ms: PageUp
- asked for Page Down, after 879 ms: PageDown
- asked for Delete, after 1692 ms: Delete
- asked for Backspace, after 2304 ms: Backspace
- asked for Return, after 2228 ms: Enter
- asked for Tab, after 1364 ms: Tab
- asked for Shift+Up, after 4388 ms: Up with Shift
- asked for Shift+Down, after 649 ms: Down with Shift
- asked for Shift+Left, after 1144 ms: Left with Shift
- asked for Shift+Right, after 1042 ms: Right with Shift
- asked for Shift+Home, after 3507 ms: Home
- asked for Shift+End, after 5923 ms: Backspace
- asked for Shift+Home, after 4196 ms: Home with Shift
- asked for Shift+End, after 6467 ms: End
- asked for Shift+Page Up, after 2008 ms: Backspace
- asked for Shift+End, after 2253 ms: Home with Shift
- asked for Shift+Page Up, after 2051 ms: Backspace
- asked for Shift+End, after 687 ms: Backspace
- asked for Shift+Home, after 2520 ms: Home
- asked for Shift+End, after 1380 ms: Backspace
- asked for Shift+Home, after 1979 ms: Home with Shift
- asked for Shift+End, after 4577 ms: End with Shift
- asked for Shift+Page Up, after 10924 ms: Home with Shift
- asked for Shift+Page Down, after 6304 ms: Backspace
- asked for Shift+Page Up, after 6551 ms: Char(' ')
- asked for Shift+Page Down, after 7747 ms: Char(' ')
- asked for Shift+Backspace, after 36035 ms: Enter
- asked for Shift+Return, after 5701 ms: Backspace
- asked for Shift+Backspace, after 6856 ms: Backspace
- asked for Shift+Return, after 11080 ms: Enter
- asked for Shift+Tab, after 6829 ms: BackTab with Shift
- asked for Shift+Tab, after 0 ms: FocusLost
- asked for Ctrl+Up, after 16073 ms: FocusGained
- asked for Ctrl+Up, after 6766 ms: Up with Control
- asked for Ctrl+Down, after 1159 ms: Down with Control
- asked for Ctrl+Left, after 778 ms: Left with Control
- asked for Ctrl+Right, after 779 ms: Right with Control
- asked for Ctrl+Home, after 2548 ms: Home with Control
- asked for Ctrl+End, after 992 ms: End with Control
- asked for Ctrl+Delete, after 3430 ms: Delete with Control
- asked for Ctrl+Backspace, after 2509 ms: Char('h') with Control
- asked for Alt+Up, after 9094 ms: Up with Control
- asked for Alt+Down, after 7889 ms: Down with Control
- asked for Alt+Left, after 3087 ms: Left with Control
- asked for Alt+Right, after 10622 ms: Backspace
- asked for Alt+Left, after 5148 ms: Left with Control
- asked for Alt+Right, after 3267 ms: Right with Control
- asked for Alt+Delete, after 4647 ms: Delete with Alt
- asked for Alt+Backspace, after 2463 ms: Backspace with Alt
- asked for Ctrl+Shift+Up, after 7659 ms: Up with Shift+Control
- asked for Ctrl+Shift+Down, after 1078 ms: Down with Shift+Control
- asked for Ctrl+Shift+Left, after 4984 ms: FocusLost
- asked for Ctrl+Shift+Left, after 3924 ms: FocusLost
- asked for Ctrl+Shift+Left, after 51 ms: FocusGained
- asked for Ctrl+Shift+Left, after 2578 ms: Char(' ')
- asked for Ctrl+Shift+Right, after 1266 ms: Right with Shift+Control
- asked for Ctrl+Shift+Home, after 3507 ms: Home with Shift+Control
- asked for Ctrl+Shift+End, after 1379 ms: End with Shift+Control
- asked for Alt+Shift+Up, after 7401 ms: Up with Shift+Alt
- asked for Alt+Shift+Down, after 1127 ms: Down with Shift+Alt
- asked for Alt+Shift+Left, after 1649 ms: Left with Shift+Alt
- asked for Alt+Shift+Right, after 1177 ms: Right with Shift+Alt
- asked for Shift+Space, after 6414 ms: Char(' ')
- asked for F1, after 5051 ms: F(1)
- asked for F3, after 1564 ms: F(3)
- asked for Ctrl+B, after 13959 ms: Esc
