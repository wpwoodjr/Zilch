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
| {{newline ^M}} | |
| {{delete_previous_character \177}} | |
| {{previous_line <Up>}} | |
| {{next_line <Down>}} | |
| {{previous_character <Left>}} | |
| {{next_character <Right>}} | |
| {{exit_insert_mode ^[}} | Back to control mode. |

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
| {{pr_delete_previous_character \177}} | |
| {{pr_kill_to_beginning_of_line ^U}} | |
| {{pr_previous_character ^D <Left>}} | |
| {{pr_next_character ^F <Right>}} | |
| {{pr_beginning_of_line ^H <Home>}} | |
| {{pr_end_of_line ^E <End>}} | |
| {{pr_previous_line ^B <Up>}} | |
| {{pr_next_line <Down>}} | |
| {{pr_add_text_before_cursor ^A}} | |
| {{pr_read_from_user ^@}} | |
| {{pr_special_character \\}} | |
