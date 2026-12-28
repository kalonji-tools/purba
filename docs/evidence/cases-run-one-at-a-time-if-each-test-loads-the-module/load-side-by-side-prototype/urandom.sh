#!/usr/bin/env bash
# A module whose load leaves only the descriptor of /dev/urandom, on a CPython
# without os.getrandom: 20 tests of 50 ms, the loads of the module and the median
# wall time of 5 runs, one run at a time. 3.12.15 has os.getrandom.
set -u
R=/tmp/claude-1857-25340d; C=$R/urandom; rm -rf "$C"; mkdir -p "$C"; printf '[tool.purba]\n' >"$C/pyproject.toml"
{ printf 'import random\nimport time\nwith open("loads.txt", "a") as _f:\n    _f.write("load\\n")\n'; for i in $(seq 20); do printf 'def test_%s():\n    time.sleep(0.05)\n    got = 1\n    assert got == 1\n' "$i"; done; } >"$C/test_load.py"
echo "$(date -u +%FT%TZ) · $(nproc) cores · load $(cut -d' ' -f1 /proc/loadavg)"
for v in 3.12.15 3.13.13 3.14.4; do for m in one alone side; do
  n=4; side=(); [[ $m = one ]] && n=1; [[ $m = side ]] && side=(PURBA_PROTO_LOAD_SIDE=1)
  all=$(for _ in 1 2 3 4 5; do rm -f "$C/loads.txt"; s=$(date +%s%N); (cd "$C" && env PURBA_PROTO_LOAD=each PURBA_PROTO_CASES=$n "${side[@]}" "$R/venv-$v/bin/purba" test_load.py >last.txt 2>&1); echo $((($(date +%s%N) - s) / 1000000)); done | sort -n | tr '\n' ' ')
  printf '%-8s %-6s %2s loads  median %5s ms  (%s) %s\n' "$v" "$m" "$(wc -l <"$C/loads.txt")" "$(cut -d' ' -f3 <<<"$all")" "$all" "$(grep 'cases:' "$C/last.txt")"
done; done
