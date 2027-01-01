#!/usr/bin/env bash
# one.sh <i> <venv> <seconds>: one run on `run/`, whose left process lives <seconds>. Prints how long purba took, in seconds.
here=$(cd "$(dirname "$0")" && pwd) d=$(mktemp -d /tmp/claude-1973/z-XXXXXX)
cp -r "$here/run" "$d/run"; cd "$d/run" || exit 1
printf '[tool.purba]\n' >pyproject.toml; sed -i "s/time.sleep(6)/time.sleep($3)/" leave.py
s=$(date +%s%N); "/tmp/claude-1973/venv-$2-3.14/bin/purba" --random-seed 81 test_held.py >out 2>&1; t=$((($(date +%s%N) - s) / 1000000000))
kill "$(cat ../held)" 2>/dev/null
echo "$2, the left process lives $3 s: purba took $t s; $(sed -n 2p out)"
