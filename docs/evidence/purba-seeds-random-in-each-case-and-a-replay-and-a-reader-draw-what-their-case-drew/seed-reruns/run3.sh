#!/usr/bin/env bash
# After run2.sh: does a reader draw what its case drew from uuid4 and from Faker's shared generator?
set -u
W=/home/snregales/Projects/kalonji-tools/purba.proto-1783-seed
O=/tmp/claude-1783/rerun
X=/tmp/claude-1783/exp
N=20
head="$(git -C "$W" rev-parse HEAD) ($(git -C "$W" status --short | wc -l) changed files)"
whl=$(ls "$W"/target/wheels/purba-*.whl)
PY=$O/v3.12.15/bin/python
P=$O/v3.12.15/bin/purba
uv pip install -q --python "$PY" faker==40.83.0 || exit 1

differs() { # dir file mode -> runs of N with [readings-differ]
  local c=0 out
  for _ in $(seq 1 "$N"); do
    out=$(cd "$X/$1" && PURBA_SEED=3 PURBA_PROTO_SEED=$3 "$P" "$2" 2>&1)
    [[ $out == *readings-differ* ]] && c=$((c + 1))
  done
  echo "$c of $N"
}

{ echo "head: $head"
  echo "wheel: $whl, from the last test:wheel"
  echo "\$ $PY -c 'import sys, faker; print(sys.version.split()[0], faker.VERSION)'"
  "$PY" -c 'import sys, faker; print(sys.version.split()[0], faker.VERSION)'
  echo "each count: runs of $N of \`cd <dir> && PURBA_SEED=3 PURBA_PROTO_SEED=<mode> purba <file>\` whose output holds readings-differ"
  echo "one run, mode seed, r4:"
  (cd "$X/r4" && PURBA_SEED=3 PURBA_PROTO_SEED=seed "$P" test_uuid_reader.py 2>&1)
  for m in main seed; do
    echo "r4 uuid4 in a reader, mode $m: readings-differ $(differs r4 test_uuid_reader.py "$m")"
  done
  for m in main seed; do
    echo "r5 Faker's shared generator in a reader, mode $m: readings-differ $(differs r5 test_faker_reader.py "$m")"
  done
  echo "control, s2 random in a reader, mode seed: readings-differ $(differs s2 test_reader.py seed)"
} > $O/reader.out 2>&1
echo done
