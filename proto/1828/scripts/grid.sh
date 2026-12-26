#!/usr/bin/env bash
# The mixed suite at N = 1, 4 and 16, three runs each, with its screen
# compared to N=1's; then the time of each time module, mean of 5 runs, on
# proto/1828, main (ec981eba) and proto/1781 (396b7605) where each runs it.
set -uo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
root=/tmp/claude-1828
OUT=${OUT:-$root/raw/grid}
rm -rf "$OUT" && mkdir -p "$OUT"
P=$root/venv/bin/purba
export PURBA_PROTO_HOLD_TASK=1

ms() { echo $((($(date +%s%N) - $1) / 1000000)); }

work="$(mktemp -d)"
cp -r "$here/suites/mixed/." "$work/"
for n in 1 4 16; do
  for r in 1 2 3; do
    rm -f "$work/rows.txt"
    s=$(date +%s%N)
    (cd "$work" && env PYTHONPATH=. ROWS="$work/rows.txt" PURBA_PROTO_ASYNC=1 PURBA_PROTO_CASES=$n "$P" test_mixed.py) \
      > "$OUT/mixed-n$n-r$r.out" 2>&1
    echo "exit $? wall $(ms "$s") ms" > "$OUT/mixed-n$n-r$r.meta"
  done
done
rm -rf "$work"
for f in "$OUT"/mixed-*.out; do
  if cmp -s "$f" "$OUT/mixed-n1-r1.out"; then same=same; else same=DIFFERS; fi
  echo "$(basename "$f" .out): $(cat "${f%.out}.meta"), screen $same as n1-r1"
done > "$OUT/mixed-summary.txt"

timed() { # label bin module [VAR=value...]
  local label=$1 bin=$2 module=$3
  shift 3
  local total=0 s w code
  w="$(mktemp -d)"
  cp -r "$here/suites/time/." "$w/"
  for _ in 1 2 3 4 5; do
    s=$(date +%s%N)
    (cd "$w" && env "$@" "$bin" "$module") > "$OUT/time-$label.out" 2>&1
    code=$?
    total=$((total + $(ms "$s")))
  done
  rm -rf "$w"
  echo "$label: exit $code, mean $((total / 5)) ms, $(tail -n 1 "$OUT/time-$label.out")"
}
{
  timed sync1-main $root/venv-main/bin/purba test_sync1.py A=1
  timed sync1-1828 "$P" test_sync1.py PURBA_PROTO_ASYNC=1
  timed async1-1781 $root/venv-p1781/bin/purba test_async1.py A=1
  timed async1-1828 "$P" test_async1.py PURBA_PROTO_ASYNC=1
  timed async3-1781 $root/venv-p1781/bin/purba test_async3.py A=1
  timed async3-1828 "$P" test_async3.py PURBA_PROTO_ASYNC=1
  timed inputs3-sync-main $root/venv-main/bin/purba test_inputs3_sync.py A=1
  timed inputs3-sync-1828 "$P" test_inputs3_sync.py PURBA_PROTO_ASYNC=1
  timed inputs3-async-1781 $root/venv-p1781/bin/purba test_inputs3_async.py A=1
  timed inputs3-async-1828 "$P" test_inputs3_async.py PURBA_PROTO_ASYNC=1
  timed onepath-off-1828 "$P" test_onepath.py PURBA_PROTO_ASYNC=1
  timed onepath-on-1828 "$P" test_onepath.py PURBA_PROTO_ASYNC=1 PURBA_PROTO_ONE_PATH=1
} > "$OUT/time-summary.txt"
cat "$OUT/mixed-summary.txt" "$OUT/time-summary.txt"
