#!/usr/bin/env bash
# After a run under each, the port of the server that purba ended is in TIME-WAIT.
set -u
V=${V:-/tmp/claude-1784-68dc11/venv-proto}
cd /tmp/claude-1784-68dc11/probe/runs2/later || exit 1
echo "\$ PURBA_PROTO_LOAD=each purba test_a_first.py"
PURBA_PROTO_LOAD=each "$V/bin/purba" test_a_first.py 2>&1 | sed "s#$V/bin/python#python#"
echo "\$ ss -tan | grep ':18205'"
ss -tan | grep ':18205' | awk '{print $1, $4, $5}'
