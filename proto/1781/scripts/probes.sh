#!/usr/bin/env bash
# Behaviour probes of proto/1781 (wheel of 396b7605) beside main (wheel of
# c1792f58; execution, fixtures and selection are the same on ec981eba).
set -uo pipefail
root=/tmp/claude-p-1781
MAIN=/tmp/claude-p-1802/venv-main/bin/purba
PROTO=$root/venv-proto/bin/purba
out=$root/raw/probes
rm -rf "$out" && mkdir -p "$out"

run() { # name suite bin query [VAR=value...]
  local name=$1 suite=$2 bin=$3 query=$4; shift 4
  : > "$out/$name.log"
  (cd "$root/suites/$suite" && env PYTHONPATH=. PROBE_LOG="$out/$name.log" "$@" "$bin" "$query") \
    > "$out/$name.out" 2> "$out/$name.err"
  echo "exit $?" > "$out/$name.meta"
}

# Q1: the task model, on main (refused) and on each mode of the prototype.
run task-main task "$MAIN" test_task.py
for mode in one phase loop; do
  run "task-$mode" task "$PROTO" test_task.py PURBA_PROTO_TASK=$mode
done
# Q2: the same module on uvloop's loop, one task.
run task-uvloop task "$PROTO" test_task.py PURBA_PROTO_FACTORY=uvloop
# Q3: later expectations, with the loop opened late (default) or early.
run read-main read "$MAIN" test_read.py
run read-late read "$PROTO" test_read.py
run read-early read "$PROTO" test_read.py PURBA_PROTO_LOOP=early
# Q5 and the rest: a sync test or a sync fixture beside an async fixture.
run sync-main sync "$MAIN" test_sync.py
run sync-proto sync "$PROTO" test_sync.py
# The order of the build, and a sync test that runs its own loop on main.
run order-proto order "$PROTO" test_order.py
run today-main today "$MAIN" test_today.py
# The wheel behind each bin: main 0f3327f5 is c1792f58, proto 97ef3a28 is 396b7605.
for venv in /tmp/claude-p-1802/venv-main "$root/venv-proto"; do
  url=$(jq -r .url "$venv"/lib/python3.13/site-packages/purba-*.dist-info/direct_url.json)
  echo "$venv: $(sha256sum "${url#file://}" | cut -c1-16)"
done > "$out/wheels.txt"
