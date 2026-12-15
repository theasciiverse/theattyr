#!/bin/sh
# Records the catalog preview at 100x30: theattyr as av starts it (no
# arguments: the list of animations), then the list is browsed down to
# Disneyland's Fantasy in the Sky, which plays until q. drive.py presses
# the keys. Needs asciinema 3.
#
#   asciiverse/record-preview.sh target/release/theattyr asciiverse/theattyr.cast
set -eu
binary=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
out=$2
here=$(cd "$(dirname "$0")" && pwd)
home=$(mktemp -d)
trap 'rm -rf "$home"' EXIT
mkdir "$home/bin" && cp "$binary" "$home/bin/theattyr" && cp "$here/drive.py" "$home/"
down='\x1b[B'
keys="2.0:$down,2.3:$down,2.6:$down,2.9:$down,3.2:$down,3.5:$down,3.8:$down,4.1:$down,4.4:$down,5.4:\r,50:q"
cd "$home"  # nothing in the recording names a local path
HOME="$home" PATH="$home/bin:$PATH" TERM=xterm-256color COLORTERM=truecolor LANG=C.UTF-8 \
asciinema rec --headless --overwrite -q \
  --window-size 100x30 --idle-time-limit 2 \
  --capture-env "TERM,COLORTERM,LANG" --title "theattyr" \
  --command "python3 -I drive.py '$keys' -- theattyr" \
  "$OLDPWD/$out"
