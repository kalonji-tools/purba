#!/usr/bin/env bash
# Runs left.py on each test module of six suites, and counts what the loads leave.
# Usage: [PYTEST_FIRST=1] left.sh <file with "suite path" lines>
export S=/tmp/claude-t2-1778 K=/tmp/claude-1857-25340d
xargs -P 8 -L 1 sh -c 'echo "$0 $(timeout 60 $S/venvs/$0/bin/python $K/scripts/left.py $S/suites/$0 $1 2>/dev/null | tail -1)"' <"$1"
