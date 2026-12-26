#!/usr/bin/env bash
# The speed block of final.sh alone, for a quiet machine.
set -uo pipefail
root=/tmp/claude-1812
B=$root/venv/bin/purba
P02=/tmp/claude-p-1802/venv-proto/bin/purba
MAIN=/tmp/claude-p-1802/venv-main/bin/purba
echo "load: $(cut -d" " -f1-3 /proc/loadavg)"
echo "## speed, median of 5"
med() { sort -n | sed -n 3p; }
t() { local label=$1 dir=$2; shift 2; printf '%-46s %6s ms\n' "$label" "$(for i in 1 2 3 4 5; do rm -f "$dir/rows.txt"; s=$(date +%s%N); (cd "$dir" && env PYTHONPATH=. "$@" > /dev/null 2>&1); echo $((($(date +%s%N) - s) / 1000000)); done | med)"; }
S=$root/work/speed
t "960 trivial · main" "$S/trivial" "$MAIN" .
t "960 trivial · 1802 commit N=4" "$S/trivial" PURBA_PROTO_CASES=4 "$P02" .
t "960 trivial · joint N=1" "$S/trivial" PURBA_PROTO_CASES=1 "$B" .
t "960 trivial · joint N=4 limit 10 s" "$S/trivial" PURBA_PROTO_CASES=4 PURBA_PROTO_LIMIT_MS=10000 "$B" .
t "960 trivial · joint N=16 limit 10 s" "$S/trivial" PURBA_PROTO_CASES=16 PURBA_PROTO_LIMIT_MS=10000 "$B" .
t "200 × 20 ms, 10% stock · main" "$S/stock10" "$MAIN" test_mix.py
t "200 × 20 ms, 10% stock · joint N=1" "$S/stock10" PURBA_PROTO_CASES=1 "$B" test_mix.py
t "200 × 20 ms, 10% stock · joint N=4" "$S/stock10" PURBA_PROTO_CASES=4 "$B" test_mix.py
t "200 × 20 ms, 10% stock · joint N=16" "$S/stock10" PURBA_PROTO_CASES=16 "$B" test_mix.py
t "240 sync, module imports asyncio · joint N=1" "$S/async" PURBA_PROTO_ASYNC=1 "$B" test_s2.py
t "240 async · joint N=1" "$S/async" PURBA_PROTO_ASYNC=1 "$B" test_a.py
t "240 async · joint N=4" "$S/async" PURBA_PROTO_ASYNC=1 PURBA_PROTO_CASES=4 "$B" test_a.py
echo "proto files left in /tmp: $(ls /tmp | grep -c '^purba-proto-')"
