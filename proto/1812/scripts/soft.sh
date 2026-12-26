#!/usr/bin/env bash
# The stop of an async test: raise TimeLimit from the handler, or cancel the
# test's task. Four tests: one awaits, one spins with no await, one swallows
# CancelledError, one awaits sleep(0) in a loop (the stop lands inside asyncio).
# Limit 500 ms, grace 1000 ms, N=4, 5 runs each.
set -uo pipefail
cd /tmp/claude-1812/work/soft
for soft in raise cancel; do
  for i in 1 2 3 4 5; do
    rm -rf /tmp/claude-1812/marks-soft
    s=$(date +%s%N)
    out=$(PURBA_PROTO_SOFT=$soft PURBA_PROTO_ASYNC=1 PURBA_PROTO_LIMIT_MS=500 PURBA_PROTO_GRACE_MS=1000 PURBA_PROTO_CASES=4 timeout 60 /tmp/claude-1812/venv/bin/purba test_soft.py 2>&1)
    printf '== %s run %d, %d ms, finally ran: %s\n' "$soft" "$i" $((($(date +%s%N) - s) / 1000000)) "$(ls /tmp/claude-1812/marks-soft 2>/dev/null | tr '\n' ' ')"
    echo "$out" | grep -E '^test_soft' | sed 's/^/   /'
  done
done
