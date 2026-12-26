#!/usr/bin/env bash
# After run.sh: probe os.getrandom and the loads of s8 on uv's Pythons, with the wheel test:wheel built.
set -u
W=/home/snregales/Projects/kalonji-tools/purba.proto-1783-seed
O=/tmp/claude-1783/rerun
head="$(git -C "$W" rev-parse HEAD) ($(git -C "$W" status --short | wc -l) changed files)"
whl=$(ls "$W"/target/wheels/purba-*.whl)
for v in 3.12.15 3.13.13; do
  uv venv -q --clear --python "$v" "$O/v$v" && uv pip install -q --python "$O/v$v/bin/python" "$whl" || exit 1
done

{ echo "head: $head"
  echo "wheel: $whl, from the last test:wheel"
  for v in 3.12.15 3.13.13; do
    echo "\$ $O/v$v/bin/python -c 'import os, sys; print(sys.version.split()[0], hasattr(os, \"getrandom\"))'"
    "$O/v$v/bin/python" -c 'import os, sys; print(sys.version.split()[0], hasattr(os, "getrandom"))'
  done
} >> $O/getrandom.txt 2>&1

cd /tmp/claude-1783/exp/s8 || exit 1
{ echo "head: $head"
  echo "wheel: $whl, from the last test:wheel"
  echo "test_loads.py writes one line to \$DRAWS each time a process loads it, and holds two tests."
  for v in 3.12.15 3.13.13; do
    for m in main keep seed; do
      : > "$O/draws"
      echo "\$ DRAWS=$O/draws PURBA_SEED=1 PURBA_PROTO_SEED=$m $O/v$v/bin/purba test_loads.py | tail -1; wc -l < $O/draws"
      DRAWS=$O/draws PURBA_SEED=1 PURBA_PROTO_SEED=$m "$O/v$v/bin/purba" test_loads.py 2>&1 | tail -1
      wc -l < "$O/draws"
    done
  done
  rm -f "$O/draws"
} > $O/s8.out 2>&1
echo done
