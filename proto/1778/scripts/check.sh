#!/usr/bin/env bash
# setup-only check: run a project's suite once plain and once with -n 4; prints tail + rough wall time
set -uo pipefail
p=$1; shift
cd "/tmp/claude-t2-1778/suites/$p"
P="/tmp/claude-t2-1778/venvs/$p/bin/python"
TIMEFORMAT="[$p %R s]"
for x in "" "-n 4"; do
  echo "--- $p '$x'"
  time { unshare -cn $P -m pytest -p no:cacheprovider -q $x "$@" > "/tmp/claude-t2-1778/raw/check-$p${x:+-n4}.log" 2>&1; echo "exit=$?"; }
  tail -n 3 "/tmp/claude-t2-1778/raw/check-$p${x:+-n4}.log"
done
uptime
