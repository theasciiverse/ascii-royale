#!/bin/sh
# Records the 100x30 catalog preview, asciiverse/ascii-royale.cast
# (hub/RECORDING.md): a match against 15 bots, played by asciiverse/drive.py.
# Every island is new, so record until one looks good. asciinema records a
# tmux pane (own socket, no status line, no user config) that drive.py reads
# and plays into. Needs asciinema 3 and tmux.
#   asciiverse/record-preview.sh target/release/ascii-royale [out.cast] [seconds] [warmup]
set -eu
binary=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
here=$(cd "$(dirname "$0")" && pwd)
out=${2:-$here/ascii-royale.cast}
seconds=${3:-45}
warmup=${4:-60}  # the first minute is all looting
home=$(mktemp -d)
sock=avrec$$
trap 'tmux -L $sock kill-server 2>/dev/null; rm -rf "$home"' EXIT
mkdir "$home/bin" && cp "$binary" "$home/bin/ascii-royale"
cd "$home"  # nothing in the recording names a local path
# no sound card: the recording is silent
export HOME="$home" XDG_STATE_HOME="$home/state" PATH="$home/bin:$PATH" \
  USER=player LOGNAME=player TERM=xterm-256color COLORTERM=truecolor LANG=C.UTF-8 \
  ALSA_CONFIG_PATH=/dev/null PULSE_SERVER=none
tmux -L "$sock" -f /dev/null new-session -d -s rec -x 100 -y 30 \
  "ascii-royale solo --bots 15" \; set -g status off \; set -g escape-time 0 \; \
  set -ga terminal-overrides ",*:Tc"
sleep 1
tmux -L "$sock" send-keys -t rec Enter
(python3 -I "$here/drive.py" "$sock" rec $((warmup + seconds))
 tmux -L "$sock" kill-server) &
drive=$!
sleep "$warmup"
asciinema rec --headless --overwrite -q --window-size 100x30 --idle-time-limit 2 \
  --capture-env "TERM,COLORTERM,LANG" --title "ascii-royale" \
  --command "tmux -L $sock attach -t rec" "$out" || true
wait "$drive" || true
