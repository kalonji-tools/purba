#!/usr/bin/env bash
# Faker and uuid4 under modes main and seed, on the wheel of 718fdf2f, CPython 3.12.15, Faker 40.83.0.
# usage: extra.sh [runs]   (runs of each readings-differ count, default 20)
set -u
X=$(cd "$(dirname "$0")" && pwd)
N=${1:-20}
P=/tmp/claude-1783/proto3.12/bin/purba

differs() { # dir file mode -> runs of N with [readings-differ]
  local c=0 out
  for _ in $(seq 1 "$N"); do
    out=$(cd "$X/$1" && PURBA_SEED=3 PURBA_PROTO_SEED=$3 "$P" "$2" 2>&1)
    [[ $out == *readings-differ* ]] && c=$((c + 1))
  done
  echo "$c of $N"
}

echo "r1 a module that builds Faker() loads, mode seed: $(cd "$X/r1" && PURBA_SEED=3 PURBA_PROTO_SEED=seed "$P" test_faker.py 2>&1 | tail -1)"
for m in main seed; do
  echo "r3 Faker's shared generator in a replay, mode $m: readings-differ $(differs r3 test_faker_replay.py "$m")"
done
echo "r2 uuid4 in a replay, mode seed: readings-differ $(differs r2 test_uuid.py seed)"
