#!/usr/bin/env bash
# cost.sh <bin folder of a purba>...: the time of one run whose test module lacks a module, in a tree of 2000 folders.
# No folder holds the module. Each purba runs in turn, 60 times. Each line is a median.
set -euo pipefail
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
export PYTHONHASHSEED=1 PURBA_RANDOM_SEED=1
unset PYTHONPATH
mkdir -p "${work}/project/tests"
cd "${work}/project"
echo '[tool.purba]' >pyproject.toml
printf '%s\n' 'import absent' '' '' 'def test_one() -> None:' '    got = 1' '    assert got == 1' \
  >tests/test_a.py
for ((i = 0; i < 2000; i++)); do
  mkdir -p "data/$((i % 40))/${i}"
  touch "data/$((i % 40))/${i}/"{a,b,c,d,e}.json
done
for _ in {1..60}; do
  for bin in "$@"; do
    start=${EPOCHREALTIME/[.,]/}
    "${bin}/purba" >/dev/null || true
    echo "$((${EPOCHREALTIME/[.,]/} - start)) ${bin}"
  done
done >"${work}/times"
for bin in "$@"; do
  median=$(grep -F " ${bin}" "${work}/times" | cut -d' ' -f1 | sort -n | sed -n 30p)
  echo "$(basename "$(dirname "${bin}")"): ${median} us"
done
