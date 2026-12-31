#!/usr/bin/env bash
# cost.sh <bin folder of a purba>...: the time of one run of one test beside 0, 100 and 1000 other files.
# Each purba runs in turn, 60 times. Each line is a median.
set -euo pipefail
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
export PYTHONHASHSEED=1 PURBA_RANDOM_SEED=1
unset PYTHONPATH
for files in 0 100 1000; do
  mkdir -p "${work}/${files}/tests"
  cd "${work}/${files}"
  echo '[tool.purba]' >pyproject.toml
  printf '%s\n' 'def test_one() -> None:' '    got = 1' '    assert got == 1' >tests/test_a.py
  for ((i = 0; i < files; i++)); do : >"tests/helper_${i}.py"; done
  for _ in {1..60}; do
    for bin in "$@"; do
      start=${EPOCHREALTIME/[.,]/}
      "${bin}/purba" >/dev/null
      echo "$((${EPOCHREALTIME/[.,]/} - start)) ${bin}"
    done
  done >"${work}/times"
  for bin in "$@"; do
    median=$(grep -F " ${bin}" "${work}/times" | cut -d' ' -f1 | sort -n | sed -n 30p)
    echo "${files} other files, $(basename "$(dirname "${bin}")"): ${median} us"
  done
done
