#!/usr/bin/env bash
# scenarios.sh <name of a wheel.sh venv>: runs each scenario in a folder of its own, all at once, and writes raw/<name>.txt
set -u
here=$(cd "$(dirname "$0")" && pwd) venv=/tmp/claude-1973/venv-$1-3.14 W=$(mktemp -d /tmp/claude-1973/sc-XXXX)
export PATH=$venv/bin:$PATH here TERM=dumb fault=${venv/venv-/venv-fault-}/bin/purba
mkdir -p "$here/raw"
# scene <name> <module> <code>: <code> runs in the folder that holds <module>, and $LOG is the order log
scene() {
  mkdir -p "$W/$1/run"
  printf '[tool.purba]\n' >"$W/$1/run/pyproject.toml"
  cp "$here/scenarios/$2" "$W/$1/run/"
  (cd "$W/$1/run" && bash -c "$3" >"$here/raw/$1.txt" 2>&1) &
}
run='r() { echo "\$ purba $*"; purba --random-seed 81 "$@"; echo "-- exit $?"; }; '
scene speed test_wait.py "$run"'for n in 1 4 16; do time r --cases-at-once $n; done'
scene alone test_order.py "$run"'for n in 1 4; do rm -f ../order.log made.txt; r --cases-at-once $n; "$here/overlap.sh" ../order.log; done'
scene turns test_turns.py '. "$here/terminal.sh"; for n in 1 8; do echo "== $n at once"; PAUSE=0.4 typing "c c c c c c" purba --random-seed 81 --cases-at-once $n test_turns.py; done'
scene interrupt test_sleep.py 'python "$here/sig.py" INT 0.8 purba --random-seed 81 --cases-at-once 4 test_sleep.py'
scene second-interrupt test_slow.py 'python "$here/sig.py" INT,INT 0.8,1.5 purba --random-seed 81 --cases-at-once 4 test_slow.py'
scene interrupt-at-the-prompt test_wait3.py 'python "$here/ctrlc.py" purba --random-seed 81 --cases-at-once 4 test_wait3.py'
scene refused-write test_pipe.py 'python "$here/reader.py" purba --random-seed 81 --cases-at-once 3 test_pipe.py; echo "-- files that the cases wrote:"; command ls | grep -vE "py$|toml"'
scene internal-error test_pipe.py "$run"'PURBA_FAULT=assert; export PURBA_FAULT; purba() { "$fault" "$@"; }; r --cases-at-once 3 test_pipe.py; echo "== stdout closes after one line"; python "$here/reader.py" "$fault" --random-seed 81 --cases-at-once 3 test_pipe.py'
scene limits test_hang.py "$run"'time r --cases-at-once 5 --timeout 2s test_hang.py'
scene reload test_reload.py "$run"'r --cases-at-once 3 test_reload.py; "$here/overlap.sh" ../reload.log'
scene big test_big.py 'for n in 1 6; do purba --random-seed 81 --cases-at-once $n test_big.py | grep -v "^rerun" >../big.$n; wc -c <../big.$n; done; cmp ../big.1 ../big.6 && echo "the same bytes"'
scene descriptors test_many.py 'for l in 256 1024; do for n in 30 60 200 400; do (ulimit -n $l; purba --random-seed 81 --cases-at-once $n >../o 2>&1; echo "$l descriptors, $n at once: exit $?: $(grep -E "error|cases:" ../o | head -2 | tr "\n" " ")"); done; done'
scene zygote-dies test_die.py "$run"'for n in 1 4; do r --cases-at-once $n; done'
scene killed test_undo.py 'python "$here/sig.py" KILL 1 purba --random-seed 81 --cases-at-once 4 test_undo.py; echo "-- files that the cases wrote:"; command ls | grep -vE "py$|toml" | tr "\n" " "'
scene limit-at-the-prompt test_turns.py '. "$here/terminal.sh"; PAUSE=1.5 typing "c c c c c c" purba --random-seed 81 --cases-at-once 8 --timeout 1s test_turns.py'
scene refused-inputs test_refused.py "$run"'for n in 1 8; do rm -f ../order.log; r --cases-at-once $n; "$here/overlap.sh" ../order.log; done'
scene under-pdb test_order.py 'n=$(grep -n "assert waits(.a.)" test_order.py | cut -d: -f1); for c in "p 1" "b $PWD/test_order.py:$n, False"; do rm -f ../order.log made.txt; echo "== pdb starts purba, and its first command, before continue, is: ${c//$PWD\//}"; python -m pdb -c "$c" -c continue "$(command -v purba)" --random-seed 81 --cases-at-once 4 test_order.py </dev/null | grep -E "cases:"; "$here/overlap.sh" ../order.log; done'
wait
grep -l 'Traceback\|internal error' "$here"/raw/*.txt
echo "done: $W"
