# Zilch's key test

- System: linux aarch64
- Terminal: xterm
- Keys come by: control characters and escape sequences
- Brought up to date with the bindings since: the results are from the run on this terminal
- Bindings: default

Keys `default` uses: 114 work, of 127 tried (there are 127).
Other keys: 125 work, of 209 tried (there are 209).

Of the 13 keys it uses that don't work here, 8 have another that does what they do, wherever they do it (going through a menu doesn't count).

With no key that works here, 6 things:

- Exdent the line by 2, the cursor staying where it is in the text (Shift+Tab sends nothing)
- In the find box, go to the other field: what to find, or what replaces it (Shift+Tab sends nothing)
- In the find box's replace field, replace every match, or every one in the selection (Alt+Enter arrives as Enter)
- In the find box's replace field, replace every match, or every one in the selection (Ctrl+Alt+Enter arrives as Enter)
- So ^V won't put in an old copy (The terminal losing focus sends nothing)
- Look at once for files changed outside Zilch (The terminal gaining focus sends nothing)

These do what another key does instead, as they arrive as it: Ctrl+/ (as Ctrl+_), Ctrl+Shift+K (as Ctrl+K), Ctrl+Shift+Z (as Ctrl+Z), Shift+Backspace (as Backspace), Shift+Enter (as Enter), Ctrl+Backspace (as Backspace), Alt+Enter (as Enter), Ctrl+Alt+Enter (as Enter).

These it uses don't work here, and the keys that do what they do:

- Ctrl+/ arrives as Ctrl+_ (Make the line, or the selection's lines, comments; or if they all are, take that away): Ctrl+_ and Alt+/ work
- Alt+W sends nothing (In the find box, whether only whole words match): Alt+O works
- Ctrl+Shift+K arrives as Ctrl+K (Delete the line): Ctrl+D works
- Ctrl+Shift+Z arrives as Ctrl+Z (Redo): Ctrl+Y works
- Shift+Backspace arrives as Backspace (Delete the previous character and enter insert mode): Backspace works
- Shift+Enter arrives as Enter (Insert mode, starting a new line): Enter works
- Shift+Tab sends nothing (Exdent the line by 2, the cursor staying where it is in the text): no other key
- Ctrl+Backspace arrives as Backspace (Delete the previous word): Alt+Backspace and Ctrl+H work
- Alt+Enter arrives as Enter (In the find box's replace field, replace every match, or every one in the selection): no other key
- Ctrl+Alt+Enter arrives as Enter (In the find box's replace field, replace every match, or every one in the selection): no other key
- Shift+Space sends nothing (Insert mode, typing a space): Space works; Up a window's height: Page Up works
- The terminal losing focus sends nothing (So ^V won't put in an old copy): no other key
- The terminal gaining focus sends nothing (Look at once for files changed outside Zilch): no other key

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
| Alt+W | sends nothing |  | In the find box, whether only whole words match |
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
| Alt+- | works |  | Previous page |
| Alt+= | works |  | Save the current location |
| Alt+/ | works |  | Make the line, or the selection's lines, comments; or if they all are, take that away |
| Alt+` | works |  | Go to the Session log window, where your shell is running, or from there close it and go back; the shell keeps running |
| Alt+! | works |  | Write checkpoints |
| Alt+# | works |  | Go to a page by number; a new page starts as a copy of this one |
| Alt+^ | works |  | Go to the saved location |
| Alt+* | works |  | Go to the saved location and save the current one |
| Alt+( | works |  | Delete the next word |
| Alt++ | works |  | Next page |
| Alt+{ | works |  | To the bracket that opens what the cursor is in; again, the next one out |
| Alt+} | works |  | Just past the bracket that closes what the cursor is in; again, past the next one out |
| Alt+? | works |  | The help screen: every key and what it does |

## Keys `default` uses: Ctrl+Shift with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+Shift+K | arrives as Ctrl+K | Char('k') with Control | Delete the line |
| Ctrl+Shift+Z | arrives as Ctrl+Z | Char('z') with Control | Redo |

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
| Insert | works |  | Insert mode |
| Delete | works |  | Delete the next character and enter insert mode |
| Backspace | works |  | Delete the previous character and enter insert mode |
| Enter | works |  | Insert mode, starting a new line |
| Tab | works |  | Say which key goes to insert mode, to type |
| Shift+Up | works |  | Select: up a line, staying in the same column; on the first line, to its start |
| Shift+Down | works |  | Select: down a line, staying in the same column; on the last line, to its end |
| Shift+Left | works |  | Select: back one character |
| Shift+Right | works |  | Select: forward one character |
| Shift+Home | works |  | Select: the line's first character that isn't a space or tab, or its start if already there; in a line that wraps, from a later row, that row's start first |
| Shift+End | works |  | Select: end of the line; in a line that wraps, the end of the cursor's row first |
| Shift+Page Up | works |  | Select: up a window's height |
| Shift+Page Down | works |  | Select: down a window's height |
| Shift+Backspace | arrives as Backspace | Backspace | Delete the previous character and enter insert mode |
| Shift+Enter | arrives as Enter | Enter | Insert mode, starting a new line |
| Shift+Tab | sends nothing |  | Exdent the line by 2, the cursor staying where it is in the text |
| Ctrl+Up | works |  | Scroll the text down one line |
| Ctrl+Down | works |  | Scroll the text up one line |
| Ctrl+Left | works |  | Back a word |
| Ctrl+Right | works |  | Forward a word |
| Ctrl+Home | works |  | Top of the file |
| Ctrl+End | works |  | The very end of the file |
| Ctrl+Delete | works |  | Delete the next word |
| Ctrl+Backspace | arrives as Backspace | Backspace | Delete the previous word |
| Alt+Up | works |  | Move the line, or the selection's lines, above the line before |
| Alt+Down | works |  | Move the line, or the selection's lines, below the line after |
| Alt+Left | works |  | Back a word |
| Alt+Right | works |  | Forward a word |
| Alt+Page Up | works |  | Next page |
| Alt+Page Down | works |  | Previous page |
| Alt+Delete | works |  | Delete the next word |
| Alt+Backspace | works |  | Delete the previous word |
| Alt+Enter | arrives as Enter | Enter | In the find box's replace field, replace every match, or every one in the selection |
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
| Ctrl+Alt+Enter | arrives as Enter | Enter | In the find box's replace field, replace every match, or every one in the selection |
| Shift+Space | sends nothing |  | Insert mode, typing a space |

## Keys `default` uses: Function keys

| Key | | Terminal sent | Used for |
|---|---|---|---|
| F1 | works |  | The help screen: every key and what it does |
| F2 | works |  | Search back again for the last string, selecting the match, and back from then on; with lines selected, only in them, from their end |
| F3 | works |  | Search forward again for the last string, selecting the match, and forward from then on; with lines selected, only in them, from their start |
| F4 | works |  | Run the remembered keys, macro 0 |

## Keys `default` uses: The terminal's focus

| Key | | Terminal sent | Used for |
|---|---|---|---|
| The terminal losing focus | sends nothing |  | So ^V won't put in an old copy |
| The terminal gaining focus | sends nothing |  | Look at once for files changed outside Zilch |

## Other keys: Ctrl with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+B | works |  |  |
| Ctrl+E | works |  |  |
| Ctrl+N | works |  |  |
| Ctrl+T | works |  |  |
| Ctrl+W | works |  |  |
| Ctrl+Space | sends nothing |  |  |
| Ctrl+] | works |  |  |
| Ctrl+^ | works |  |  |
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
| Ctrl+; | arrives as ; | Char(';') |  |
| Ctrl+' | arrives as ' | Char('\'') |  |
| Ctrl+, | arrives as , | Char(',') |  |
| Ctrl+. | arrives as . | Char('.') |  |
| Ctrl+` | arrives as Ctrl+Space | Char(' ') with Control |  |

## Other keys: Alt with a letter

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+A | works |  |  |
| Alt+D | sends nothing |  |  |
| Alt+G | works |  |  |
| Alt+I | sends nothing |  |  |
| Alt+J | works |  |  |
| Alt+K | sends nothing |  |  |
| Alt+S | sends nothing |  |  |
| Alt+T | sends nothing |  |  |
| Alt+U | works |  |  |
| Alt+V | sends nothing |  |  |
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
| Alt+Shift+I | works |  |  |
| Alt+Shift+J | works |  |  |
| Alt+Shift+K | works |  |  |
| Alt+Shift+L | works |  |  |
| Alt+Shift+O | sends nothing |  |  |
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
| Alt+[ | arrives as \ | Char('\\') |  |
| Alt+] | works |  |  |
| Alt+\ | works |  |  |
| Alt+; | works |  |  |
| Alt+' | works |  |  |
| Alt+, | works |  |  |
| Alt+. | sends nothing |  |  |
| Alt+@ | works |  |  |
| Alt+$ | works |  |  |
| Alt+% | works |  |  |
| Alt+& | works |  |  |
| Alt+) | works |  |  |
| Alt+_ | works |  |  |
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
| Ctrl+Alt+Z | works |  |  |
| Ctrl+Alt+1 | arrives as Alt+1 | Char('1') with Alt |  |
| Ctrl+Alt+2 | arrives as Ctrl+Alt+@ | Char(' ') with Control+Alt |  |
| Ctrl+Alt+3 | sends nothing |  |  |
| Ctrl+Alt+4 | arrives as Ctrl+Alt+\ | Char('4') with Control+Alt |  |
| Ctrl+Alt+5 | arrives as Ctrl+Alt+] | Char('5') with Control+Alt |  |
| Ctrl+Alt+6 | arrives as Ctrl+Alt+^ | Char('6') with Control+Alt |  |
| Ctrl+Alt+7 | arrives as Ctrl+Alt+_ | Char('7') with Control+Alt |  |
| Ctrl+Alt+8 | arrives as Alt+Backspace | Backspace with Alt |  |
| Ctrl+Alt+9 | arrives as Alt+9 | Char('9') with Alt |  |
| Ctrl+Alt+0 | arrives as Alt+0 | Char('0') with Alt |  |
| Ctrl+Alt+- | arrives as Alt+- | Char('-') with Alt |  |
| Ctrl+Alt+= | arrives as Alt+= | Char('=') with Alt |  |
| Ctrl+Alt+] | works |  |  |
| Ctrl+Alt+\ | works |  |  |
| Ctrl+Alt+; | arrives as Alt+; | Char(';') with Alt |  |
| Ctrl+Alt+' | arrives as Alt+' | Char('\'') with Alt |  |
| Ctrl+Alt+, | arrives as Alt+, | Char(',') with Alt |  |
| Ctrl+Alt+. | arrives as Alt+. | Char('.') with Alt |  |
| Ctrl+Alt+/ | arrives as Ctrl+Alt+_ | Char('7') with Control+Alt |  |
| Ctrl+Alt+` | arrives as Ctrl+Alt+@ | Char(' ') with Control+Alt |  |

## Other keys: Ctrl+Shift with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+Shift+A | arrives as Ctrl+A | Char('a') with Control |  |
| Ctrl+Shift+B | arrives as Ctrl+B | Char('b') with Control |  |
| Ctrl+Shift+C | sends nothing |  |  |
| Ctrl+Shift+D | arrives as Ctrl+Space | Char(' ') with Control |  |
| Ctrl+Shift+E | arrives as Ctrl+E | Char('e') with Control |  |
| Ctrl+Shift+F | arrives as Ctrl+F | Char('f') with Control |  |
| Ctrl+Shift+G | arrives as Ctrl+G | Char('g') with Control |  |
| Ctrl+Shift+H | arrives as Ctrl+H | Char('h') with Control |  |
| Ctrl+Shift+I | sends nothing |  |  |
| Ctrl+Shift+J | arrives as Ctrl+J | Char('j') with Control |  |
| Ctrl+Shift+L | arrives as Ctrl+L | Char('l') with Control |  |
| Ctrl+Shift+M | arrives as Enter | Enter |  |
| Ctrl+Shift+N | sends nothing |  |  |
| Ctrl+Shift+O | arrives as Ctrl+O | Char('o') with Control |  |
| Ctrl+Shift+P | arrives as Ctrl+P | Char('p') with Control |  |
| Ctrl+Shift+Q | arrives as Ctrl+Q | Char('q') with Control |  |
| Ctrl+Shift+R | arrives as Ctrl+R | Char('r') with Control |  |
| Ctrl+Shift+S | arrives as Ctrl+S | Char('s') with Control |  |
| Ctrl+Shift+T | sends nothing |  |  |
| Ctrl+Shift+U | sends nothing |  |  |
| Ctrl+Shift+V | sends nothing |  |  |
| Ctrl+Shift+W | sends nothing |  |  |
| Ctrl+Shift+X | sends nothing |  |  |
| Ctrl+Shift+Y | arrives as Ctrl+Y | Char('y') with Control |  |

## Other keys: Arrows, Home, End and the like

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+Space | sends nothing |  |  |
| Shift+Insert | works |  |  |
| Shift+Delete | works |  |  |
| Ctrl+Page Up | works |  |  |
| Ctrl+Page Down | works |  |  |
| Ctrl+Insert | works |  |  |
| Ctrl+Enter | arrives as Enter | Enter |  |
| Ctrl+Tab | arrives as Ctrl+Space | Char(' ') with Control |  |
| Alt+Home | works |  |  |
| Alt+End | works |  |  |
| Alt+Insert | works |  |  |
| Ctrl+Shift+Up | sends nothing |  |  |
| Ctrl+Shift+Down | sends nothing |  |  |
| Ctrl+Shift+Page Up | works |  |  |
| Ctrl+Shift+Page Down | works |  |  |
| Ctrl+Shift+Insert | works |  |  |
| Ctrl+Shift+Delete | works |  |  |
| Ctrl+Shift+Backspace | arrives as Backspace | Backspace |  |
| Ctrl+Shift+Enter | arrives as Enter | Enter |  |
| Ctrl+Shift+Tab | arrives as Ctrl+Space | Char(' ') with Control |  |
| Alt+Shift+Home | works |  |  |
| Alt+Shift+End | works |  |  |
| Alt+Shift+Page Up | works |  |  |
| Alt+Shift+Page Down | works |  |  |
| Alt+Shift+Insert | works |  |  |
| Alt+Shift+Delete | works |  |  |
| Alt+Shift+Backspace | arrives as Alt+Backspace | Backspace with Alt |  |
| Alt+Shift+Enter | arrives as Enter | Enter |  |
| Ctrl+Alt+Up | works |  |  |
| Ctrl+Alt+Down | works |  |  |
| Ctrl+Alt+Home | works |  |  |
| Ctrl+Alt+End | works |  |  |
| Ctrl+Alt+Page Up | works |  |  |
| Ctrl+Alt+Page Down | works |  |  |
| Ctrl+Alt+Insert | works |  |  |

## Other keys: Function keys

| Key | | Terminal sent | Used for |
|---|---|---|---|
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
| Shift+F3 | sends nothing |  |  |
| Shift+F4 | works |  |  |
| Shift+F5 | works |  |  |
| Shift+F6 | works |  |  |
| Shift+F7 | works |  |  |
| Shift+F8 | works |  |  |
| Shift+F9 | works |  |  |
| Shift+F10 | works |  |  |
| Shift+F11 | sends nothing |  |  |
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
| Ctrl+F11 | sends nothing |  |  |
| Ctrl+F12 | works |  |  |
