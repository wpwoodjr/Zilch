# Zilch's key test

- System: macos x86_64
- Terminal: Apple_Terminal, 433, xterm-256color
- Keys come by: control characters and escape sequences
- Bindings: new

Keys `new` uses: 41 work, of 101 tried (there are 101).
Other keys: 16 work, of 196 tried (there are 196).

These it uses don't work here:

- Ctrl+/ sends nothing (Make the line, or the selection's lines, comments; or if they all are, take that away)
- Alt+C arrives as ç (Then a key: that key with Alt)
- Alt+R arrives as ® (Redraw the screen)
- Alt+X arrives as ≈ (Macros, shell, calculator and more)
- Alt+Z arrives as Ω (Windows, buffers, files)
- Alt+1 arrives as ¡ (A repeat count for the next command)
- Alt+2 arrives as ™ (A repeat count for the next command)
- Alt+3 arrives as £ (A repeat count for the next command)
- Alt+4 arrives as ¢ (A repeat count for the next command)
- Alt+5 arrives as ∞ (A repeat count for the next command)
- Alt+6 arrives as § (A repeat count for the next command)
- Alt+7 arrives as ¶ (A repeat count for the next command)
- Alt+8 arrives as • (A repeat count for the next command)
- Alt+9 arrives as ª (A repeat count for the next command)
- Alt+0 arrives as º (A repeat count for the next command)
- Alt+- arrives as – (Previous page)
- Alt+= arrives as ≠ (Save the current location)
- Alt+\ arrives as « (Search backward, selecting the match)
- Alt+/ arrives as ÷ (Make the line, or the selection's lines, comments; or if they all are, take that away)
- Alt+! arrives as ⁄ (Write checkpoints)
- Alt+# arrives as ‹ (Go to a page by number; a new page starts as a copy of this one)
- Alt+$ arrives as › (A shell, until you type exit)
- Alt+% arrives as ﬁ (Show buffer information)
- Alt+^ arrives as ﬂ (Go to the saved location)
- Alt+* arrives as ° (Go to the saved location and save the current one)
- Alt++ arrives as ± (Next page)
- Alt+< arrives as ¯ (Back to a procedure, with the comments above it)
- Alt+> arrives as ˘ (Forward to a procedure, with the comments above it)
- Alt+? arrives as ¿ (The help screen: every key and what it does)
- Ctrl+Alt+C arrives as Ctrl+C (Then a key: that key with Ctrl)
- Ctrl+Shift+K sends nothing (Delete the line)
- Ctrl+Shift+Z sends nothing (Redo)
- Ctrl+Shift+2 arrives as Ctrl+Space (In a keyboard macro: you type the answer)
- Shift+Up arrives as Up (Up a line, staying in the same column; on the first line, to its start)
- Shift+Down arrives as Down (Down a line, staying in the same column; on the last line, to its end)
- Shift+Home sends nothing (The line's first character that isn't a space or tab, or its start if already there)
- Shift+End sends nothing (End of the line)
- Shift+Page Up sends nothing (Up a window's height)
- Shift+Page Down sends nothing (Down a window's height)
- Shift+Backspace arrives as Backspace (Delete the previous character)
- Shift+Return arrives as Return (End the line and start a new one with the same indentation)
- Ctrl+Up sends nothing (Scroll the text down one line)
- Ctrl+Down sends nothing (Scroll the text up one line)
- Ctrl+Left sends nothing (Back a word)
- Ctrl+Right sends nothing (Forward a word)
- Ctrl+Home arrives as Home (Top of the file)
- Ctrl+End arrives as End (The very end of the file)
- Ctrl+Backspace arrives as Backspace (Delete the previous word)
- Alt+Up arrives as Up (Move the line, or the selection's lines, above the line before)
- Alt+Down arrives as Down (Move the line, or the selection's lines, below the line after)
- Alt+Delete sends nothing (Delete the next word)
- Alt+Backspace arrives as Backspace (Delete the previous word)
- Ctrl+Shift+Up arrives as Up (Back to a procedure, with the comments above it)
- Ctrl+Shift+Down arrives as Down (Forward to a procedure, with the comments above it)
- Ctrl+Shift+Left arrives as Left (Back a word)
- Ctrl+Shift+Right arrives as Right (Forward a word)
- Ctrl+Shift+Home sends nothing (Top of the file)
- Ctrl+Shift+End sends nothing (The very end of the file)
- Alt+Shift+Up arrives as Up (Move the line, or the selection's lines, above the line before)
- Alt+Shift+Down arrives as Down (Move the line, or the selection's lines, below the line after)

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
| Alt+C | arrives as ç | Char('ç') | Then a key: that key with Alt |
| Alt+R | arrives as ® | Char('®') | Redraw the screen |
| Alt+X | arrives as ≈ | Char('≈') | Macros, shell, calculator and more |
| Alt+Z | arrives as Ω | Char('Ω') with Shift | Windows, buffers, files |

## Keys `new` uses: Alt with a digit or symbol

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+1 | arrives as ¡ | Char('¡') | A repeat count for the next command |
| Alt+2 | arrives as ™ | Char('™') | A repeat count for the next command |
| Alt+3 | arrives as £ | Char('£') | A repeat count for the next command |
| Alt+4 | arrives as ¢ | Char('¢') | A repeat count for the next command |
| Alt+5 | arrives as ∞ | Char('∞') | A repeat count for the next command |
| Alt+6 | arrives as § | Char('§') | A repeat count for the next command |
| Alt+7 | arrives as ¶ | Char('¶') | A repeat count for the next command |
| Alt+8 | arrives as • | Char('•') | A repeat count for the next command |
| Alt+9 | arrives as ª | Char('ª') | A repeat count for the next command |
| Alt+0 | arrives as º | Char('º') | A repeat count for the next command |
| Alt+- | arrives as – | Char('–') | Previous page |
| Alt+= | arrives as ≠ | Char('≠') | Save the current location |
| Alt+\ | arrives as « | Char('«') | Search backward, selecting the match |
| Alt+/ | arrives as ÷ | Char('÷') | Make the line, or the selection's lines, comments; or if they all are, take that away |
| Alt+! | arrives as ⁄ | Char('⁄') | Write checkpoints |
| Alt+# | arrives as ‹ | Char('‹') | Go to a page by number; a new page starts as a copy of this one |
| Alt+$ | arrives as › | Char('›') | A shell, until you type exit |
| Alt+% | arrives as ﬁ | Char('ﬁ') | Show buffer information |
| Alt+^ | arrives as ﬂ | Char('ﬂ') | Go to the saved location |
| Alt+* | arrives as ° | Char('°') | Go to the saved location and save the current one |
| Alt++ | arrives as ± | Char('±') | Next page |
| Alt+< | arrives as ¯ | Char('¯') | Back to a procedure, with the comments above it |
| Alt+> | arrives as ˘ | Char('˘') | Forward to a procedure, with the comments above it |
| Alt+? | arrives as ¿ | Char('¿') | The help screen: every key and what it does |

## Keys `new` uses: Ctrl+Alt with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+Alt+C | arrives as Ctrl+C | Char('c') with Control | Then a key: that key with Ctrl |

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
| Shift+Up | arrives as Up | Up | Up a line, staying in the same column; on the first line, to its start |
| Shift+Down | arrives as Down | Down | Down a line, staying in the same column; on the last line, to its end |
| Shift+Left | works |  | Back one character |
| Shift+Right | works |  | Forward one character |
| Shift+Home | sends nothing |  | The line's first character that isn't a space or tab, or its start if already there |
| Shift+End | sends nothing |  | End of the line |
| Shift+Page Up | sends nothing |  | Up a window's height |
| Shift+Page Down | sends nothing |  | Down a window's height |
| Shift+Backspace | arrives as Backspace | Backspace | Delete the previous character |
| Shift+Return | arrives as Return | Enter | End the line and start a new one with the same indentation |
| Shift+Tab | works |  | Exdent the line by 2, the cursor staying where it is in the text |
| Ctrl+Up | sends nothing |  | Scroll the text down one line |
| Ctrl+Down | sends nothing |  | Scroll the text up one line |
| Ctrl+Left | sends nothing |  | Back a word |
| Ctrl+Right | sends nothing |  | Forward a word |
| Ctrl+Home | arrives as Home | Home | Top of the file |
| Ctrl+End | arrives as End | End | The very end of the file |
| Ctrl+Delete | works |  | Delete the next word |
| Ctrl+Backspace | arrives as Backspace | Backspace | Delete the previous word |
| Alt+Up | arrives as Up | Up | Move the line, or the selection's lines, above the line before |
| Alt+Down | arrives as Down | Down | Move the line, or the selection's lines, below the line after |
| Alt+Delete | sends nothing |  | Delete the next word |
| Alt+Backspace | arrives as Backspace | Backspace | Delete the previous word |
| Ctrl+Shift+Up | arrives as Up | Up | Back to a procedure, with the comments above it |
| Ctrl+Shift+Down | arrives as Down | Down | Forward to a procedure, with the comments above it |
| Ctrl+Shift+Left | arrives as Left | Left | Back a word |
| Ctrl+Shift+Right | arrives as Right | Right | Forward a word |
| Ctrl+Shift+Home | sends nothing |  | Top of the file |
| Ctrl+Shift+End | sends nothing |  | The very end of the file |
| Alt+Shift+Up | arrives as Up | Up | Move the line, or the selection's lines, above the line before |
| Alt+Shift+Down | arrives as Down | Down | Move the line, or the selection's lines, below the line after |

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
| Alt+A | arrives as å | Char('å') |  |
| Alt+B | arrives as ∫ | Char('∫') |  |
| Alt+D | arrives as ∂ | Char('∂') |  |
| Alt+E | arrives as ´ | Char('´') |  |
| Alt+F | arrives as ´ then ƒ | Char('´'), Char('ƒ') |  |
| Alt+G | arrives as © | Char('©') |  |
| Alt+H | arrives as ˙ | Char('˙') |  |
| Alt+I | arrives as ˆ | Char('ˆ') |  |
| Alt+J | arrives as ∆ | Char('∆') |  |
| Alt+K | arrives as ˚ | Char('˚') |  |
| Alt+L | arrives as ¬ | Char('¬') |  |
| Alt+M | arrives as µ | Char('µ') |  |
| Alt+N | arrives as ˜ | Char('˜') |  |
| Alt+O | arrives as ø | Char('ø') |  |
| Alt+P | arrives as π | Char('π') |  |
| Alt+Q | arrives as œ | Char('œ') |  |
| Alt+S | arrives as ß | Char('ß') |  |
| Alt+T | arrives as † | Char('†') |  |
| Alt+U | sends nothing |  |  |
| Alt+V | arrives as √ | Char('√') |  |
| Alt+W | arrives as ∑ | Char('∑') |  |
| Alt+Y | arrives as \ | Char('\\') |  |

## Other keys: Alt+Shift with a letter

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+Shift+A | arrives as Å | Char('Å') with Shift |  |
| Alt+Shift+B | arrives as ı | Char('ı') |  |
| Alt+Shift+C | arrives as Ç | Char('Ç') with Shift |  |
| Alt+Shift+D | arrives as Î | Char('Î') with Shift |  |
| Alt+Shift+E | arrives as ´ | Char('´') |  |
| Alt+Shift+F | arrives as Ï | Char('Ï') with Shift |  |
| Alt+Shift+G | arrives as ˝ | Char('˝') |  |
| Alt+Shift+H | arrives as Ó | Char('Ó') with Shift |  |
| Alt+Shift+I | arrives as ˆ | Char('ˆ') |  |
| Alt+Shift+J | arrives as Ô | Char('Ô') with Shift |  |
| Alt+Shift+K | arrives as  | Char('\u{f8ff}') |  |
| Alt+Shift+L | arrives as Ò | Char('Ò') with Shift |  |
| Alt+Shift+M | arrives as Â | Char('Â') with Shift |  |
| Alt+Shift+N | arrives as ˜ | Char('˜') |  |
| Alt+Shift+O | arrives as Ø | Char('Ø') with Shift |  |
| Alt+Shift+P | arrives as ∏ | Char('∏') |  |
| Alt+Shift+Q | arrives as Œ | Char('Œ') with Shift |  |
| Alt+Shift+R | arrives as ‰ | Char('‰') |  |
| Alt+Shift+S | arrives as Í | Char('Í') with Shift |  |
| Alt+Shift+T | arrives as ˇ | Char('ˇ') |  |
| Alt+Shift+U | arrives as ¨ | Char('¨') |  |
| Alt+Shift+V | arrives as ◊ | Char('◊') |  |
| Alt+Shift+W | arrives as „ | Char('„') |  |
| Alt+Shift+X | arrives as ˛ | Char('˛') |  |
| Alt+Shift+Y | arrives as Á | Char('Á') with Shift |  |
| Alt+Shift+Z | arrives as ¸ | Char('¸') |  |

## Other keys: Alt with a digit or symbol

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Alt+[ | arrives as “ | Char('“') |  |
| Alt+] | arrives as ‘ | Char('‘') |  |
| Alt+; | arrives as … | Char('…') |  |
| Alt+' | arrives as æ | Char('æ') |  |
| Alt+, | arrives as ≤ | Char('≤') |  |
| Alt+. | arrives as ≥ | Char('≥') |  |
| Alt+` | arrives as ` | Char('`') |  |
| Alt+@ | arrives as € | Char('€') |  |
| Alt+& | arrives as ‡ | Char('‡') |  |
| Alt+( | arrives as · | Char('·') |  |
| Alt+) | arrives as ‚ | Char('‚') |  |
| Alt+_ | arrives as — | Char('—') |  |
| Alt+{ | arrives as ” | Char('”') |  |
| Alt+} | arrives as ’ | Char('’') |  |
| Alt+\| | arrives as » | Char('»') |  |
| Alt+: | arrives as Ú | Char('Ú') with Shift |  |
| Alt+" | arrives as Æ | Char('Æ') with Shift |  |
| Alt+~ | arrives as ` | Char('`') |  |

## Other keys: Ctrl+Alt with a character

| Key | | Terminal sent | Used for |
|---|---|---|---|
| Ctrl+Alt+A | arrives as Ctrl+A | Char('a') with Control |  |
| Ctrl+Alt+B | arrives as Ctrl+B | Char('b') with Control |  |
| Ctrl+Alt+D | arrives as Ctrl+D | Char('d') with Control |  |
| Ctrl+Alt+E | arrives as Ctrl+E | Char('e') with Control |  |
| Ctrl+Alt+F | arrives as Ctrl+F | Char('f') with Control |  |
| Ctrl+Alt+G | arrives as Ctrl+G | Char('g') with Control |  |
| Ctrl+Alt+H | arrives as Ctrl+H | Char('h') with Control |  |
| Ctrl+Alt+J | arrives as Ctrl+J | Char('j') with Control |  |
| Ctrl+Alt+K | arrives as Ctrl+K | Char('k') with Control |  |
| Ctrl+Alt+L | arrives as Ctrl+L | Char('l') with Control |  |
| Ctrl+Alt+N | arrives as Ctrl+N | Char('n') with Control |  |
| Ctrl+Alt+O | arrives as Ctrl+O | Char('o') with Control |  |
| Ctrl+Alt+P | arrives as Ctrl+P | Char('p') with Control |  |
| Ctrl+Alt+Q | arrives as Ctrl+Q | Char('q') with Control |  |
| Ctrl+Alt+R | arrives as Ctrl+R | Char('r') with Control |  |
| Ctrl+Alt+S | arrives as Ctrl+S | Char('s') with Control |  |
| Ctrl+Alt+T | arrives as Ctrl+T | Char('t') with Control |  |
| Ctrl+Alt+U | arrives as Ctrl+U | Char('u') with Control |  |
| Ctrl+Alt+V | arrives as Ctrl+V | Char('v') with Control |  |
| Ctrl+Alt+W | arrives as Ctrl+W | Char('w') with Control |  |
| Ctrl+Alt+X | arrives as Ctrl+X | Char('x') with Control |  |
| Ctrl+Alt+Y | arrives as Ctrl+Y | Char('y') with Control |  |
| Ctrl+Alt+Z | arrives as Ctrl+Z | Char('z') with Control |  |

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
| Alt+Space | arrives as   | Char('\u{a0}') |  |
| Insert | sends nothing |  |  |
| Shift+Insert | sends nothing |  |  |
| Shift+Delete | works |  |  |
| Ctrl+Page Up | arrives as Page Up | PageUp |  |
| Ctrl+Page Down | arrives as Page Down | PageDown |  |
| Ctrl+Insert | sends nothing |  |  |
| Ctrl+Return | arrives as Return | Enter |  |
| Ctrl+Tab | arrives as Tab | Tab |  |
| Alt+Left | arrives as Alt+B | Char('b') with Option |  |
| Alt+Right | arrives as Alt+F | Char('f') with Option |  |
| Alt+Home | arrives as Home | Home |  |
| Alt+End | arrives as End | End |  |
| Alt+Page Up | arrives as Page Up | PageUp |  |
| Alt+Page Down | arrives as Page Down | PageDown |  |
| Alt+Insert | sends nothing |  |  |
| Alt+Return | arrives as Return | Enter |  |
| Ctrl+Shift+Page Up | sends nothing |  |  |
| Ctrl+Shift+Page Down | sends nothing |  |  |
| Ctrl+Shift+Insert | sends nothing |  |  |
| Ctrl+Shift+Delete | sends nothing |  |  |
| Ctrl+Shift+Backspace | arrives as Backspace | Backspace |  |
| Ctrl+Shift+Return | arrives as Return | Enter |  |
| Ctrl+Shift+Tab | arrives as Shift+Tab | BackTab with Shift |  |
| Alt+Shift+Left | arrives as Left | Left |  |
| Alt+Shift+Right | arrives as Right | Right |  |
| Alt+Shift+Home | sends nothing |  |  |
| Alt+Shift+End | sends nothing |  |  |
| Alt+Shift+Page Up | sends nothing |  |  |
| Alt+Shift+Page Down | sends nothing |  |  |
| Alt+Shift+Insert | sends nothing |  |  |
| Alt+Shift+Delete | sends nothing |  |  |
| Alt+Shift+Backspace | arrives as Backspace | Backspace |  |
| Alt+Shift+Return | arrives as Return | Enter |  |
| Ctrl+Alt+Up | arrives as Up | Up |  |
| Ctrl+Alt+Down | arrives as Down | Down |  |
| Ctrl+Alt+Left | arrives as Left | Left |  |
| Ctrl+Alt+Right | arrives as Right | Right |  |
| Ctrl+Alt+Home | arrives as Home | Home |  |
| Ctrl+Alt+End | arrives as End | End |  |
| Ctrl+Alt+Page Up | arrives as Page Up | PageUp |  |
| Ctrl+Alt+Page Down | arrives as Page Down | PageDown |  |
| Ctrl+Alt+Insert | sends nothing |  |  |
| Ctrl+Alt+Return | arrives as Return | Enter |  |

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

- asked for Ctrl+Shift+U, after 2255 ms: Char(' ')
- asked for Ctrl+Shift+V, after 1856 ms: Char(' ')
- asked for Ctrl+Shift+W, after 2800 ms: Char(' ')
- asked for Ctrl+Shift+X, after 2359 ms: Char(' ')
- asked for Ctrl+Shift+Y, after 2943 ms: Char(' ')
- asked for Alt+Space, after 3192 ms: Char('\u{a0}')
- asked for Insert, after 33569 ms: Enter
- asked for Shift+Insert, after 5523 ms: Backspace
- asked for Insert, after 2272 ms: Char(' ')
- asked for Shift+Insert, after 3650 ms: Char(' ')
- asked for Shift+Delete, after 4781 ms: Delete with Shift
- asked for Ctrl+Page Up, after 10000 ms: PageUp
- asked for Ctrl+Page Down, after 5064 ms: PageDown
- asked for Ctrl+Insert, after 3024 ms: Char(' ')
- asked for Ctrl+Return, after 3936 ms: Enter
- asked for Ctrl+Tab, after 4792 ms: Tab
- asked for Alt+Left, after 4175 ms: Char('b') with Option
- asked for Alt+Right, after 1175 ms: Char('f') with Option
- asked for Alt+Home, after 3696 ms: Home
- asked for Alt+End, after 2359 ms: End
- asked for Alt+Page Up, after 2983 ms: PageUp
- asked for Alt+Page Down, after 2199 ms: PageDown
- asked for Alt+Insert, after 2216 ms: Char(' ')
- asked for Alt+Return, after 3135 ms: Enter
- asked for Ctrl+Shift+Page Up, after 11898 ms: Char(' ')
- asked for Ctrl+Shift+Page Down, after 1730 ms: Char(' ')
- asked for Ctrl+Shift+Insert, after 1901 ms: Char(' ')
- asked for Ctrl+Shift+Delete, after 6151 ms: Char(' ')
- asked for Ctrl+Shift+Backspace, after 4296 ms: Backspace
- asked for Ctrl+Shift+Return, after 4136 ms: Enter
- asked for Ctrl+Shift+Tab, after 3016 ms: BackTab with Shift
- asked for Alt+Shift+Left, after 7215 ms: Left
- asked for Alt+Shift+Right, after 1856 ms: Right
- asked for Alt+Shift+Home, after 8056 ms: Char(' ')
- asked for Alt+Shift+End, after 1210 ms: Char(' ')
- asked for Alt+Shift+Page Up, after 5317 ms: Char(' ')
- asked for Alt+Shift+Page Down, after 810 ms: Char(' ')
- asked for Alt+Shift+Insert, after 1725 ms: Char(' ')
- asked for Alt+Shift+Delete, after 9938 ms: Char(' ')
- asked for Alt+Shift+Backspace, after 6772 ms: Backspace
- asked for Alt+Shift+Return, after 3183 ms: Enter
- asked for Ctrl+Alt+Up, after 5340 ms: Up
- asked for Ctrl+Alt+Down, after 2264 ms: Down
- asked for Ctrl+Alt+Left, after 2375 ms: Left
- asked for Ctrl+Alt+Right, after 952 ms: Right
- asked for Ctrl+Alt+Home, after 4112 ms: Home
- asked for Ctrl+Alt+End, after 1263 ms: End
- asked for Ctrl+Alt+Page Up, after 3808 ms: PageUp
- asked for Ctrl+Alt+Page Down, after 2095 ms: PageDown
- asked for Ctrl+Alt+Insert, after 1487 ms: Char(' ')
- asked for Ctrl+Alt+Return, after 3584 ms: Enter
- asked for F2, after 9532 ms: F(2)
- asked for F4, after 1912 ms: F(4)
- asked for F5, after 648 ms: F(5)
- asked for F6, after 655 ms: F(6)
- asked for F7, after 663 ms: F(7)
- asked for F8, after 679 ms: F(8)
- asked for F9, after 864 ms: F(9)
- asked for F10, after 1882 ms: F(9)
- asked for F11, after 1789 ms: Backspace
- asked for F10, after 4960 ms: F(10)
- asked for F11, after 7287 ms: Char(' ')
- asked for F12, after 2224 ms: F(12)
- asked for Shift+F1, after 7152 ms: Char(' ')
- asked for Shift+F2, after 2863 ms: Char(' ')
- asked for Shift+F3, after 2463 ms: Char(' ')
- asked for Shift+F4, after 2936 ms: Char(' ')
- asked for Shift+F5, after 2239 ms: F(13)
- asked for Shift+F6, after 7989 ms: Backspace
- asked for Shift+F5, after 2322 ms: Backspace
- asked for Shift+F4, after 4965 ms: F(13)
- asked for Shift+F5, after 5977 ms: Backspace
- asked for Shift+F4, after 721 ms: Backspace
- asked for Shift+F3, after 6005 ms: Char(' ')
- asked for Shift+F4, after 3480 ms: Char(' ')
- asked for Shift+F5, after 2775 ms: F(13)
- asked for Shift+F6, after 2872 ms: F(14)
- asked for Shift+F7, after 2311 ms: F(13)
- asked for Shift+F8, after 3528 ms: F(14)
- asked for Shift+F9, after 2272 ms: F(14)
- asked for Shift+F10, after 3031 ms: F(15)
- asked for Shift+F11, after 2128 ms: F(16)
- asked for Shift+F12, after 2335 ms: F(17)
- asked for Ctrl+F1, after 10864 ms: Char(' ')
- asked for Ctrl+F2, after 3568 ms: Char(' ')
- asked for Ctrl+F3, after 6789 ms: FocusLost
- asked for Ctrl+F3, after 2506 ms: FocusGained
- asked for Ctrl+F3, after 5 ms: FocusLost
- asked for Ctrl+F3, after 7834 ms: FocusGained
- asked for Ctrl+F3, after 1096 ms: Char(' ')
- asked for Ctrl+F5, after 6535 ms: Char(' ')
- asked for Ctrl+F6, after 3607 ms: Char(' ')
- asked for Ctrl+F7, after 1615 ms: Char(' ')
- asked for Ctrl+F8, after 4303 ms: FocusLost
- asked for Ctrl+F8, after 3114 ms: FocusGained
- asked for Ctrl+F8, after 1430 ms: Char(' ')
- asked for Ctrl+F9, after 7871 ms: Char(' ')
- asked for Ctrl+F10, after 2640 ms: Char(' ')
- asked for Ctrl+F11, after 2168 ms: Char(' ')
- asked for Ctrl+F12, after 5367 ms: Char(' ')
