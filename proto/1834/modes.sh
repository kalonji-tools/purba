#!/usr/bin/env bash
# Runs the scenarios of probe.sh, probe2.sh and probe3.sh under each candidate
# of the prototype wheel. Writes modes/<candidate>.out beside this script.
set -u
here=$(cd "$(dirname "$0")" && pwd)
export V=${V:-/tmp/claude-1784-68dc11/venv-proto}
mkdir -p "$here/modes"
for mode in ${MODES:-main nothing share share-atexit-first each refuse}; do
  case $mode in
    share-atexit-first) export PURBA_PROTO_LOAD=share PURBA_PROTO_LOAD_ATEXIT=first ;;
    *) export PURBA_PROTO_LOAD=$mode; unset PURBA_PROTO_LOAD_ATEXIT ;;
  esac
  { echo "##### PURBA_PROTO_LOAD=$PURBA_PROTO_LOAD PURBA_PROTO_LOAD_ATEXIT=${PURBA_PROTO_LOAD_ATEXIT:-}"
    "$here/probe.sh"; "$here/probe2.sh"; "$here/probe3.sh"; } >"$here/modes/$mode.out" 2>&1
  echo "$mode done"
done
