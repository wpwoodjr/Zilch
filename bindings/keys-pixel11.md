# Zilch's key test

- System: linux aarch64
- Terminal: xterm-256color
- Keys come by: control characters and escape sequences
- Bindings: new

Keys `new` uses: 104 work, of 128 tried (there are 128).
Other keys: 84 work, of 170 tried (there are 170).

These it uses don't work here:

- Ctrl+Space sends nothing (In a keyboard macro: you type the answer)
- Ctrl+_ sends nothing (Make the line, or the selection's lines, comments; or if they all are, take that away)
- Ctrl+/ sends nothing (Make the line, or the selection's lines, comments; or if they all are, take that away)
- Alt+W sends nothing (In the find box, whether only whole words match)
- Ctrl+Shift+K sends nothing (Delete the line)
- Ctrl+Shift+Z sends nothing (Redo)
- Ctrl+Shift+2 arrives as Ctrl+Space (In a keyboard macro: you type the answer)
- Shift+Page Up sends nothing (Up a window's height)
- Shift+Page Down sends nothing (Down a window's height)
- Shift+Backspace arrives as Backspace (Delete the previous character)
- Shift+Enter arrives as Enter (End the line and start a new one with the same indentation, a step more after an opening bracket or the like)
- Ctrl+Backspace arrives as Ctrl+H (Delete the previous word)
- Alt+Up arrives as Ctrl+Up (Move the line, or the selection's lines, above the line before)
- Alt+Down arrives as Ctrl+Down (Move the line, or the selection's lines, below the line after)
- Alt+Left arrives as Ctrl+Left (Back a word)
- Alt+Right arrives as Ctrl+Right (Forward a word)
- Alt+Page Up arrives as Page Up (Previous page)
- Alt+Page Down arrives as Page Down (Next page)
- Ctrl+Shift+Left sends nothing (Back a word)
- Ctrl+Alt+Enter arrives as Alt+Enter (In the find box, replace every match, or every one in the selection)
- Shift+Space sends nothing (Up a window's height)
- F1 sends nothing (The help screen: every key and what it does)
- F3 sends nothing (Search again, forward or backward as the last search went)
- F4 sends nothing (Run the remembered keys, macro 0)

## Keys `new` uses: Ctrl with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+A | works |  | Select the whole file, the cursor staying where it is |
| Ctrl+C | works |  | Copy the selection, or with nothing selected the cursor's line |
| Ctrl+D | works |  | Delete the line |
| Ctrl+E | works |  | End of the answer |
| Ctrl+F | works |  | Open the find box at the top of the window, searching forward as you type; in it, the next match, and the way is forward |
| Ctrl+G | works |  | Go to a line by its number |
| Ctrl+H | works |  | Delete the previous word |
| Ctrl+J | works |  | Go to the Session log window, where your shell is running, or from there close it and go back; the shell keeps running |
| Ctrl+K | works |  | Delete to the end of the line, leaving the line break |
| Ctrl+L | works |  | Redraw the screen |
| Ctrl+O | works |  | Visit a file in a new window, or several: after a comma, on the same page; after a space, on a new one |
| Ctrl+P | works |  | List the buffers, to go to one |
| Ctrl+Q | works |  | Exit Zilch, asking whether to save the file if it's changed, or if others are, whether to save them all |
| Ctrl+R | works |  | Open the find box, looking back from the cursor |
| Ctrl+S | works |  | Save the current file |
| Ctrl+U | works |  | Delete back to the start |
| Ctrl+V | works |  | Put in what was copied: at the cursor, or a copied line above the cursor's line |
| Ctrl+X | works |  | Cut the selection, or the line |
| Ctrl+Y | works |  | Redo |
| Ctrl+Z | works |  | Undo |
| Ctrl+Space | sends nothing |  | In a keyboard macro: you type the answer |
| Ctrl+] | works |  | To the bracket that matches the one at the cursor, or just before it; inside brackets, to the one that closes them |
| Ctrl+_ | sends nothing |  | Make the line, or the selection's lines, comments; or if they all are, take that away |
| Ctrl+/ | sends nothing |  | Make the line, or the selection's lines, comments; or if they all are, take that away |

## Keys `new` uses: Alt with a letter

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+B | works |  | Back a word |
| Alt+C | works |  | In the find box, whether capitals count |
| Alt+F | works |  | Forward a word |
| Alt+L | works |  | In the find box, whether it looks only in the selection it opened with |
| Alt+O | works |  | In the find box, whether only whole words match |
| Alt+P | works |  | In the find box, whether what replaces a match takes its case |
| Alt+Q | works |  | Save all modified files and exit, asking first about the text here if it's changed and has no file |
| Alt+R | works |  | In the find box, whether it's a regular expression |
| Alt+W | sends nothing |  | In the find box, whether only whole words match |
| Alt+X | works |  | In the find box, whether it's a regular expression |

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
| Alt+^ | works |  | Go to the saved location |
| Alt+* | works |  | Go to the saved location and save the current one |
| Alt+( | works |  | Delete the next word |
| Alt+_ | works |  | Previous page |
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
| Enter | works |  | End the line and start a new one with the same indentation, a step more after an opening bracket or the like |
| Tab | works |  | Before the line's text, to where the lines above say it should start; else the next tab stop |
| Shift+Up | works |  | Up a line, staying in the same column; on the first line, to its start |
| Shift+Down | works |  | Down a line, staying in the same column; on the last line, to its end |
| Shift+Left | works |  | Back one character |
| Shift+Right | works |  | Forward one character |
| Shift+Home | works |  | The line's first character that isn't a space or tab, or its start if already there; in a line that wraps, from a later row, that row's start first |
| Shift+End | works |  | End of the line; in a line that wraps, the end of the cursor's row first |
| Shift+Page Up | sends nothing |  | Up a window's height |
| Shift+Page Down | sends nothing |  | Down a window's height |
| Shift+Backspace | arrives as Backspace | Backspace | Delete the previous character |
| Shift+Enter | arrives as Enter | Enter | End the line and start a new one with the same indentation, a step more after an opening bracket or the like |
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
| Alt+Page Up | arrives as Page Up | PageUp | Previous page |
| Alt+Page Down | arrives as Page Down | PageDown | Next page |
| Alt+Delete | works |  | Delete the next word |
| Alt+Backspace | works |  | Delete the previous word |
| Alt+Enter | works |  | In the find box, replace every match, or every one in the selection |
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
| Ctrl+Alt+Left | works |  | In a file whose lines don't wrap, scroll every line a screen to the left, the cursor coming along if it would leave what's shown |
| Ctrl+Alt+Right | works |  | In a file whose lines don't wrap, scroll every line a screen to the right, no further than the longest line shown needs, the cursor coming along if it would leave what's shown |
| Ctrl+Alt+Enter | arrives as Alt+Enter | Enter with Alt | In the find box, replace every match, or every one in the selection |
| Shift+Space | sends nothing |  | Up a window's height |

## Keys `new` uses: Function keys

| Key | | Terminal sent | Used for |
|---|---|---|---|
| F1 | sends nothing |  | The help screen: every key and what it does |
| F3 | sends nothing |  | Search again, forward or backward as the last search went |
| F4 | sends nothing |  | Run the remembered keys, macro 0 |

## Other keys: Ctrl with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+B | works |  |  |
| Ctrl+N | works |  |  |
| Ctrl+T | works |  |  |
| Ctrl+W | works |  |  |
| Ctrl+\ | works |  |  |
| Ctrl+^ | sends nothing |  |  |

## Other keys: Alt with a letter

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+A | works |  |  |
| Alt+D | sends nothing |  |  |
| Alt+E | works |  |  |
| Alt+G | works |  |  |
| Alt+H | works |  |  |
| Alt+I | sends nothing |  |  |
| Alt+J | works |  |  |
| Alt+K | sends nothing |  |  |
| Alt+M | works |  |  |
| Alt+N | works |  |  |
| Alt+S | sends nothing |  |  |
| Alt+T | sends nothing |  |  |
| Alt+U | works |  |  |
| Alt+V | sends nothing |  |  |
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
| Alt+Shift+O | arrives as O | Char('O') with Shift |  |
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
| Alt+[ | arrives as [ | Char('[') |  |
| Alt+\ | works |  |  |
| Alt+; | works |  |  |
| Alt+' | arrives as Alt+` | Char('`') with Alt |  |
| Alt+, | works |  |  |
| Alt+. | sends nothing |  |  |
| Alt+@ | works |  |  |
| Alt+$ | works |  |  |
| Alt+% | works |  |  |
| Alt+& | works |  |  |
| Alt+) | works |  |  |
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
| Insert | works |  |  |
| Shift+Insert | arrives as a paste | Paste |  |
| Shift+Delete | works |  |  |
| Ctrl+Page Up | works |  |  |
| Ctrl+Page Down | works |  |  |
| Ctrl+Insert | sends nothing |  |  |
| Ctrl+Enter | arrives as Enter | Enter |  |
| Ctrl+Tab | sends nothing |  |  |
| Alt+Home | works |  |  |
| Alt+End | works |  |  |
| Alt+Insert | arrives as Insert | Insert |  |
| Ctrl+Shift+Page Up | sends nothing |  |  |
| Ctrl+Shift+Page Down | sends nothing |  |  |
| Ctrl+Shift+Insert | sends nothing |  |  |
| Ctrl+Shift+Delete | works |  |  |
| Ctrl+Shift+Backspace | arrives as Ctrl+H | Char('h') with Control |  |
| Ctrl+Shift+Enter | arrives as Enter | Enter |  |
| Ctrl+Shift+Tab | sends nothing |  |  |
| Alt+Shift+Home | works |  |  |
| Alt+Shift+End | works |  |  |
| Alt+Shift+Page Up | sends nothing |  |  |
| Alt+Shift+Page Down | sends nothing |  |  |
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
| F2 | sends nothing |  |  |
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

## The last things received

- asked for Shift+Space, after 0 ms: FocusGained
- asked for Shift+Space, after 7759 ms: Char(' ')
