#!/usr/bin/env bash
# cost.sh: the instructions of 3 runs of each module, on each wheel, each pair on a core of its own
core=0
for m in sync plain task 100k; do for v in main p3; do
  ( for r in 1 2 3; do d=$(mktemp -d /tmp/claude-1971/cost/run-XXXX); cp test_$m.py pyproject.toml "$d"; cd "$d"
      n=$(perf stat -x, -e cpu_core/instructions/u taskset -c $core /tmp/claude-1971/venv-$v-3.14/bin/purba test_$m.py 2>&1 >/dev/null | awk -F, '/instructions/{printf "%.0f", $1/1e6}')
      echo "$m $v $n"; cd ..; done ) &
  core=$((core+1))
done; done; wait
