#!/usr/bin/env bash
# made.sh <wheel name>: a stock class that a function makes, on each CPython. Writes raw/made-<name>-<version>.txt
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd) T=/tmp/claude-1972
mkdir -p "$here/raw"
for v in 3.14 3.13 3.12; do
  dir=$(mktemp -d "$T/made-$1-$v-XXXX")
  cp "$here"/made/* "$dir"
  cd "$dir" || exit 1
  for f in test_x.py test_top.py test_type.py; do
    echo "\$ purba $f"
    "$T/venv-$1-$v/bin/purba" --random-seed 81 "$f" 2>&1
    echo "[exit $?]"
  done >"$here/raw/made-$1-$v.txt"
done
