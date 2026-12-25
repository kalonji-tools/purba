#!/usr/bin/env bash
# Writes the modules that time purba's cost of a case, into the folder given as $1.
#   test_trivial_<N>.py : N tests, each with one expectation that holds.
#   test_warm_<N>.py    : the same tests, but the module imports the standard
#                         modules that each test's process imports on main
#                         (inspect, typing, weakref and what they pull in), so
#                         the zygote holds them before it forks.
#   test_three_<N>.py   : N tests, each with 3 expectations that hold: the
#                         test's process forks once to read each later one alone.
#   test_thread_<N>.py  : N tests, each starts a thread and has 1 expectation:
#                         no later expectation, so no replay.
#   test_replay_<N>.py  : N tests, each with a thread alive at its first of 3
#                         expectations, so 2 replays read the later ones alone.
set -euo pipefail
dir=${1:?folder}
mkdir -p "$dir"
printf '[tool.purba]\n' > "$dir/pyproject.toml"
body='def test_%d() -> None:\n    got = 1\n    assert got == 1\n\n\n'
thread='    threading.Thread(target=threading.Event().wait, daemon=True).start()\n'
for n in 10 100 1000; do
  : > "$dir/test_trivial_$n.py"
  printf 'import inspect\nimport typing\nimport weakref\n\n\n' > "$dir/test_warm_$n.py"
  for ((i = 0; i < n; i++)); do
    printf "$body" "$i" >> "$dir/test_trivial_$n.py"
    printf "$body" "$i" >> "$dir/test_warm_$n.py"
  done
done
for n in 10 100; do
  : > "$dir/test_three_$n.py"
  for ((i = 0; i < n; i++)); do
    printf 'def test_%d() -> None:\n    got = 1\n    assert got == 1\n    assert got == 1\n    assert got == 1\n\n\n' "$i" >> "$dir/test_three_$n.py"
  done
  printf 'import threading\n\n\n' > "$dir/test_thread_$n.py"
  printf 'import threading\n\n\n' > "$dir/test_replay_$n.py"
  for ((i = 0; i < n; i++)); do
    printf "def test_%d() -> None:\n${thread}    got = 1\n    assert got == 1\n\n\n" "$i" >> "$dir/test_thread_$n.py"
    printf "def test_%d() -> None:\n${thread}    got = 1\n    assert got == 1\n    assert got == 1\n    assert got == 1\n\n\n" "$i" >> "$dir/test_replay_$n.py"
  done
done
