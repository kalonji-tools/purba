#!/usr/bin/env bash
# cost.sh <venv of main> <venv of the prototype>: the wall time of 20 cases for each kind of fingerprint, with one expectation and with five.
# The two wheels run in turn, and each number is the median of five runs, by case.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd); main=$(cd "$1" && pwd)/bin/purba prototype=$(cd "$2" && pwd)/bin/purba
folder=$(mktemp -d); cd "$folder" || exit 1; printf '[tool.purba]\n' > pyproject.toml; bash "$here/gen.sh"
uptime | sed 's/.*load/load/'
for kind in number hash rows; do for n in 1 5; do
    for _ in 1 2 3 4 5; do for build in main prototype; do
        start=$(date +%s%N); "${!build}" "test_${kind}_$n.py" > last.txt 2>&1 || echo "bad $build $kind $n" >&2; end=$(date +%s%N)
        echo "$build $(((end - start) / 1000))"
    done; done > times
    for build in main prototype; do grep "^$build" times | cut -d' ' -f2 | sort -n | sed -n 3p; done | paste -sd' ' |
        awk -v k="$kind" -v n="$n" '{ printf "%-7s %d expectations: main %.1f ms a case, prototype %.1f ms, %+.1f ms\n", k, n, $1 / 20000, $2 / 20000, ($2 - $1) / 20000 }'
done; done
cd "$here" && rm -r "$folder"
