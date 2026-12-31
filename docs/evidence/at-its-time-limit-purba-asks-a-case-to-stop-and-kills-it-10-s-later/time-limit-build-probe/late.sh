#!/usr/bin/env bash
# late.sh <purba>: how long 40 tests ran that sleep from 0.90 s to 1.29 s, under a limit of 1 s, three times.
# Each test reads the time from its fork on.
set -euo pipefail
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
export PYTHONDONTWRITEBYTECODE=1
cd "${work}"
echo '[tool.purba]' >pyproject.toml
cat >test_naps.py <<'PY'
import os
import pathlib
import time

began = [0.0]
os.register_at_fork(after_in_child=lambda: began.append(time.monotonic()))


def naps(seconds: float) -> None:
    try:
        time.sleep(seconds)
    finally:
        lived = time.monotonic() - began[-1]
        pathlib.Path(f"{seconds:.2f}.txt").write_text(f"{1000 * lived:.0f}\n")
PY
for ((i = 90; i < 130; i++)); do
  seconds=$((i / 100)).$(printf '%02d' $((i % 100)))
  printf '\n\n%s\n' "def test_${i}() -> None:" "    naps(${seconds})" '    got = 1' '    assert got == 1' |
    sed '/^$/N;/^\n$/D' >>test_naps.py
done
for _ in 1 2 3; do
  "$1" --timeout 1s >out.txt || true
  for how in passed 'timed out'; do
    grep -oP "test_\K\d+(?= ${how})" out.txt | while read -r i; do
      cat "$((i / 100)).$(printf '%02d' $((i % 100))).txt"
    done | sort -n >times.txt
    echo "$(wc -l <times.txt) ${how}, after $(head -1 times.txt) to $(tail -1 times.txt) ms"
  done
done
