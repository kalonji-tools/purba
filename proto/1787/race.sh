#!/usr/bin/env bash
# race.sh <runs> <venv>...: runs each forking load <runs> times on each venv, 10 at a time, and counts
# the kind of each run: what the module's line and the test's line said, and the exit code.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd) runs=$1; shift
out=$(mktemp -d "$here/race-XXXX"); export here out
for venv in "$@"; do for m in ${MODULES:-test_fork test_child_raises test_parent_raises test_waits test_waits_raises test_exits_late}; do
  for ((i = 0; i < runs; i++)); do echo "$venv $m $i"; done; done; done |
  xargs -P 10 -L1 sh -c '
    d=$out/$1-$2-$3; mkdir -p "$d"; cp -r "$here/fork/." "$d"; cd "$d" || exit
    timeout -k 1 20 /tmp/claude-1787/venv-$1/bin/purba $2.py >screen 2>&1; code=$?
    case $(grep -v " blocked: " screen | head -1) in
      *"::"*" project error: "*) kind="error on the test";;
      *" project error: "*) kind="error on the module";;
      *" passed"*) kind=passed;;
      *) kind=other;;
    esac
    echo "$2 $1: $kind, exit $code"' sh | sort | uniq -c
