#!/usr/bin/env bash
# which seeds of a load stay, what polars draws, and what two cases of a test draw, under the run's seeds 81, 81 and 82.
# Usage: given.sh <venv of purba, numpy and polars> [asked, own or any: which seed of a load stays] [feed or name: how purba seeds]
venv=$1 given=${2:-asked} way=${3:-feed}; here=$(cd "$(dirname "$0")" && pwd); O=$(mktemp -d)
export PURBA_PROTO_FILTERS=import PURBA_PROTO_DEATH=guard PURBA_PROTO_SEED=$way PURBA_PROTO_GIVEN=$given PURBA_PROTO_FIXES=1 PYTHONPATH=libs PYTHONDONTWRITEBYTECODE=1
"$venv/bin/python" -c 'import sys, numpy, polars; print("CPython", sys.version.split()[0], "numpy", numpy.__version__, "polars", polars.__version__)'
n=0; for seed in 81 81 82; do n=$((n + 1)); cp -r "$here/given" "$O/$n"; (cd "$O/$n" && "$venv/bin/purba" --random-seed $seed >../$n.txt 2>&1) & done; wait
echo "test │ run 1, seed 81 │ run 2, seed 81 │ run 3, seed 82"
grep -hoE '^test_[a-z]+\.py::[^ ]+' "$O"/1.txt | sort -u | while read -r id; do
    printf '%s' "$id"; for n in 1 2 3; do printf ' │ %s' "$(awk -v id="$id" '$1 == id { on = 1; next } /^test_/ { on = 0 } on && $1 == "reading" { print $2; exit }' "$O/$n.txt")"; done; echo
done
