# Zilch's key test

- System: linux aarch64
- Terminal: xterm-256color
- Keys come by: the kitty protocol
- Bindings: default

Keys `default` uses: 134 work, of 138 tried (there are 138).
Other keys: 174 work, of 198 tried (there are 198).

These it uses don't work here:

- Alt+- sends nothing (Previous page)
- Alt++ sends nothing (Next page)
- Insert sends nothing (Insert mode)
- Shift+Space sends nothing (Insert mode, typing a space)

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
| Ctrl+/ | works |  | Make the line, or the selection's lines, comments; or if they all are, take that away |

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
| Alt+N | works |  | In the find box, go to the next match the way it's going, leaving this one as it is |
| Alt+O | works |  | In the find box, whether only whole words match |
| Alt+P | works |  | In the find box, whether what replaces a match takes its case |
| Alt+Q | works |  | Save all modified files and exit, asking first about the text here if it's changed and has no file |
| Alt+R | works |  | In the find box, whether it's a regular expression |
| Alt+W | works |  | In the find box, whether only whole words match |
| Alt+X | works |  | In the find box, whether it's a regular expression |

## Keys `default` uses: Alt+Shift with a letter

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+Shift+E | works |  | Enlarge the window by one line, as dragging its mode line down would, squashing others to their mode lines if it must |
| Alt+Shift+N | works |  | Go to the window below, or the top one from the bottom, to the pane last used in it |
| Alt+Shift+P | works |  | Go to the window above, or the bottom one from the top, to the pane last used in it |
| Alt+Shift+S | works |  | Shrink the window by one line, giving it to the window below |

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
| Alt+= | works |  | Save the current location |
| Alt+] | works |  | Select from the bracket at the cursor to the one that matches it, both included; inside brackets, select them and what's between |
| Alt+, | works |  | Back to a procedure, with the comments above it |
| Alt+. | works |  | Forward to a procedure, with the comments above it |
| Alt+/ | works |  | Make the line, or the selection's lines, comments; or if they all are, take that away |
| Alt+` | works |  | Go to the Session log window, where your shell is running, or from there close it and go back; the shell keeps running |
| Alt+! | works |  | Write checkpoints |
| Alt+# | works |  | Go to a page by number; a new page starts as a copy of this one |
| Alt+^ | works |  | Go to the saved location |
| Alt+* | works |  | Go to the saved location and save the current one |
| Alt+( | works |  | Delete the next word |
| Alt+_ | works |  | Previous page |
| Alt++ | sends nothing |  | Next page |
| Alt+< | works |  | Back to a procedure, with the comments above it |
| Alt+> | works |  | Forward to a procedure, with the comments above it |
| Alt+? | works |  | The help screen: every key and what it does |

## Keys `default` uses: Ctrl+Alt with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+Alt+B | works |  | Opens a menu: This file |
| Ctrl+Alt+E | works |  | Editing |
| Ctrl+Alt+P | works |  | Opens a menu: This pane |
| Ctrl+Alt+W | works |  | Opens a menu: This window |
| Ctrl+Alt+X | works |  | Macros |
| Ctrl+Alt+Z | works |  | Opens a menu: Zilch |
| Ctrl+Alt+, | works |  | Back to a procedure, with the comments above it |
| Ctrl+Alt+. | works |  | Forward to a procedure, with the comments above it |

## Keys `default` uses: Ctrl+Shift with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+Shift+K | works |  | Delete the line |
| Ctrl+Shift+Z | works |  | Redo |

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
| Shift+Up | works |  | Up a line, staying in the same column; on the first line, to its start |
| Shift+Down | works |  | Down a line, staying in the same column; on the last line, to its end |
| Shift+Left | works |  | Back one character |
| Shift+Right | works |  | Forward one character |
| Shift+Home | works |  | The line's first character that isn't a space or tab, or its start if already there; in a line that wraps, from a later row, that row's start first |
| Shift+End | works |  | End of the line; in a line that wraps, the end of the cursor's row first |
| Shift+Page Up | works |  | Up a window's height |
| Shift+Page Down | works |  | Down a window's height |
| Shift+Backspace | works |  | Delete the previous character and enter insert mode |
| Shift+Enter | works |  | Insert mode, starting a new line |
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
| Alt+Left | works |  | Back a word |
| Alt+Right | works |  | Forward a word |
| Alt+Page Up | works |  | Previous page |
| Alt+Page Down | works |  | Next page |
| Alt+Delete | works |  | Delete the next word |
| Alt+Backspace | works |  | Delete the previous word |
| Alt+Enter | works |  | In the find box's replace field, replace every match, or every one in the selection |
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
| Ctrl+Alt+Left | works |  | In a file whose lines don't wrap, scroll every line a screen to the left, the cursor coming along if it would leave what's shown |
| Ctrl+Alt+Right | works |  | In a file whose lines don't wrap, scroll every line a screen to the right, no further than the longest line shown needs, the cursor coming along if it would leave what's shown |
| Ctrl+Alt+Enter | works |  | In the find box's replace field, replace every match, or every one in the selection |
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
| Ctrl+T | works |  |  |
| Ctrl+W | works |  |  |
| Ctrl+Space | works |  |  |
| Ctrl+^ | works |  |  |
| Ctrl+1 | sends nothing |  |  |
| Ctrl+2 | sends nothing |  |  |
| Ctrl+3 | sends nothing |  |  |
| Ctrl+4 | sends nothing |  |  |
| Ctrl+5 | sends nothing |  |  |
| Ctrl+6 | sends nothing |  |  |
| Ctrl+7 | sends nothing |  |  |
| Ctrl+8 | sends nothing |  |  |
| Ctrl+9 | sends nothing |  |  |
| Ctrl+0 | works |  |  |
| Ctrl+- | works |  |  |
| Ctrl+= | works |  |  |
| Ctrl+; | works |  |  |
| Ctrl+' | works |  |  |
| Ctrl+, | works |  |  |
| Ctrl+. | works |  |  |
| Ctrl+` | works |  |  |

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
| Alt+Shift+O | works |  |  |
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
| Alt+[ | works |  |  |
| Alt+\ | works |  |  |
| Alt+; | works |  |  |
| Alt+' | works |  |  |
| Alt+@ | works |  |  |
| Alt+$ | works |  |  |
| Alt+% | works |  |  |
| Alt+& | works |  |  |
| Alt+) | works |  |  |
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
| Ctrl+Alt+C | works |  |  |
| Ctrl+Alt+D | works |  |  |
| Ctrl+Alt+F | works |  |  |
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
| Ctrl+Alt+Y | works |  |  |
| Ctrl+Alt+1 | works |  |  |
| Ctrl+Alt+2 | works |  |  |
| Ctrl+Alt+3 | works |  |  |
| Ctrl+Alt+4 | works |  |  |
| Ctrl+Alt+5 | works |  |  |
| Ctrl+Alt+6 | works |  |  |
| Ctrl+Alt+7 | works |  |  |
| Ctrl+Alt+8 | works |  |  |
| Ctrl+Alt+9 | works |  |  |
| Ctrl+Alt+0 | works |  |  |
| Ctrl+Alt+- | works |  |  |
| Ctrl+Alt+= | works |  |  |
| Ctrl+Alt+] | works |  |  |
| Ctrl+Alt+\ | works |  |  |
| Ctrl+Alt+; | works |  |  |
| Ctrl+Alt+' | works |  |  |
| Ctrl+Alt+/ | works |  |  |
| Ctrl+Alt+` | works |  |  |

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
| Shift+Insert | sends nothing |  |  |
| Shift+Delete | works |  |  |
| Ctrl+Page Up | arrives as Page Up | PageUp |  |
| Ctrl+Page Down | arrives as Page Down | PageDown |  |
| Ctrl+Insert | sends nothing |  |  |
| Ctrl+Enter | works |  |  |
| Ctrl+Tab | sends nothing |  |  |
| Alt+Home | works |  |  |
| Alt+End | works |  |  |
| Alt+Insert | sends nothing |  |  |
| Ctrl+Shift+Page Up | works |  |  |
| Ctrl+Shift+Page Down | works |  |  |
| Ctrl+Shift+Insert | sends nothing |  |  |
| Ctrl+Shift+Delete | works |  |  |
| Ctrl+Shift+Backspace | works |  |  |
| Ctrl+Shift+Enter | works |  |  |
| Ctrl+Shift+Tab | sends nothing |  |  |
| Alt+Shift+Home | works |  |  |
| Alt+Shift+End | works |  |  |
| Alt+Shift+Page Up | works |  |  |
| Alt+Shift+Page Down | works |  |  |
| Alt+Shift+Insert | sends nothing |  |  |
| Alt+Shift+Delete | works |  |  |
| Alt+Shift+Backspace | works |  |  |
| Alt+Shift+Enter | works |  |  |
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

- asked for Shift+Space, after 4396 ms: Char(' ')
