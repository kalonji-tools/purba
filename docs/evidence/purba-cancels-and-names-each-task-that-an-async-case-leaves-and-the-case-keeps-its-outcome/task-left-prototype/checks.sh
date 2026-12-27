#!/usr/bin/env bash
# The suite under `breach` with one check, after the undo, and with two, as
# the test returns too. $V = a venv that holds the purba wheel. Writes
# raw/checks-<n>.{out,err,exit}.
set -uo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
V=${V:?a venv that holds the purba wheel}
for n in one two; do
  work="$(mktemp -d)"
  cp -r "${here}/suite/." "${work}/"
  sed -i 's/^async def test_s4_stubborn/async def skipped_s4_stubborn/' "${work}/test_stray.py"
  (cd "${work}" && PROBE_LOG="${work}/log" PURBA_PROTO_STRAY=breach PURBA_PROTO_STRAY_CHECKS="${n}" timeout 20 "${V}/bin/purba" test_stray.py) \
    >"${here}/raw/checks-${n}.out" 2>"${here}/raw/checks-${n}.err"
  echo "exit $?" >"${here}/raw/checks-${n}.exit"
  rm -rf "${work}"
done
