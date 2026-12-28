#!/usr/bin/env bash
# Wall time of 20 tests that do no work, one run at a time, the median of 5.
#   none = the load leaves nothing | loop = an event loop | heavy = a loop, and a
#   load of 200 ms, as a module that imports a large library
set -u
R=/tmp/claude-1857-25340d; V=$R/venv-3.12.15; C=$R/cost; rm -rf "$C"
make() { # folder, top level
  mkdir -p "$C/$1"; printf '[tool.purba]\n' >"$C/$1/pyproject.toml"
  { printf '%s\n' "$2"; for i in $(seq 20); do printf 'def test_%s():\n    got = 1\n    assert got == 1\n' "$i"; done; } >"$C/$1/test_load.py"
}
make none 'import asyncio'
make loop $'import asyncio\nLOOP = asyncio.new_event_loop()'
make heavy $'import asyncio, time\ntime.sleep(0.2)\nLOOP = asyncio.new_event_loop()'
echo "$(date -u +%FT%TZ) · $(nproc) cores · load $(cut -d' ' -f1 /proc/loadavg)"
for f in none loop heavy; do for m in one alone side; do
  n=4; side=(); [[ $m = one ]] && n=1; [[ $m = side ]] && side=(PURBA_PROTO_LOAD_SIDE=1)
  all=$(for _ in 1 2 3 4 5; do s=$(date +%s%N); (cd "$C/$f" && env PURBA_PROTO_LOAD=each PURBA_PROTO_CASES=$n "${side[@]}" "$V/bin/purba" test_load.py >last.txt 2>&1); echo $((($(date +%s%N) - s) / 1000000)); done | sort -n | tr '\n' ' ')
  printf '%-6s %-6s median %5s ms  (%s)  %s\n' "$f" "$m" "$(cut -d' ' -f3 <<<"$all")" "$all" "$(grep 'cases:' "$C/$f/last.txt")"
done; done
