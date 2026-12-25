#!/usr/bin/env bash
# Writes the grid of #1802 into the folder given as $1: one folder for each
# body, import and module count, each with 960 tests split evenly across its
# modules. Each test reads one expectation that holds, so no case replays.
#   body    trivial: nothing else; cpu: sums 500,000 numbers, 5 ms of CPU;
#           sleep: sleeps 5 ms.
#   imports main: the module imports only `time`; held: it also imports
#           inspect, typing and weakref, so the zygote holds what each test's
#           process imports after its fork on main (as #1799 would).
set -euo pipefail
dir=${1:?folder}
total=960
for body in trivial cpu sleep; do
  case $body in
    trivial) line='    got = 1\n' ;;
    # 500,000 items take 5 ms on this machine (timeit, best of 5); a loop
    # in Python would branch before the expectation, which purba refuses.
    cpu) line='    sum(range(500_000))\n    got = 1\n' ;;
    sleep) line='    time.sleep(0.005)\n    got = 1\n' ;;
  esac
  for imports in main held; do
    head='import time\n'
    [[ $imports == held ]] && head='import inspect\nimport time\nimport typing\nimport weakref\n'
    for m in 1 4 16; do
      d=$dir/$body-$imports-m$m
      rm -rf "$d" && mkdir -p "$d"
      printf '[tool.purba]\n' > "$d/pyproject.toml"
      per=$((total / m))
      for ((k = 0; k < m; k++)); do
        f=$(printf '%s/test_%02d.py' "$d" "$k")
        printf "$head\n\n" > "$f"
        for ((i = 0; i < per; i++)); do
          printf "def test_%d() -> None:\n${line}    assert got == 1\n\n\n" "$i" >> "$f"
        done
      done
    done
  done
done
