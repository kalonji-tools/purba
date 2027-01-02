#!/usr/bin/env bash
# PROTOTYPE (#1975), throwaway: what a holder costs a run of one module, in milliseconds.
# one.sh <purba of main> <purba of the prototype> <packages> <runs> <import name>...
set -euo pipefail
main=$1 proto=$2 packages=$3 runs=$4; shift 4
export PYTHONPATH=$packages
for name in "$@"; do
  home=$(mktemp -d); cd "$home"
  printf '[tool.purba]\n' >pyproject.toml
  printf 'import %s\n\n\ndef test_a() -> None:\n    got = 1\n    assert got == 1\n' "$name" >test_a.py
  "$main" . >/dev/null
  for way in main proto; do : >"$way"; done
  for ((i = 0; i < runs; i++)); do
    for way in main proto; do
      start=${EPOCHREALTIME/[.,]/}; "${!way}" . >/dev/null; end=${EPOCHREALTIME/[.,]/}
      echo $(((end - start) / 100)) >>"$way"
    done
  done
  for way in main proto; do
    sort -n "$way" | awk -v n="$name" -v w="$way" '{a[NR]=$1/10} END {printf "%-12s %-6s median %6.1f ms  (%.1f to %.1f)\n", n, w, a[int((NR+1)/2)], a[1], a[NR]}'
  done
done
