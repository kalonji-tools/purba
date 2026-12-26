#!/usr/bin/env bash
# On CPython 3.14 (forkserver), the child of a multiprocessing.Process whose target
# the test module defines: the last line of its traceback, and the run's summary.
set -u
V=${V:-/tmp/claude-1784-68dc11/venv-proto-314}
cd /tmp/claude-1784-68dc11/probe/py314/mp_nondaemon || exit 1
"$V/bin/python" -c 'import sys, multiprocessing; print(sys.version.split()[0], multiprocessing.get_start_method())'
for mode in main share each refuse; do
  echo "## PURBA_PROTO_LOAD=$mode"
  rm -f pids.txt
  PURBA_PROTO_LOAD=$mode timeout -s INT -k 5 15 "$V/bin/purba" test_mp_nondaemon.py 2>&1 | grep -E '^[A-Za-z]+Error|cases:'
  [[ -f pids.txt ]] && while read -r _ p; do kill -9 "$p" 2>/dev/null; done <pids.txt
done
