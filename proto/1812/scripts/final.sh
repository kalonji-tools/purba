#!/usr/bin/env bash
# Every probe of the joint prototype, on the wheel built from one commit.
set -uo pipefail
root=/tmp/claude-1812
B=$root/venv/bin/purba
P02=/tmp/claude-p-1802/venv-proto/bin/purba
MAIN=/tmp/claude-p-1802/venv-main/bin/purba
echo "head $(git -C /home/snregales/Projects/kalonji-tools/purba.proto-1812-joint rev-parse --short HEAD) · $(date -u +%FT%TZ) · $(nproc) cores"
cd "$root/work/joint"
echo "## mixed folder (sync, async, 5 hangs; limit 1000 ms, grace 500 ms): distinct outputs over 3 runs each at N = 1 4 16"
for n in 1 4 16; do for i in 1 2 3; do PURBA_PROTO_ASYNC=1 PURBA_PROTO_LIMIT_MS=1000 PURBA_PROTO_GRACE_MS=500 PURBA_PROTO_CASES=$n "$B" test_mixed.py > "$root/raw/final-mixed-n$n-$i.out" 2>&1; done; done
cat "$root"/raw/final-mixed-n*-*.out | sort | uniq -c | sort -rn | head -0
for f in "$root"/raw/final-mixed-n*-*.out; do sha1sum < "$f"; done | sort | uniq -c
cat "$root/raw/final-mixed-n4-1.out"
rm -rf "$root/marks"; PURBA_PROTO_ASYNC=1 PURBA_PROTO_LIMIT_MS=1000 PURBA_PROTO_GRACE_MS=500 PURBA_PROTO_CASES=4 "$B" test_mixed.py > /dev/null 2>&1
sleep 0.3; echo "undo marks after the hangs: $(ls "$root/marks" | tr '\n' ' ') · sleep 61/62 left 0.3 s later: $(pgrep -f "sleep 6[12]" | wc -l)"
echo "## stock folder (main's tests/stock), 20 runs each"
cd "$root/work/stock/tests/stock"
for n in 1 4 16; do echo "N=$n: $(for i in $(seq 1 20); do PYTHONPATH=. PURBA_PROTO_CASES=$n "$B" 'test_leak.py | test_through.py | test_twin.py' 2>&1 | grep 'cases:'; done | sort | uniq -c | tr -s ' ' | tr '\n' ';')"; done
echo "1802 commit N=4: $(for i in $(seq 1 20); do PYTHONPATH=. PURBA_PROTO_CASES=4 "$P02" 'test_leak.py | test_through.py | test_twin.py' 2>&1 | grep 'cases:'; done | sort | uniq -c | tr -s ' ' | tr '\n' ';')"
echo "## output (4 tests print 3 lines 20 ms apart), N=4 screen = N=1 screen?"
cd "$root/work/output"
cmp -s <(PURBA_PROTO_CASES=4 "$B" test_print.py 2>&1) <(PURBA_PROTO_CASES=1 "$B" test_print.py 2>&1) && echo "joint: same" || echo "joint: differs"
cmp -s <(PURBA_PROTO_CASES=4 "$P02" test_print.py 2>&1) <(PURBA_PROTO_CASES=1 "$P02" test_print.py 2>&1) && echo "1802 commit: same" || echo "1802 commit: differs"
echo "## interrupts"
bash "$root/scripts/interrupt.sh" 2>/dev/null | grep '^=='
bash "$root/scripts/second.sh" | sed 's/^/second interrupt, deaf tests: /'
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
