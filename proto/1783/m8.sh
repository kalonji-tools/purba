#!/usr/bin/env bash
# Times a module of 200 cases under modes main and seed, alternating, 5 runs each.
cd /tmp/claude-1783/exp/m8 || exit 1
P=/tmp/claude-1783/proto3.12/bin/purba
for _ in 1 2 3 4 5; do
  for m in main seed; do
    s=$(date +%s.%N)
    PURBA_SEED=1 PURBA_PROTO_SEED=$m "$P" test_many.py >/dev/null 2>&1
    e=$(date +%s.%N)
    echo "$m $s $e"
  done
done | awk '{d=$3-$2; s[$1]+=d; n[$1]++; v[$1]=v[$1]" "sprintf("%.3f",d)} END {for (m in s) printf "%s: mean %.3f s over %d runs (%s)\n", m, s[m]/n[m], n[m], v[m]}'
