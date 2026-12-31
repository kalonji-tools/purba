#!/usr/bin/env bash
# run.sh <purba> <out>: runs each folder of scenarios on a copy, all at once, and writes what
# purba printed to <out>/<folder>.txt. It takes about 15 s.
set -uo pipefail
# A shell starts a job of the background with SIGINT ignored, and purba keeps that.
default='import os, signal, sys
signal.signal(signal.SIGINT, signal.SIG_DFL)
os.execv(sys.argv[1], sys.argv[1:])'
here=$(cd "$(dirname "$0")" && pwd) purba=$1 out=$2
mkdir -p "$out"
out=$(cd "$out" && pwd)
work=$(mktemp -d)

folder() { # <folder> <name> <arguments>
  local folder=$1 name=$2
  shift 2
  cp -R "$here/$folder" "$work/$name"
  : >"$work/$name.log"
  (cd "$work/$name" && LOG=$work/$name.log "$purba" "$@" --random-seed 1 >"$out/$name.txt" 2>&1; echo "exit $?" >>"$out/$name.txt")
  [[ -s $work/$name.log ]] && { echo "-- log" && cat "$work/$name.log"; } >>"$out/$name.txt"
}

# Sends SIGINT to purba 0.2 s after the case writes `ready`.
interrupt() { # <test>
  local name=interrupt-$1 pid
  cp -R "$here/interrupt" "$work/$name"
  : >"$work/$name.log"
  (
    cd "$work/$name" || exit
    LOG=$work/$name.log "$(dirname "$purba")/python" -c "$default" "$purba" "tests/test_stop.py::$1" --random-seed 1 >"$out/$name.txt" 2>&1 &
    pid=$!
    for _ in {1..100}; do
      grep -q ready "$work/$name.log" && break
      sleep 0.05
    done
    sleep 0.2
    kill -INT "$pid"
    wait "$pid"
    echo "exit $?" >>"$out/$name.txt"
  )
  { echo "-- log" && cat "$work/$name.log"; } >>"$out/$name.txt"
}

for name in basic paths refused escape with real; do folder "$name" "$name" & done
folder limit limit --timeout 1s &
# Seven times `n` from the `breakpoint()`, then `w`: past the end of the test.
printf '%s\n' n n n n n n n w c | folder debugger debugger &
for name in test_waits test_input test_undo test_sleeps test_swallows; do interrupt "$name" & done
wait
rm -r "${work:?}"
