#!/usr/bin/env bash
# Behaviour probes of proto/1828: the wheel of this branch in $VENV, beside
# main's wheel in $MAIN_VENV when it is set. Each run writes out, err and exit
# to $OUT/<name>.*.
set -uo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
VENV=${VENV:-/tmp/claude-1828/venv}
OUT=${OUT:-/tmp/claude-1828/raw}
mkdir -p "$OUT"

run() { # name suite bin query [VAR=value...]
  local name=$1 suite=$2 bin=$3 query=$4
  shift 4
  local work
  work="$(mktemp -d)"
  cp -r "$here/suites/$suite/." "$work/"
  (cd "$work" && env PYTHONPATH=. ROWS="$work/rows.txt" MARK="$work/mark" PROBE_LOG="$work/log" "$@" "$bin" "$query") \
    > "$OUT/$name.out" 2> "$OUT/$name.err"
  echo "exit $?" > "$OUT/$name.exit"
  [[ -f "$work/mark" ]] && cp "$work/mark" "$OUT/$name.mark"
  [[ -f "$work/log" ]] && cp "$work/log" "$OUT/$name.log"
  rm -rf "$work"
}

interrupt() { # name suite bin query [VAR=value...]: SIGTERM to purba alone at 0.8 s
  # (a background job of a script ignores SIGINT, and purba keeps the ignore)
  local name=$1 suite=$2 bin=$3 query=$4
  shift 4
  local work pid left=0
  work="$(mktemp -d)"
  cp -r "$here/suites/$suite/." "$work/"
  (cd "$work" && exec env PYTHONPATH=. MARK="$work/mark" "$@" "$bin" "$query") \
    > "$OUT/$name.out" 2> "$OUT/$name.err" &
  pid=$!
  sleep 0.8
  kill -TERM "$pid"
  wait "$pid"
  echo "exit $?" > "$OUT/$name.exit"
  sleep 0.5
  for p in /proc/[0-9]*; do
    [[ "$(readlink "$p/cwd" 2> /dev/null)" == "$work" ]] && left=$((left + 1))
  done
  echo "left $left" >> "$OUT/$name.exit"
  [[ -f "$work/mark" ]] && cp "$work/mark" "$OUT/$name.mark"
  rm -rf "$work"
}

P="$VENV/bin/purba"
A=PURBA_PROTO_ASYNC=1
case "${1:-all}" in
  all | behaviour)
    run task task "$P" test_task.py $A
    run task-uvloop task "$P" test_task.py $A PURBA_PROTO_LOOP_FACTORY=uvloop:new_event_loop
    run rows rows "$P" test_rows.py $A
    run stock stock "$P" test_stock.py $A
    run stock-broken stock "$P" test_stock.py $A BREAK_RESTORE=1
    run onepath-off onepath "$P" test_onepath.py $A
    run onepath-on onepath "$P" test_onepath.py $A PURBA_PROTO_ONE_PATH=1
    run read read "$P" test_read.py $A
    run stop-limit stop "$P" test_stop.py $A PURBA_PROTO_LIMIT_MS=300
    ;;&
  all | behaviour | int)
    interrupt stop-int stop "$P" test_stop.py $A
    interrupt stopsync-int stopsync "$P" test_stopsync.py $A
    interrupt stop4-int-n4 stop4 "$P" test_stop4.py $A PURBA_PROTO_CASES=4
    ;;
esac
case "${1:-all}" in
  all | edge)
    run edge edge "$P" test_edge.py $A
    run edge-badfactory edge "$P" test_edge.py $A PURBA_PROTO_LOOP_FACTORY=nope:new_event_loop
    run mixed-uvloop-n4 mixed "$P" test_mixed.py $A PURBA_PROTO_CASES=4 PURBA_PROTO_LOOP_FACTORY=uvloop:new_event_loop
    ;;
esac
