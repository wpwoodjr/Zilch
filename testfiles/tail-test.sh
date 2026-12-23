#!/bin/sh
# Adds the time to a file once a second, for trying Zilch following a file
# that grows, as `tail -f` does.
#
#   testfiles/tail-test.sh [file]      (tail-test.log if none is given)
#
# Open the file in Zilch and put the cursor at its very end (Ctrl+End), on
# the empty line after the last one. Zilch looks every five seconds, so the
# lines arrive five at a time. Ctrl+C stops it.

file=${1:-tail-test.log}
echo "Adding the time to $file every second; Ctrl+C stops."
while :; do
    date '+%H:%M:%S' >>"$file"
    sleep 1
done
