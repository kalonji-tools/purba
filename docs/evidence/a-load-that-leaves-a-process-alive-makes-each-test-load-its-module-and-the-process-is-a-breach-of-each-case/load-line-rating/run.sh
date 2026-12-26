#!/usr/bin/env bash
# Time activesoup's test_forms.py: purba's port (a Samples stock, one server per case)
# beside pytest's original (a session fixture, one server for the run).
# Usage: run.sh <bin dir of a venv with purba, pytest, activesoup, flask, requests>
set -euo pipefail
bin=$1
here=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

cp -r "$here/ports/candidate" "$work/purba"
cp -r "$here/ports/pytest" "$work/pytest"

median() { # 5 runs of "$@" in the current folder, median in seconds
  for _ in 1 2 3 4 5; do
    s=$(date +%s%N)
    "$@" >/dev/null 2>&1
    e=$(date +%s%N)
    awk -v a="$s" -v b="$e" 'BEGIN { printf "%.2f\n", (b - a) / 1e9 }'
  done | sort -n | sed -n 3p
}

row() {
  p=$(cd "$work/purba" && median "$bin/purba" tests/activesoup/test_forms.py)
  q=$(cd "$work/pytest" && median "$bin/pytest" -q -p no:cacheprovider tests/activesoup/test_forms.py)
  echo "$1  purba ${p} s  pytest ${q} s"
}

echo "5 cases, median of 5 runs; $("$bin/python" -c 'import sys; print(sys.version.split()[0])')"
(cd "$work/purba" && "$bin/purba" tests/activesoup/test_forms.py 2>&1 | grep -E '^[0-9]+ cases?:')
(cd "$work/pytest" && "$bin/pytest" -q -p no:cacheprovider tests/activesoup/test_forms.py 2>&1 | tail -1)
row "as is, a poll each 1 s    "

# activesoup polls the server, and sleeps 1 s after a poll that fails
sed -i 's/time\.sleep(1)/time.sleep(0.02)/' \
  "$work/purba/tests/activesoup/test_forms.py" "$work/pytest/tests/activesoup/conftest.py"
grep -c 'time.sleep(0.02)' "$work/purba/tests/activesoup/test_forms.py" "$work/pytest/tests/activesoup/conftest.py"
row "a poll each 20 ms         "
