# Zilch's key test

- System: macos x86_64
- Terminal: Apple_Terminal, 433, xterm-256color
- Keys come by: control characters and escape sequences
- Brought up to date with the bindings since: the results are from the run on this terminal
- Bindings: default

Keys `default` uses: 83 work, of 124 tried (there are 127).
Other keys: 89 work, of 172 tried (there are 209).

Not tried here, as they weren't used then: Shift+Space, The terminal losing focus, The terminal gaining focus.

Of the 41 keys it uses that don't work here, 19 have another that does what they do, wherever they do it (going through a menu doesn't count).

With no key that works here, 22 things:

- The line's first character that isn't a space or tab, or its start if already there; in a line that wraps, from a later row, that row's start first (Home sends nothing)
- End of the line; in a line that wraps, the end of the cursor's row first (End sends nothing)
- Up a window's height (Page Up sends nothing)
- Down a window's height (Page Down sends nothing, in control, insert mode)
- Select: up a line, staying in the same column; on the first line, to its start (Shift+Up arrives as Up)
- Select: down a line, staying in the same column; on the last line, to its end (Shift+Down arrives as Down)
- Select: the line's first character that isn't a space or tab, or its start if already there; in a line that wraps, from a later row, that row's start first (Shift+Home arrives as Home)
- Select: end of the line; in a line that wraps, the end of the cursor's row first (Shift+End arrives as End)
- Select: up a window's height (Shift+Page Up arrives as Page Up)
- Select: down a window's height (Shift+Page Down arrives as Page Down)
- Scroll the text down one line (Ctrl+Up sends nothing)
- Scroll the text up one line (Ctrl+Down sends nothing)
- Move the line, or the selection's lines, above the line before (Alt+Up arrives as Esc then Up)
- Move the line, or the selection's lines, below the line after (Alt+Down arrives as Esc then Down)
- Select: back a word (Ctrl+Shift+Left arrives as Left)
- Select: forward a word (Ctrl+Shift+Right arrives as Right)
- Move the line, or the selection's lines, above the line before (Alt+Shift+Up arrives as Esc then Up)
- Move the line, or the selection's lines, below the line after (Alt+Shift+Down arrives as Esc then Down)
- Select: back a word (Alt+Shift+Left arrives as Esc then Left)
- Select: forward a word (Alt+Shift+Right arrives as Esc then Right)
- In a file whose lines don't wrap, scroll every line a screen to the left, the cursor coming along if it would leave what's shown (Ctrl+Alt+Left arrives as Esc then Left)
- In a file whose lines don't wrap, scroll every line a screen to the right, no further than the longest line shown needs, the cursor coming along if it would leave what's shown (Ctrl+Alt+Right arrives as Esc then Right)

These do what another key does instead, as they arrive as it: Shift+Up (as Up), Shift+Down (as Down), Shift+Home (as Home), Shift+End (as End), Shift+Page Up (as Page Up), Shift+Page Down (as Page Down), Shift+Backspace (as Backspace), Shift+Enter (as Enter), Ctrl+Backspace (as Backspace), Alt+Up (as Esc then Up), Alt+Down (as Esc then Down), Alt+Left (as Alt+B), Alt+Right (as Alt+F), Alt+Delete (as Alt+(), Ctrl+Shift+Left (as Left), Ctrl+Shift+Right (as Right), Ctrl+Shift+Home (as Home), Ctrl+Shift+End (as End), Alt+Shift+Up (as Esc then Up), Alt+Shift+Down (as Esc then Down), Alt+Shift+Left (as Esc then Left), Alt+Shift+Right (as Esc then Right), Ctrl+Alt+Left (as Esc then Left), Ctrl+Alt+Right (as Esc then Right), Ctrl+Alt+Enter (as Alt+Enter).

These it uses don't work here, and the keys that do what they do:

- Ctrl+/ sends nothing (Make the line, or the selection's lines, comments; or if they all are, take that away): Ctrl+_ and Alt+/ work
- Ctrl+Shift+K sends nothing (Delete the line): Ctrl+D works
- Ctrl+Shift+Z sends nothing (Redo): Ctrl+Y works
- Home sends nothing (The line's first character that isn't a space or tab, or its start if already there; in a line that wraps, from a later row, that row's start first): no other key
- End sends nothing (End of the line; in a line that wraps, the end of the cursor's row first): no other key
- Page Up sends nothing (Up a window's height): no other key (Shift+Space not tried)
- Page Down sends nothing (Down a window's height): Space works, but no key in control, insert mode
- Insert sends nothing (Insert mode): ` works
- Shift+Up arrives as Up (Select: up a line, staying in the same column; on the first line, to its start): no other key
- Shift+Down arrives as Down (Select: down a line, staying in the same column; on the last line, to its end): no other key
- Shift+Home arrives as Home (Select: the line's first character that isn't a space or tab, or its start if already there; in a line that wraps, from a later row, that row's start first): no other key
- Shift+End arrives as End (Select: end of the line; in a line that wraps, the end of the cursor's row first): no other key
- Shift+Page Up arrives as Page Up (Select: up a window's height): no other key
- Shift+Page Down arrives as Page Down (Select: down a window's height): no other key
- Shift+Backspace arrives as Backspace (Delete the previous character and enter insert mode): Backspace works
- Shift+Enter arrives as Enter (Insert mode, starting a new line): Enter works
- Ctrl+Up sends nothing (Scroll the text down one line): no other key
- Ctrl+Down sends nothing (Scroll the text up one line): no other key
- Ctrl+Left sends nothing (Back a word): Alt+B works
- Ctrl+Right sends nothing (Forward a word): Alt+F works
- Ctrl+Home sends nothing (Top of the file): Alt+H works
- Ctrl+End sends nothing (The very end of the file): Alt+E works
- Ctrl+Backspace arrives as Backspace (Delete the previous word): Alt+Backspace and Ctrl+H work
- Alt+Up arrives as Esc then Up (Move the line, or the selection's lines, above the line before): no other key
- Alt+Down arrives as Esc then Down (Move the line, or the selection's lines, below the line after): no other key
- Alt+Left arrives as Alt+B (Back a word): Alt+B works
- Alt+Right arrives as Alt+F (Forward a word): Alt+F works
- Alt+Page Up sends nothing (Next page): + and Alt++ work
- Alt+Page Down sends nothing (Previous page): - and Alt+- work
- Alt+Delete arrives as Alt+( (Delete the next word): Ctrl+Delete and Alt+( work
- Ctrl+Shift+Left arrives as Left (Select: back a word): no other key
- Ctrl+Shift+Right arrives as Right (Select: forward a word): no other key
- Ctrl+Shift+Home arrives as Home (Select: top of the file): Alt+Shift+H works
- Ctrl+Shift+End arrives as End (Select: the very end of the file): Alt+Shift+E works
- Alt+Shift+Up arrives as Esc then Up (Move the line, or the selection's lines, above the line before): no other key
- Alt+Shift+Down arrives as Esc then Down (Move the line, or the selection's lines, below the line after): no other key
- Alt+Shift+Left arrives as Esc then Left (Select: back a word): no other key
- Alt+Shift+Right arrives as Esc then Right (Select: forward a word): no other key
- Ctrl+Alt+Left arrives as Esc then Left (In a file whose lines don't wrap, scroll every line a screen to the left, the cursor coming along if it would leave what's shown): no other key
- Ctrl+Alt+Right arrives as Esc then Right (In a file whose lines don't wrap, scroll every line a screen to the right, no further than the longest line shown needs, the cursor coming along if it would leave what's shown): no other key
- Ctrl+Alt+Enter arrives as Alt+Enter (In the find box's replace field, replace every match, or every one in the selection): Alt+Enter works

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
| Ctrl+/ | sends nothing |  | Make the line, or the selection's lines, comments; or if they all are, take that away |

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
| Ctrl+Shift+K | sends nothing |  | Delete the line |
| Ctrl+Shift+Z | sends nothing |  | Redo |

## Keys `default` uses: Arrows, Home, End and the like

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Up | works |  | Up a line, staying in the same column; on the first line, to its start |
| Down | works |  | Down a line, staying in the same column; on the last line, to its end |
| Left | works |  | Back one character |
| Right | works |  | Forward one character |
| Home | sends nothing |  | The line's first character that isn't a space or tab, or its start if already there; in a line that wraps, from a later row, that row's start first |
| End | sends nothing |  | End of the line; in a line that wraps, the end of the cursor's row first |
| Page Up | sends nothing |  | Up a window's height |
| Page Down | sends nothing |  | Down a window's height |
| Insert | sends nothing |  | Insert mode |
| Delete | works |  | Delete the next character and enter insert mode |
| Backspace | works |  | Delete the previous character and enter insert mode |
| Enter | works |  | Insert mode, starting a new line |
| Tab | works |  | Say which key goes to insert mode, to type |
| Shift+Up | arrives as Up | Up | Select: up a line, staying in the same column; on the first line, to its start |
| Shift+Down | arrives as Down | Down | Select: down a line, staying in the same column; on the last line, to its end |
| Shift+Left | works |  | Select: back one character |
| Shift+Right | works |  | Select: forward one character |
| Shift+Home | arrives as Home | Home | Select: the line's first character that isn't a space or tab, or its start if already there; in a line that wraps, from a later row, that row's start first |
| Shift+End | arrives as End | End | Select: end of the line; in a line that wraps, the end of the cursor's row first |
| Shift+Page Up | arrives as Page Up | PageUp | Select: up a window's height |
| Shift+Page Down | arrives as Page Down | PageDown | Select: down a window's height |
| Shift+Backspace | arrives as Backspace | Backspace | Delete the previous character and enter insert mode |
| Shift+Enter | arrives as Enter | Enter | Insert mode, starting a new line |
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
| Alt+Left | arrives as Alt+B | Char('b') with Option | Back a word |
| Alt+Right | arrives as Alt+F | Char('f') with Option | Forward a word |
| Alt+Page Up | sends nothing |  | Next page |
| Alt+Page Down | sends nothing |  | Previous page |
| Alt+Delete | arrives as Alt+( | Char('(') with Option | Delete the next word |
| Alt+Backspace | works |  | Delete the previous word |
| Alt+Enter | works |  | In the find box's replace field, replace every match, or every one in the selection |
| Ctrl+Shift+Left | arrives as Left | Left | Select: back a word |
| Ctrl+Shift+Right | arrives as Right | Right | Select: forward a word |
| Ctrl+Shift+Home | arrives as Home | Home | Select: top of the file |
| Ctrl+Shift+End | arrives as End | End | Select: the very end of the file |
| Alt+Shift+Up | arrives as Esc then Up | Esc, Up | Move the line, or the selection's lines, above the line before |
| Alt+Shift+Down | arrives as Esc then Down | Esc, Down | Move the line, or the selection's lines, below the line after |
| Alt+Shift+Left | arrives as Esc then Left | Esc, Left | Select: back a word |
| Alt+Shift+Right | arrives as Esc then Right | Esc, Right | Select: forward a word |
| Ctrl+Alt+Left | arrives as Esc then Left | Esc, Left | In a file whose lines don't wrap, scroll every line a screen to the left, the cursor coming along if it would leave what's shown |
| Ctrl+Alt+Right | arrives as Esc then Right | Esc, Right | In a file whose lines don't wrap, scroll every line a screen to the right, no further than the longest line shown needs, the cursor coming along if it would leave what's shown |
| Ctrl+Alt+Enter | arrives as Alt+Enter | Enter with Option | In the find box's replace field, replace every match, or every one in the selection |

## Keys `default` uses: Function keys

| Key | | Terminal sent | Used for |
|---|---|---|---|
| F1 | works |  | The help screen: every key and what it does |
| F2 | works |  | Search back again for the last string, selecting the match, and back from then on; with lines selected, only in them, from their end |
| F3 | works |  | Search forward again for the last string, selecting the match, and forward from then on; with lines selected, only in them, from their start |
| F4 | works |  | Run the remembered keys, macro 0 |

## Other keys: Ctrl with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+B | works |  |  |
| Ctrl+E | works |  |  |
| Ctrl+N | works |  |  |
| Ctrl+T | works |  |  |
| Ctrl+W | works |  |  |
| Ctrl+Space | works |  |  |
| Ctrl+] | works |  |  |
| Ctrl+^ | works |  |  |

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
| Alt+[ | sends nothing |  |  |
| Alt+] | works |  |  |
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
| Shift+Insert | sends nothing |  |  |
| Shift+Delete | works |  |  |
| Ctrl+Page Up | sends nothing |  |  |
| Ctrl+Page Down | sends nothing |  |  |
| Ctrl+Insert | sends nothing |  |  |
| Ctrl+Enter | arrives as Enter | Enter |  |
| Ctrl+Tab | arrives as Tab | Tab |  |
| Alt+Home | sends nothing |  |  |
| Alt+End | sends nothing |  |  |
| Alt+Insert | sends nothing |  |  |
| Ctrl+Shift+Up | arrives as Up | Up |  |
| Ctrl+Shift+Down | arrives as Down | Down |  |
| Ctrl+Shift+Page Up | arrives as Page Up | PageUp |  |
| Ctrl+Shift+Page Down | arrives as Page Down | PageDown |  |
| Ctrl+Shift+Insert | sends nothing |  |  |
| Ctrl+Shift+Delete | sends nothing |  |  |
| Ctrl+Shift+Backspace | arrives as Backspace | Backspace |  |
| Ctrl+Shift+Enter | arrives as Enter | Enter |  |
| Ctrl+Shift+Tab | arrives as Shift+Tab | BackTab with Shift |  |
| Alt+Shift+Home | arrives as Ctrl+Alt+A | Char('a') with Control+Option |  |
| Alt+Shift+End | arrives as Ctrl+Alt+D | Char('d') with Control+Option |  |
| Alt+Shift+Page Up | arrives as Ctrl+Alt+K | Char('k') with Control+Option |  |
| Alt+Shift+Page Down | arrives as Ctrl+Alt+L | Char('l') with Control+Option |  |
| Alt+Shift+Insert | sends nothing |  |  |
| Alt+Shift+Delete | arrives as Alt+Backspace | Backspace with Option |  |
| Alt+Shift+Backspace | arrives as Ctrl+Alt+H | Char('h') with Control+Option |  |
| Alt+Shift+Enter | arrives as Alt+Enter | Enter with Option |  |
| Ctrl+Alt+Up | arrives as Esc then Up | Esc, Up |  |
| Ctrl+Alt+Down | arrives as Esc then Down | Esc, Down |  |
| Ctrl+Alt+Home | sends nothing |  |  |
| Ctrl+Alt+End | sends nothing |  |  |
| Ctrl+Alt+Page Up | sends nothing |  |  |
| Ctrl+Alt+Page Down | sends nothing |  |  |
| Ctrl+Alt+Insert | sends nothing |  |  |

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

## Keys no longer asked for

| Key | | Terminal sent | Used for then |
|---|---|---|---|
| Ctrl+Shift+2 | arrives as Ctrl+Space | Char(' ') with Control | In a keyboard macro: you type the answer |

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
- asked for Ctrl+Enter, after 4288 ms: Enter
- asked for Ctrl+Tab, after 3785 ms: Tab
- asked for Alt+Left, after 4582 ms: Char('b') with Option
- asked for Alt+Right, after 3807 ms: Char('f') with Option
- asked for Alt+Home, after 17059 ms: Char(' ')
- asked for Alt+End, after 1416 ms: Char(' ')
- asked for Alt+Page Up, after 6167 ms: Char(' ')
- asked for Alt+Page Down, after 1209 ms: Char(' ')
- asked for Alt+Insert, after 1934 ms: Char(' ')
- asked for Alt+Enter, after 3294 ms: Enter with Option
- asked for Ctrl+Shift+Page Up, after 8005 ms: PageUp
- asked for Ctrl+Shift+Page Down, after 1815 ms: PageDown
- asked for Ctrl+Shift+Insert, after 1992 ms: Char(' ')
- asked for Ctrl+Shift+Delete, after 10242 ms: Char(' ')
- asked for Ctrl+Shift+Backspace, after 2400 ms: Backspace
- asked for Ctrl+Shift+Enter, after 4047 ms: Enter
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
- asked for Alt+Shift+Enter, after 6775 ms: Enter with Option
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
- asked for Ctrl+Alt+Enter, after 5286 ms: Enter with Option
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
