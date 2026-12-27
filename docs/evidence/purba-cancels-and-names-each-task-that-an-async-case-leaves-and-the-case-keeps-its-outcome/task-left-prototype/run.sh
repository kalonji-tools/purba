#!/usr/bin/env bash
# Probes of proto/693 on the purba wheel in the venv $V: each mode of
# PURBA_PROTO_STRAY over the suite, with S4 and without it, then S8 20 times
# in each mode. Each run writes out, err, exit and the suite's log to $OUT.
set -uo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
V=${V:?a venv that holds the purba wheel}
OUT=${OUT:-$here/raw}
mkdir -p "$OUT/race"

run() { # out-prefix mode query [no-s4]
  local name=$1 mode=$2 query=$3 work
  work="$(mktemp -d)"
  cp -r "$here/suite/." "$work/"
  if [[ ${4:-} == no-s4 ]]; then
    sed -i 's/^async def test_s4_stubborn/async def skipped_s4_stubborn/' "$work/test_stray.py"
  fi
  (cd "$work" && PROBE_LOG="$work/log" PURBA_PROTO_STRAY="$mode" timeout 20 "$V/bin/purba" "$query") \
    >"$name.out" 2>"$name.err"
  echo "exit $?" >"$name.exit"
  cp "$work/log" "$name.log" 2>/dev/null || :
  rm -rf "$work"
}

for mode in cancel wait breach; do
  run "$OUT/$mode" "$mode" test_stray.py
  run "$OUT/$mode-no-s4" "$mode" test_stray.py no-s4
done
for mode in cancel wait breach; do
  for i in $(seq 1 20); do
    run "$OUT/race/$mode-$i" "$mode" test_stray.py::test_s8_race
  done
  sed -E 's/[0-9]+\.[0-9]+ ?m?s//g' "$OUT"/race/"$mode"-*.out | grep '^test_stray' | sort | uniq -c >"$OUT/race-$mode.txt"
done
