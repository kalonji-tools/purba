#!/usr/bin/env bash
# PROTOTYPE (#1928): proof.sh VENV: runs each project of scenarios.py at N=1 and at N=4, all at the
# same time, and prints what purba said of the shared stock.
set -uo pipefail
V=$(realpath "$1") out=$(mktemp -d)
for n in 1 4; do
    "$V/bin/python" "$(dirname "$0")/scenarios.py" "$out/$n"
    for project in "$out/$n"/*/; do
        (
            cd "$project" || exit
            PYTHONPATH=lib PURBA_PROTO_CASES=$n timeout 60 "$V/bin/purba" </dev/null >out.txt 2>&1
            echo "exit $?" >>out.txt
        ) &
    done
done
wait
for n in 1 4; do
    for project in "$out/$n"/*/; do
        echo "## N=$n, $(basename "$project")"
        grep -vE ' passed$|^      |^    wrote|^rerun ' "$project/out.txt" | sed "s#$out#OUT#g"
    done
done
