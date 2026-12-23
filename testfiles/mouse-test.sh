#!/usr/bin/env bash
# Shows what the terminal sends for the mouse, a touchpad and touch: where it
# says each press, drag and scroll happened, as Zilch hears them (the same
# reporting, xterm's with SGR coordinates). Each is also logged to the file
# named, ./mouse-test.log if none. q quits.
#
# Try: tap near the bottom; scroll with two fingers near the bottom, then
# near the top; the same with a touchpad or mouse wheel if there is one.

log=${1:-mouse-test.log}
: >"$log"
rows=$(tput lines)
cols=$(tput cols)

restore() {
    printf '\e[?1006l\e[?1002l\e[?1000l\e[?25h'
    stty "$saved"
    printf '\e[2J\e[H'
    echo "Logged to $log"
}
saved=$(stty -g)
stty -echo -icanon min 1 time 0
trap restore EXIT

# Each row numbered, so where things are said to happen can be checked.
printf '\e[2J\e[H\e[?25l'
for ((r = 1; r < rows; r++)); do
    printf '\e[%d;1Hrow %d' "$r" "$r"
done
printf '\e[1;20HMouse test, %dx%d: tap, drag and scroll; q quits.' "$cols" "$rows"
printf '\e[?1000h\e[?1002h\e[?1006h'

say() {
    echo "$1" >>"$log"
    printf '\e[%d;1H\e[2K%s' "$rows" "${1:0:$((cols - 1))}"
}

name() {
    local b=$1 what
    case $((b & ~28)) in
    0) what="left" ;;
    1) what="middle" ;;
    2) what="right" ;;
    3) what="none" ;;
    32) what="drag left" ;;
    33) what="drag middle" ;;
    34) what="drag right" ;;
    35) what="move" ;;
    64) what="wheel up" ;;
    65) what="wheel down" ;;
    66) what="wheel left" ;;
    67) what="wheel right" ;;
    *) what="button $b" ;;
    esac
    ((b & 4)) && what="Shift+$what"
    ((b & 8)) && what="Alt+$what"
    ((b & 16)) && what="Ctrl+$what"
    echo "$what"
}

while IFS= read -rsn1 c; do
    if [[ $c == $'\e' ]]; then
        IFS= read -rsn1 -t 0.05 c2
        if [[ $c2 == "[" ]]; then
            IFS= read -rsn1 -t 0.05 c3
            if [[ $c3 == "<" ]]; then
                seq=""
                while IFS= read -rsn1 -t 0.05 d && [[ $d != [Mm] ]]; do
                    seq+=$d
                done
                IFS=';' read -r b x y <<<"$seq"
                kind="press"
                [[ $d == m ]] && kind="release"
                what=$(name "$b")
                case $what in wheel* | *+wheel* | drag* | *+drag* | move) kind="" ;; esac
                say "$(date +%T) $what${kind:+ $kind} at row $y, column $x"
                continue
            fi
            # Not the mouse: a key, or scrolling sent as arrows.
            rest=""
            while IFS= read -rsn1 -t 0.05 d; do
                rest+=$d
                [[ $d == [A-Za-z~] ]] && break
            done
            say "$(date +%T) key: ESC [$c3$rest"
            continue
        fi
        say "$(date +%T) key: ESC ${c2:-(alone)}"
        continue
    fi
    [[ $c == q ]] && break
    say "$(date +%T) key: $(printf '%q' "$c")"
done
