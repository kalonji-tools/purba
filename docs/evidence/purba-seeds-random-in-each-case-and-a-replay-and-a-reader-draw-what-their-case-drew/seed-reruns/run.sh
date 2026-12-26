#!/usr/bin/env bash
# Rerun the thin probes of #1783, each file naming its command, head and output.
set -u
W=/home/snregales/Projects/kalonji-tools/purba.proto-1783-seed
O=/tmp/claude-1783/rerun
cd "$W" || exit 1
head="$(git rev-parse HEAD) ($(git status --short | wc -l) changed files)"

for m in main seed; do
  seed=""; [ "$m" = seed ] && seed="PURBA_SEED=7 "
  f=$O/test-wheel-$m.log
  { echo "head: $head"
    echo "\$ ${seed}PURBA_PROTO_SEED=$m mise run test:wheel"
    env ${seed:+PURBA_SEED=7} PURBA_PROTO_SEED=$m mise run test:wheel 2>&1
    echo "exit $?"; } > "$f"
done

P=$W/target/wheel-venv/bin/purba
{ echo "head: $head"
  echo "purba: $P, from the wheel that the last test:wheel built"
  echo "\$ $W/target/wheel-venv/bin/python --version"; "$W/target/wheel-venv/bin/python" --version
  echo "\$ cd /tmp/claude-1783/exp/m8 && PURBA_SEED=1 PURBA_PROTO_SEED=<mode> purba test_many.py, 5 runs per mode, alternating"
  echo "\$ PURBA_SEED=1 PURBA_PROTO_SEED=main purba test_many.py | tail -1"
  cd /tmp/claude-1783/exp/m8 && PURBA_SEED=1 PURBA_PROTO_SEED=main "$P" test_many.py 2>&1 | tail -1
  for _ in 1 2 3 4 5; do
    for m in main seed; do
      s=$(date +%s.%N)
      PURBA_SEED=1 PURBA_PROTO_SEED=$m "$P" test_many.py >/dev/null 2>&1
      e=$(date +%s.%N)
      echo "$m $s $e"
    done
  done | awk '{d=$3-$2; s[$1]+=d; n[$1]++; v[$1]=v[$1]" "sprintf("%.3f",d)} END {for (m in s) printf "%s: mean %.3f s over %d runs (%s)\n", m, s[m]/n[m], n[m], v[m]}' | sort
} > $O/m8.out 2>&1

{ for v in proto3.12 proto3.13; do
    py=/tmp/claude-1783/$v/bin/python
    echo "\$ $py -c 'import os, sys; print(sys.version.split()[0], hasattr(os, \"getrandom\"))'"
    "$py" -c 'import os, sys; print(sys.version.split()[0], hasattr(os, "getrandom"))'
  done
  echo "exp.sh runs purba from these two folders: $W/proto/1783/exp.sh L7-L8"
} > $O/getrandom.txt 2>&1
echo done
