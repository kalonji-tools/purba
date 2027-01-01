#!/usr/bin/env bash
# all3.sh <name=python of a venv>...: one Ctrl-C at the prompt of pdb, without purba and with it, three times
set -u
here=$(cd "$(dirname "$0")" && pwd)
unset PYTHONBREAKPOINT
first=${1#*=}
for turn in 1 2 3; do
  (cd "$(mktemp -d)" && echo "######## a plain Python, run $turn" && echo 'breakpoint()' >plain.py &&
    "$first" "$here/ctrlc.py" "$first" plain.py)
  for pair in "$@"; do
    (cd "$(mktemp -d)" && echo "######## ${pair%%=*}, run $turn" && printf '[tool.purba]\n' >pyproject.toml &&
      printf '%s\n' 'def test_one() -> None:' '    breakpoint()' >test_prompt.py &&
      "${pair#*=}" "$here/ctrlc.py" "$(dirname "${pair#*=}")/purba" test_prompt.py)
  done
done
