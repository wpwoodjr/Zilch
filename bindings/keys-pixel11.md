# Zilch's key test

- System: linux aarch64
- Terminal: xterm-256color
- Keys come by: control characters and escape sequences
- Bindings: new

Keys `new` uses: 85 work, of 101 tried (there are 101).
Other keys: 103 work, of 196 tried (there are 196).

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
- Ctrl+Shift+Left sends nothing (Back a word)
- F1 sends nothing (The help screen: every key and what it does)
- F3 sends nothing (Search forward again, as ^F Return does)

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
| Ctrl+Space | sends nothing |  | In a keyboard macro: you type the answer |
| Ctrl+_ | sends nothing |  | Make the line, or the selection's lines, comments; or if they all are, take that away |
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

## Keys `new` uses: Function keys

| Key | | Terminal sent | Used for |
|---|---|---|---|
| F1 | sends nothing |  | The help screen: every key and what it does |
| F3 | sends nothing |  | Search forward again, as ^F Return does |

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
| Alt+D | sends nothing |  |  |
| Alt+E | works |  |  |
| Alt+F | works |  |  |
| Alt+G | works |  |  |
| Alt+H | works |  |  |
| Alt+I | sends nothing |  |  |
| Alt+J | works |  |  |
| Alt+K | sends nothing |  |  |
| Alt+L | works |  |  |
| Alt+M | works |  |  |
| Alt+N | works |  |  |
| Alt+O | works |  |  |
| Alt+P | works |  |  |
| Alt+Q | works |  |  |
| Alt+S | sends nothing |  |  |
| Alt+T | sends nothing |  |  |
| Alt+U | works |  |  |
| Alt+V | sends nothing |  |  |
| Alt+W | sends nothing |  |  |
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
| Alt+Shift+O | arrives as O | Char('O') with Shift |  |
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
| Alt+[ | arrives as [ | Char('[') |  |
| Alt+] | works |  |  |
| Alt+; | works |  |  |
| Alt+' | arrives as Alt+` | Char('`') with Alt |  |
| Alt+, | works |  |  |
| Alt+. | sends nothing |  |  |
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
| Alt+" | arrives as Alt+~ | Char('~') with Alt |  |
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
| Ctrl+Shift+V | arrives as a paste | Paste |  |
| Ctrl+Shift+W | sends nothing |  |  |
| Ctrl+Shift+X | sends nothing |  |  |
| Ctrl+Shift+Y | sends nothing |  |  |

## Other keys: Arrows, Home, End and the like

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+Space | sends nothing |  |  |
| Insert | works |  |  |
| Shift+Insert | arrives as a paste | Paste |  |
| Shift+Delete | works |  |  |
| Ctrl+Page Up | works |  |  |
| Ctrl+Page Down | works |  |  |
| Ctrl+Insert | sends nothing |  |  |
| Ctrl+Return | arrives as Return | Enter |  |
| Ctrl+Tab | sends nothing |  |  |
| Alt+Left | arrives as Ctrl+Left | Left with Control |  |
| Alt+Right | arrives as Ctrl+Right | Right with Control |  |
| Alt+Home | works |  |  |
| Alt+End | works |  |  |
| Alt+Page Up | arrives as Page Up | PageUp |  |
| Alt+Page Down | arrives as Page Down | PageDown |  |
| Alt+Insert | arrives as Insert | Insert |  |
| Alt+Return | works |  |  |
| Ctrl+Shift+Page Up | sends nothing |  |  |
| Ctrl+Shift+Page Down | sends nothing |  |  |
| Ctrl+Shift+Insert | sends nothing |  |  |
| Ctrl+Shift+Delete | works |  |  |
| Ctrl+Shift+Backspace | arrives as Ctrl+H | Char('h') with Control |  |
| Ctrl+Shift+Return | arrives as Return | Enter |  |
| Ctrl+Shift+Tab | sends nothing |  |  |
| Alt+Shift+Left | works |  |  |
| Alt+Shift+Right | works |  |  |
| Alt+Shift+Home | works |  |  |
| Alt+Shift+End | works |  |  |
| Alt+Shift+Page Up | sends nothing |  |  |
| Alt+Shift+Page Down | sends nothing |  |  |
| Alt+Shift+Insert | sends nothing |  |  |
| Alt+Shift+Delete | works |  |  |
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
| F2 | sends nothing |  |  |
| F4 | sends nothing |  |  |
| F5 | sends nothing |  |  |
| F6 | sends nothing |  |  |
| F7 | sends nothing |  |  |
| F8 | sends nothing |  |  |
| F9 | sends nothing |  |  |
| F10 | sends nothing |  |  |
| F11 | sends nothing |  |  |
| F12 | sends nothing |  |  |
| Shift+F1 | sends nothing |  |  |
| Shift+F2 | sends nothing |  |  |
| Shift+F3 | sends nothing |  |  |
| Shift+F4 | sends nothing |  |  |
| Shift+F5 | sends nothing |  |  |
| Shift+F6 | sends nothing |  |  |
| Shift+F7 | sends nothing |  |  |
| Shift+F8 | sends nothing |  |  |
| Shift+F9 | sends nothing |  |  |
| Shift+F10 | sends nothing |  |  |
| Shift+F11 | sends nothing |  |  |
| Shift+F12 | sends nothing |  |  |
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
