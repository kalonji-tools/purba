#!/usr/bin/env bash
# The walk charge: one test of 8 appends to written.txt in the run's folder.
# The charge line and the outcomes at N=1 and N=4, 3 runs each; then the cost
# of the walk on 960 trivial tests, median of 5.
set -uo pipefail
B=/tmp/claude-1812/venv/bin/purba
cd /tmp/claude-1812/work/walk
for n in 1 4; do
  for i in 1 2 3; do
    rm -f written.txt
    s=$(date +%s%N)
    out=$(PURBA_PROTO_WALK=1 PURBA_PROTO_CASES=$n "$B" test_walk.py 2>&1)
    printf '== N=%d run %d, %d ms, rows in written.txt: %s\n' "$n" "$i" $((($(date +%s%N) - s) / 1000000)) "$(wc -l < written.txt)"
    echo "$out" | grep -E 'PROTOTYPE walk|cases:' | sed 's/^/   /'
  done
done
med() { sort -n | sed -n 3p; }
cd /tmp/claude-1812/work/speed/trivial
for w in off on; do
  e=(); [[ $w == on ]] && e=(PURBA_PROTO_WALK=1)
  printf '960 trivial, N=4, walk %-3s %6s ms\n' "$w" "$(for i in 1 2 3 4 5; do s=$(date +%s%N); env "${e[@]}" PURBA_PROTO_CASES=4 "$B" . > /dev/null 2>&1; echo $((($(date +%s%N) - s) / 1000000)); done | med)"
done
