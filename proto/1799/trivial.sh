#!/usr/bin/env bash
# trivial.sh <wheel.sh name>: which .pyc files each process of a run of 3 trivial tests opens, as step 4 of time-purba.sh measures it
here=$(cd "$(dirname "$0")" && pwd)
for v in 3.14 3.13 3.12; do (
  W=$(mktemp -d /tmp/claude-1799/triv-XXXX); mkdir $W/run; cd $W/run
  printf '[tool.purba]\n' >pyproject.toml
  for i in 1 2 3; do printf 'def test_%s():\n    got = %s\n    assert got == %s\n\n\n' $i $i $i; done >test_six.py
  P=/tmp/claude-1799/venv-$1-$v/bin/purba
  $P >/dev/null   # writes each .pyc
  timeout 60 strace -f -qq -e trace=openat,clone,clone3,fork,vfork -o $W/trace $P >$W/out
  { echo "== $v: $(tail -1 $W/out)"; /tmp/claude-1799/venv-main-3.14/bin/python -I $here/opens.py $W/trace; } >$W/res; cat $W/res ) & done; wait
