#!/usr/bin/env bash
# count.sh <perf> <purba> <file> <cpu>: the user instructions of three runs of tests/<file>.py on
# one core, with each process of the run, in millions. A busy machine hardly changes them.
cd "$(dirname "$0")" || exit
for _ in 1 2 3; do
  taskset -c "$4" "$1" stat -x, -e cpu_core/instructions/u "$2" "tests/$3.py" --random-seed 1 2>&1 >/dev/null |
    awk -F, '/instructions/ { printf "%d ", $1 / 1e6 }'
done
echo "$3"
