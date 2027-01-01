#!/usr/bin/env bash
# all2.sh <tests folder> <name=python of a venv>...
set -u
here=$(cd "$(dirname "$0")" && pwd) tests=$1; shift
export PYTHONPATH=$here PYTHONDONTWRITEBYTECODE=1
unset PYTHONBREAKPOINT
first=${1#*=}
echo "######## waits2"; "$first" "$here/waits2.py"
new() { out=$(mktemp -d); mkdir "$out/run"; cd "$out/run" || exit; export TMPDIR=$out; echo "######## $*"; }
for how in 1 2; do
  for turn in 1 2; do
    (new "a plain Python at the prompt, $how SIGTERM, run $turn"
      printf '%s\n' 'import os, signal, struck' 'def stop(*_): raise KeyboardInterrupt' \
        'signal.signal(signal.SIGTERM, stop)' 'strike = lambda: struck.strike(os.getpid())' \
        'breakpoint()' 'print("after the prompt")' >plain.py
      "$first" "$here/prompt.py" "$how" "$first" plain.py)
    for pair in "$@"; do
      (new "${pair%%=*} at the prompt, $how SIGTERM, run $turn"
        printf '[tool.purba]\n' >pyproject.toml
        printf '%s\n' 'import os, struck' 'PURBA = os.getppid()' 'def strike() -> None:' \
          '    struck.strike(PURBA)' 'def test_one() -> None:' '    breakpoint()' >test_prompt.py
        "${pair#*=}" "$here/prompt.py" "$how" "$(dirname "${pair#*=}")/purba" test_prompt.py)
    done
  done
done
for pair in "$@"; do
  for turn in 1 2; do
    (new "ctrlz, ${pair%%=*}, run $turn"; cp -R "$tests/guard/." .
      "${pair#*=}" "$here/ctrlz.py" "$(dirname "${pair#*=}")/purba" | grep 'the undo started')
  done
done
