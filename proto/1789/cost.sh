#!/usr/bin/env bash
# cost.sh <venv>: 40 trivial tests in trees of three sizes, the walk off and on, in turn; the median of 5 runs
P=/tmp/claude-1789-25340d/venv-$1/bin/purba
uptime | sed 's/.*load/load/'
for n in 800 20000 60000; do
  cd /tmp/claude-1789-25340d/cost/t$n || exit; rm -f out.log
  for r in 1 2 3 4 5; do for field in off mtime; do
    s=$(date +%s%N); PURBA_PROTO_FIELD=$field "$P" test_forty.py > /dev/null 2>&1; e=$(date +%s%N)
    echo "$field $(((e - s) / 1000000))"
  done; done > /tmp/claude-1789-25340d/cost/t$n.ms
  for field in off mtime; do echo "$n files, $field: $(grep "^$field" /tmp/claude-1789-25340d/cost/t$n.ms | cut -d' ' -f2 | sort -n | paste -sd' ') ms"; done
done
