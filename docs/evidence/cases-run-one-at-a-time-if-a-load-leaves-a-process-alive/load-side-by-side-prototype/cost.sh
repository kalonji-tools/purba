#!/usr/bin/env bash
# Wall time of 20 tests, sorted, one run at a time. Tests do no work.
set -u
R=/tmp/claude-1843-25340d; C=$R/cost; rm -rf "$C"; mkdir -p "$C/server" "$C/lock"
cp "$R/runs-all-venv-3.12.15/counter.py" "$C/" 2>/dev/null || cp "$R/runs-venv-3.12.15/counter.py" "$C/"
text=$(<"$R/scripts/server-module.txt")
text=${text//@PORT@/'FREE = socket.socket(); FREE.bind(("127.0.0.1", 0)); PORT = FREE.getsockname()[1]; FREE.close()'}
{ echo "${text//@OUT@/$C}"; for i in $(seq 20); do printf 'def test_%s():\n    got = hit()\n    assert got == 1\n' "$i"; done; } >"$C/server/test_load.py"
{ echo 'import multiprocessing'; echo 'LOCK = multiprocessing.Lock()'; for i in $(seq 20); do printf 'def test_%s():\n    got = 1\n    assert got == 1\n' "$i"; done; } >"$C/lock/test_load.py"
for f in server lock; do printf '[tool.purba]\n' >"$C/$f/pyproject.toml"; done
echo "$(date -u +%FT%TZ) · $(nproc) cores · load $(cut -d' ' -f1 /proc/loadavg)"
row() { # folder venv mode
  local n=4 side=(); [[ $3 = one ]] && n=1; [[ $3 = side ]] && side=(PURBA_PROTO_LOAD_SIDE=1)
  local all; all=$(for _ in $(seq "$4"); do s=$(date +%s%N); (cd "$C/$1" && env PURBA_PROTO_LOAD=each PURBA_PROTO_CASES=$n "${side[@]}" "$R/venv-$2/bin/purba" test_load.py >last.txt 2>&1); echo $((($(date +%s%N) - s) / 1000000)); done | sort -n | tr '\n' ' ')
  printf '%-7s %-8s %-6s %s ms   %s\n' "$1" "$2" "$3" "$all" "$(grep 'cases:' "$C/$1/last.txt")"
}
for m in alone side; do row server 3.12.15 $m 3; row lock 3.14.4 $m 3; done
row server 3.12.15 one 1; row lock 3.14.4 one 1
