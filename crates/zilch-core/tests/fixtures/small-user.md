%mode control

# A small editor, my way

Two modes: control mode for moving about, and insert mode for typing.

## Control mode

| Keys | |
|---|---|
| {{previous_line <Up>}} | |
| {{next_line <Down>}} | |
| {{previous_character <Left>}} | |
| {{next_character <Right>}} | |
| {{beginning_of_line k}} | |
| {{end_of_line i}} | To the end of the line, where I usually want to type. |
| {{enter_insert_mode ^[}} | Start typing; Esc again comes back. |
| {{write_current_buffer ^T}} | |
| {{exit ^M}} | |
| {{help ?}} | |

%mode insert

## Insert mode

| Keys | |
|---|---|
| {{in_self_insert \40-~ <NonASCII>\|Any character}} | Goes into the text. |
| {{newline_and_indent ^M}} | |
| {{delete_previous_character \177}} | |
| {{previous_line <Up>}} | |
| {{next_line <Down>}} | |
| {{previous_character <Left>}} | |
| {{next_character <Right>}} | |
| {{exit_insert_mode_without_popping_mappings ^[}} | Back to control mode. |

%mode running

| | |
|---|---|
| {{interrupt ^C}} | Stop a repeat or macro. |

%mode prompt

## Answering a question

| Keys | |
|---|---|
| {{pr_self_insert \1-\177 <NonASCII>\|Any other character}} | Typed as it is. |
| {{exit_prompt_mode ^M}} | |
| {{pr_abort ^G}} | |
| {{delete_previous_character \177}} | |
| {{delete_to_beginning_of_line ^U}} | |
| {{previous_character ^D <Left>}} | |
| {{next_character ^F <Right>}} | |
| {{beginning_of_text_or_line ^H <Home>}} | |
| {{end_of_line ^E <End>}} | |
| {{pr_previous_line ^B <Up>}} | |
| {{pr_next_line <Down>}} | |
| {{pr_special_character \\}} | |
