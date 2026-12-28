#!/usr/bin/env bash
# PROTOTYPE (#1903), throwaway: what a candidate costs a run that shares nothing: one module.
# usage: nothing.sh <purba>
set -euo pipefail
purba=$(realpath "${1:?purba}")
home=$(mktemp -d)
trap 'rm -r "$home"' EXIT
cd "$home"
printf '[tool.purba]\n' >pyproject.toml
write() {
  printf 'import inspect\nimport typing\nimport weakref\n' >test_one.py
  for ((i = 0; i < $1; i++)); do
    printf '\n\ndef test_%d() -> None:\n    got = 1\n    assert got == 1\n' "$i" >>test_one.py
  done
}
for n in 1 4; do
  cases=$((n == 1 ? 240 : 960))
  write "$cases"
  for _ in 1 2 3 4 5; do
    for share in off first lead own; do
      start=$(date +%s%N)
      PURBA_PROTO_CASES=$n PURBA_PROTO_SHARE=$share "$purba" . >/dev/null
      echo "$cases cases, N=$n, $share: $((($(date +%s%N) - start) / 1000000))"
    done
  done
done | sort | awk -F': ' '{ took[$1] = took[$1] " " $2 } END { for (row in took) print row ":" took[row] " ms" }' | sort
