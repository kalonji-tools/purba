#!/usr/bin/env bash
# PROTOTYPE (#1972): count.sh PERF CPU NAME=PURBA...: the user instructions, in millions, of two runs of each project of cost.py, with
# each process of the run and each server. A busy machine hardly changes them.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd) perf=$1 cpu=$2
shift 2
out=$(mktemp -d)
"${1#*=}" --version >/dev/null 2>&1
"$(dirname "${1#*=}")/python" "$here/cost.py" --write "$out"
for project in "$out"/*/; do
    for wheel in "$@"; do
        # main has no base class Shared, so that run does nothing.
        [[ $project == *"one server"* && $wheel == main=* ]] && continue
        cd "$project" || exit 1
        printf '%-26s %-6s' "$(basename "$project")" "${wheel%%=*}"
        for _ in 1 2; do
            PROJECT=$out/project taskset -c "$cpu" "$perf" stat -x, -e cpu_core/instructions/u "${wheel#*=}" --random-seed 81 2>&1 >/dev/null |
                awk -F, '/instructions/ {printf " %6d", $1 / 1e6}'
        done
        echo
    done
done
