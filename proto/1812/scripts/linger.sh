#!/usr/bin/env bash
# A child that outlives purba: the mixed folder 30 times at N=4, and the
# processes of `sleep 61` and `sleep 62` right after each run, with their age,
# parent and group.
set -uo pipefail
cd /tmp/claude-1812/work/joint
for i in $(seq 1 30); do
  PURBA_PROTO_ASYNC=1 PURBA_PROTO_LIMIT_MS=1000 PURBA_PROTO_GRACE_MS=500 PURBA_PROTO_CASES=4 /tmp/claude-1812/venv/bin/purba test_mixed.py > /dev/null 2>&1
  l=$(for p in $(pgrep -f 'sleep 6[12]'); do ps -o etimes=,ppid=,pgid=,stat=,args= -p "$p"; done | tr -s ' ' | tr '\n' ';')
  echo "run $i: ${l:-none}"
done
sleep 2; echo "2 s after the last run: $(pgrep -fc 'sleep 6[12]')"
