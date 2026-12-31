#!/usr/bin/env bash
# load.sh <purba>: the text of a load under `passed-output`, and of a load that an interrupt lands in
purba=$1; d=$(mktemp -d); mkdir "$d/run"; cd "$d/run" || exit; echo '[tool.purba]' > pyproject.toml
printf 'print("of the load")\n\n\ndef test_one() -> None:\n    print("of the pass")\n    got = 1\n    assert got == 1\n' > test_quiet.py
printf 'import time\nfrom pathlib import Path\n\nprint("of the load")\nPath("../ready").touch()\ntime.sleep(20)\n\n\ndef test_one() -> None:\n    got = 1\n    assert got == 1\n' > test_waits.py
echo "== a load that passes, under --passed-output"; "$purba" --passed-output test_quiet.py; echo "[exit $?]"
for times in 1 2; do
  echo "== $times interrupt(s) in a load"; rm -f ../ready
  # A background job of bash ignores SIGINT, so Python puts the default back.
  "$(dirname "$purba")/python" -c 'import os, signal, sys; signal.signal(signal.SIGINT, signal.SIG_DFL); os.execv(sys.argv[1], sys.argv[1:])' "$purba" test_waits.py --random-seed 1 & pid=$!
  while [ ! -e ../ready ]; do sleep 0.05; done; sleep 0.1
  for _ in $(seq "$times"); do kill -INT "$pid"; sleep 0.02; done; wait "$pid"; echo "[exit $?]"
done
cd /; rm -rf "$d"
