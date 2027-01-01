#!/usr/bin/env bash
# loop3.sh <runs> <side by side> <venv>...: the test of the lone reading, with the state of each process 4 s after the SIGKILL
cd /tmp/claude-1969/guard-why || exit 1
n=$1 j=$2; shift 2; out=$(mktemp -d st-XXXX)
for i in $(seq "$n"); do for v in "$@"; do echo "$v $i"; done; done |
  xargs -P "$j" -L1 sh -c 'PATH=/tmp/claude-1969/venv-$0/bin:$PATH bats -f "reading of an expectation alone" tests/guard.bats >'"$out"'/$0.$1.txt 2>&1'
for v in "$@"; do echo "$v: $(cat "$out"/$v.*.txt | grep -cE '^(not )?ok') runs, $(cat "$out"/$v.*.txt | grep -c 'row dirty') lost"; done
grep -l 'row dirty' "$out"/*.txt | while read -r f; do echo "== $f"; grep '^# ' "$f" | cut -c1-420; done
