#!/usr/bin/env bash
# all.sh <tests folder> <name=python of a venv>...: the three probes on each purba, twice
set -u
here=$(cd "$(dirname "$0")" && pwd) tests=$1; shift
export PYTHONPATH=$here PYTHONDONTWRITEBYTECODE=1
unset PYTHONBREAKPOINT
first=${1#*=}
echo "######## waits"; "$first" "$here/waits.py"
for pair in "$@"; do
  for turn in 1 2; do
    for probe in ctrlz:guard atprompt:debugger; do
      out=$(mktemp -d); cp -R "$tests/${probe#*:}" "$out/run"
      echo "######## ${probe%:*}, ${pair%%=*}, run $turn"
      (cd "$out/run" && TMPDIR=$out "${pair#*=}" "$here/${probe%:*}.py" "$(dirname "${pair#*=}")/purba")
    done
  done
done
