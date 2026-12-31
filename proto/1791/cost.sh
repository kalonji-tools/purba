#!/usr/bin/env bash
# cost.sh: 40 tests with 2 replays each, five runs on each wheel in turn; the median in ms
B=/tmp/claude-1791-25340d; cd "$B/cost" || exit 2
for v in base once; do : > "$B/cost-$v.txt"; done
for _ in 1 2 3 4 5; do for v in base once; do
  t0=$(date +%s%N); PATH="$B/venv-$v/bin:$PATH" purba test_plain.py > /dev/null 2>&1; t1=$(date +%s%N)
  echo $(((t1 - t0) / 1000000)) >> "$B/cost-$v.txt"
done; done
for v in base once; do echo "$v: $(sort -n "$B/cost-$v.txt" | sed -n 3p) ms (each: $(paste -sd' ' "$B/cost-$v.txt"))"; done
