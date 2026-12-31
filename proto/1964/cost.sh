#!/usr/bin/env bash
# cost.sh <bin folder of one purba> <bin folder of another>: a run of one trivial
# test in a package, under each purba in turn, 150 times; the median of each
set -euo pipefail
work=$(mktemp -d); trap 'rm -rf "${work}"' EXIT; mkdir "${work}/tests"; cd "${work}"
printf '[tool.purba]\n' >pyproject.toml; : >tests/__init__.py
printf 'def test_one() -> None:\n    got = 1\n    assert got == 1\n' >tests/test_a.py
export PYTHONHASHSEED=1 PURBA_RANDOM_SEED=1
for i in $(seq 150); do
  for bin in "$1" "$2"; do
    start=${EPOCHREALTIME/[.,]/}; "${bin}/purba" >/dev/null; end=${EPOCHREALTIME/[.,]/}
    printf '%s %s\n' "$((end - start))" "${bin}"
  done
done >times
for bin in "$1" "$2"; do
  printf 'median %s us  %s\n' "$(grep -F " ${bin}" times | cut -d' ' -f1 | sort -n | sed -n 75p)" "$(basename "$(dirname "${bin}")")"
done
