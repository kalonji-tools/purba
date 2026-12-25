#!/usr/bin/env bash
# Times six pytest suites: plain pytest and pytest-xdist -n 1, 2, 4, 16, 22.
# hyperfine: 1 warmup + 3 runs per configuration, failures tolerated (-i).
#
# Estimated total run time: about 33 minutes (likely range 25-45).
#   Basis: setup check runs on 2026-12-25, taken while a Rust build loaded the machine.
#   Plain wall s: networkx 77, pydantic 23, attrs 5.2, rich 3.8, click 3.3, jinja2 1.5.
#   -n 4 wall s:  networkx 40, pydantic 17, attrs 3.8, rich 2.9, click 3.3, jinja2 1.2.
#   -n 1/2/16/22 are extrapolated from those two points.
#   Each configuration runs 4 times: networkx ~19 min, pydantic ~8 min, other four ~5.5 min.
#   The estimate is under 60 minutes, so no warmup and no configuration is dropped.
#
# Every run is inside `unshare -cn` (no network, same uid), as the check runs were.
set -euo pipefail

ROOT=/tmp/claude-t2-1778
RAW=${RAW:-$ROOT/raw}
mkdir -p "$RAW"

PROJECTS=(click jinja2 attrs rich pydantic networkx)
CONFIGS=(plain n1 n2 n4 n16 n22)

# Per-project pytest arguments, after the common ones.
declare -A EXTRA=(
  [click]=""
  [jinja2]=""
  [attrs]=""
  [rich]=""
  # tests/pydantic_core is a symlink to the Rust workspace member's tests; their ids hold
  # memory addresses, so xdist workers collect different ids and the run errors.
  [pydantic]="--ignore=tests/pydantic_core"
  # the project's own CI command (pixi task test-default), without -n auto and --durations
  [networkx]="--doctest-modules --pyargs networkx"
)
# pydantic: tests/test_migration.py ids follow set order; xdist needs the same order in every worker.
declare -A SEED=([pydantic]=0)

cmd_for() { # <project> <config>
  local p=$1 c=$2 x=""
  [[ $c == plain ]] || x="-n ${c#n}"
  echo "env PYTHONHASHSEED=${SEED[$p]:-random} unshare -cn $ROOT/venvs/$p/bin/python -m pytest -p no:cacheprovider -q $x ${EXTRA[$p]}"
}

{
  echo "date: $(date -u +%FT%TZ)"
  echo "nproc: $(nproc)"
  echo "cpu: $(lscpu | sed -n 's/^Model name: *//p')"
  echo "kernel: $(uname -srm)"
  echo "loadavg at start: $(cut -d' ' -f1-3 /proc/loadavg)"
  echo "$(hyperfine --version)"
  for p in "${PROJECTS[@]}"; do
    d=$ROOT/suites/$p
    echo "$p: tags=[$(git -C "$d" tag --points-at HEAD | tr '\n' ' ')] sha=$(git -C "$d" rev-parse HEAD)"
    echo "$p: $("$ROOT/venvs/$p/bin/python" -I -c 'import sys, sysconfig, importlib.metadata as m; print("python", sys.version.split()[0], "free-threaded" if sysconfig.get_config_var("Py_GIL_DISABLED") else "gil", "| pytest", m.version("pytest"), "| pytest-xdist", m.version("pytest-xdist"))')"
    echo "$p: cwd=$d command=$(cmd_for "$p" plain) [+ -n N]"
  done
} > "$RAW/machine.txt"
cat "$RAW/machine.txt"

for p in "${PROJECTS[@]}"; do
  cd "$ROOT/suites/$p"
  for c in "${CONFIGS[@]}"; do
    hyperfine -N --warmup 1 --runs 3 -i \
      --command-name "$p-$c" \
      --output "$RAW/$p-$c.out" \
      --export-json "$RAW/$p-$c.json" \
      "$(cmd_for "$p" "$c")"
    # the .out file holds the last run's stdout; keep its tail (pass/fail counts) as the .log
    tail -n 25 "$RAW/$p-$c.out" > "$RAW/$p-$c.log"
  done
done
echo "done: $(date -u +%FT%TZ)" >> "$RAW/machine.txt"
