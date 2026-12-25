#!/usr/bin/env bash
# SIGINT 1 s into a run of two async tests of 3 s each, on the prototype:
# to the process group, as a terminal sends it, or twice to purba's pid.
set -uo pipefail
root=/tmp/claude-p-1781
PROTO=$root/venv-proto/bin/purba
out=$root/raw/interrupt
rm -rf "$out" && mkdir -p "$out"
for name in group twice; do
  (cd "$root/suites/interrupt" && exec setsid env --default-signal=INT PYTHONPATH=. "$PROTO" test_slow.py) \
    > "$out/$name.out" 2> "$out/$name.err" &
  pid=$!
  sleep 1
  pgid=$(ps -o pgid= -p "$pid" | tr -d ' ')
  ps -o pid,ppid,stat,args -g "$pgid" > "$out/$name.before"
  s=$(date +%s%N)
  case $name in
    group) kill -INT -- "-$pgid" ;;
    twice) kill -INT "$pid"; sleep 0.1; kill -INT "$pid" 2>/dev/null || true ;;
  esac
  wait "$pid"; code=$?
  e=$(date +%s%N)
  printf 'exit %d, %d ms from SIGINT to the end of purba\n' "$code" $(((e - s) / 1000000)) > "$out/$name.meta"
  sleep 0.2
  ps -o pid,ppid,stat,args -g "$pgid" > "$out/$name.after" || true
  pkill -KILL -g "$pgid" 2>/dev/null || true
done
