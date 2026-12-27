#!/usr/bin/env bash
# Cost of the check: 200 async cases that start no task, 5 runs in each mode,
# on the purba wheel in the venv $V. Prints the wall time of each run.
set -uo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
V=${V:?a venv that holds the purba wheel}
work="$(mktemp -d)"
cp -r "$here/cost/." "$work/"
cd "$work"
for mode in cancel breach cancel breach cancel breach cancel breach cancel breach; do
  start=$(date +%s%N)
  PURBA_PROTO_STRAY="$mode" "$V/bin/purba" test_cost.py >/dev/null 2>&1
  code=$?
  end=$(date +%s%N)
  echo "$mode $(((end - start) / 1000000)) ms exit $code"
done
cd / && rm -rf "$work"
