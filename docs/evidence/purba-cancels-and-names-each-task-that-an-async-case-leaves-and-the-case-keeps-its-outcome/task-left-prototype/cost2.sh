#!/usr/bin/env bash
# Cost of the second check: the 200 async cases of cost.sh, 5 runs under
# `breach` with one check and 5 with two, on the purba wheel in the venv $V.
# Prints the wall time of each run.
set -uo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
V=${V:?a venv that holds the purba wheel}
work="$(mktemp -d)"
cp -r "$here/cost/." "$work/"
cd "$work"
for n in one two one two one two one two one two; do
  start=$(date +%s%N)
  PURBA_PROTO_STRAY=breach PURBA_PROTO_STRAY_CHECKS="$n" "$V/bin/purba" test_cost.py >/dev/null 2>&1
  code=$?
  end=$(date +%s%N)
  echo "$n $(((end - start) / 1000000)) ms exit $code"
done
cd / && rm -rf "$work"
