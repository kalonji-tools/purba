#!/usr/bin/env bash
# interrupt.sh <module> <wheel>: a Ctrl-C 2 s into the run, and how the run ends
B=/tmp/claude-1791-25340d; run=$(mktemp -d "$B/runs/int-$1-XXXXXX"); mkdir "$run/tree"; cp "$B"/evidence/scenarios/{pyproject.toml,again.py,"$1".py} "$run/tree/"; cd "$run/tree" || exit 2
SCEN_FLAG=$run/flag PATH="$B/venv-$2/bin:$PATH" PYTHONPATH="$run/tree" env --default-signal=INT purba "$1.py" > "$run/out" 2>&1 & p=$!
sleep 2; echo "--- $2  $1: $(wc -l < "$run/out") lines after 2 s, then one Ctrl-C"; t0=$(date +%s%N); kill -INT $p; wait $p; code=$?
echo "exit $code after $((($(date +%s%N) - t0) / 1000000)) ms"; grep -v -- --random-seed "$run/out"
