#!/usr/bin/env bash
# term5.sh <venv> [name-pattern]: the scenarios of proto/1967/terminal, each in a terminal and a folder of its own
T=/tmp/claude-1967; P=~/purba.proto-1967-held-output/proto/1967; V=$1; W=${2:-.}
export PYTHONDONTWRITEBYTECODE=1 TERM=dumb PYTHON_COLORS=0
b=$T/venv-$V/bin/purba; rm -f "$T"/t5."$V".*
r() { local n=$1 k=$2 d; shift 2; [[ $n =~ $W ]] || return 0; d=$(mktemp -d); cp $P/terminal/*.py "$d/"; echo '[tool.purba]' > "$d/pyproject.toml"; (cd "$d" && HOME=$d $T/venv-other/bin/python $P/terminal.py 8 "$k" "$@") 2>&1 | sed "s#$d/##g" > "$T/t5.$V.$n"; rm -rf "$d"; }
r 1-stops c,c,c,c,c,c,c,c $b test_stops.py --random-seed 1 &
r 2-load c,c,c,c $b test_stops_in_the_load.py --random-seed 1 &
r 3-doctest "" $b test_runs_doctest.py --random-seed 1 &
r 4-second-interrupt "^C,^C" $b test_hangs.py --random-seed 1 &
r 5-stdout-is-a-file c,c,c,c,c,c sh -c "$b 'test_stops.py::test_breakpoint' > /tmp/claude-1967/out.$V; echo '--- the file:'; cat /tmp/claude-1967/out.$V" &
r 6-breakpoint-0 "" env PYTHONBREAKPOINT=0 $b test_stops.py::test_breakpoint --random-seed 1 &
r 7-no-terminal "" setsid --wait sh -c "$b test_stops.py::test_breakpoint --random-seed 1 </dev/null" &
r 9-own-hook "" env PYTHONBREAKPOINT=hooks.ask $b test_own_hook.py --random-seed 1 &
r 8-one-interrupt "^C" $b test_hangs_once.py --random-seed 1 &
wait
for f in $T/t5.$V.*; do echo "== ${f##*/t5."$V".}"; cat "$f"; done
