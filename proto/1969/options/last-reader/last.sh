#!/usr/bin/env bash
# last.sh <folder of the tests> <name=venv>...: each test, side by side, on each purba
set -u
src=$1; shift
out=$(mktemp -d /tmp/claude-1969/pred/last-XXXX)
for pair in "$@"; do
  for test in "$src"/test_*.py; do
    name=$(basename "$test" .py) dir=$out/${pair%%=*}-$(basename "$test" .py) bin=${pair#*=}/bin
    mkdir "$dir"; printf '[tool.purba]\n' >"$dir/pyproject.toml"; cp "$src"/*.py "$dir/"
    strike=strike.py; case $name in *unmasks | *default_action) strike=masked.py ;; esac
    (cd "$dir" && timeout 50 "$bin/python" $strike "$bin/purba" "$name.py" >out.txt 2>&1) &
  done
done
wait
for test in "$src"/test_*.py; do
  for pair in "$@"; do
    echo "== $(basename "$test"), ${pair%%=*}"
    cat "$out/${pair%%=*}-$(basename "$test" .py)/out.txt"
  done
done
