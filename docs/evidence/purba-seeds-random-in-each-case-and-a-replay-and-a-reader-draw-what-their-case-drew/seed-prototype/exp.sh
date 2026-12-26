#!/usr/bin/env bash
# Runs each scenario of the seed prototype under each mode, on the wheel of 718fdf2f.
# usage: exp.sh [runs]   (runs of each readings-differ count, default 20)
set -u
X=/tmp/claude-1783/exp
N=${1:-20}
P12=/tmp/claude-1783/proto3.12/bin/purba
P13=/tmp/claude-1783/proto3.13/bin/purba

run() { # purba dir file mode [seed] -> the run's stdout and stderr
  local p=$1 d=$2 f=$3 m=$4 s=${5:-}
  (cd "$X/$d" && if [[ -n $s ]]; then PURBA_SEED=$s PURBA_PROTO_SEED=$m "$p" "$f"; else
    env -u PURBA_SEED PURBA_PROTO_SEED="$m" "$p" "$f"; fi) 2>&1
}

differs() { # purba dir file mode -> runs of N with [readings-differ]
  local c=0 out
  for _ in $(seq 1 "$N"); do
    out=$(run "$1" "$2" "$3" "$4")
    [[ $out == *readings-differ* ]] && c=$((c + 1))
  done
  echo "$c of $N"
}

readings() { # the values after each "reading", and the seed line, joined
  run "$@" | sed -n 's/^ *reading *//p; s/^purba: seed /seed=/p' | tr '\n' ' '
}

for m in main keep seed; do
  echo "=== mode $m"
  echo "M1 replay, readings-differ (3.12):          $(differs "$P12" s1 test_replay.py "$m")"
  echo "M2 reader, readings-differ (3.12):          $(differs "$P12" s2 test_reader.py "$m")"
  echo "M3 no getrandom, readings-differ (3.13.13): $(differs "$P13" s5 test_plain.py "$m")"
  echo "M4 two runs, no seed given:                 [$(readings "$P12" s3 test_fails.py "$m")] [$(readings "$P12" s3 test_fails.py "$m")]"
  echo "M4 two runs, PURBA_SEED=42:                 [$(readings "$P12" s3 test_fails.py "$m" 42)] [$(readings "$P12" s3 test_fails.py "$m" 42)]"
  echo "M5 two cases, PURBA_SEED=42, twice:         [$(readings "$P12" s4 test_cases.py "$m" 42)] [$(readings "$P12" s4 test_cases.py "$m" 42)]"
  echo "M6 at load (AT_LOAD, OWN), PURBA_SEED=42:   [$(readings "$P12" s6 test_load.py "$m" 42)] [$(readings "$P12" s6 test_load.py "$m" 42)]"
  echo "M7 a test that seeds random itself:         $(run "$P12" s7 test_self.py "$m" | head -1)"
done

echo "=== M4 rerun from the printed seed (mode seed)"
first=$(run "$P12" s3 test_fails.py seed)
seed=$(sed -n 's/^purba: seed //p' <<<"$first")
echo "first:  $(sed -n 's/^ *reading *//p' <<<"$first") seed=$seed"
echo "again:  $(readings "$P12" s3 test_fails.py seed "$seed")"
