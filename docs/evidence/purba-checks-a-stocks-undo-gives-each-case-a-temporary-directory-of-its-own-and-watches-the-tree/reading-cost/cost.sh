#!/usr/bin/env bash
# cost.sh <venv of main> <venv of the build>: the wall time of a case whose one stock gives a number, a hash of 1 MB or 1,000 rows of SQLite as its fingerprint.
# Each file has 20 tests, of one expectation or of five. The two wheels run in turn, and each number is the median of nine runs.
set -uo pipefail
main=$(cd "$1" && pwd)/bin/purba build=$(cd "$2" && pwd)/bin/purba
folder=$(mktemp -d) && cd "$folder" || exit 1
printf '[tool.purba]\n' > pyproject.toml
for kind in number hash rows; do for n in 1 5; do
    cat > "test_${kind}_$n.py" <<PY
import hashlib, sqlite3
from pathlib import Path
from purba import Checkpoints, Fingerprints, use
BIG = Path("big.bin").resolve(); DB = Path("rows.db").resolve()
if not BIG.exists(): BIG.write_bytes(b"x" * 1_000_000)
if not DB.exists():
    db = sqlite3.connect(DB); db.execute("create table t (a, b)")
    db.executemany("insert into t values (?, ?)", [(i, str(i)) for i in range(1000)]); db.commit(); db.close()
class Stock(Checkpoints[Path, int], Fingerprints[Path]):
    def open(self): return DB
    def checkpoint(self, value, /): return 0
    def restore(self, value, mark, /): pass
    def fingerprint(self, value, /):
        if "$kind" == "number": return 1
        if "$kind" == "hash": return hashlib.sha256(BIG.read_bytes()).hexdigest()
        db = sqlite3.connect(value)
        try: return db.execute("select * from t order by a").fetchall()
        finally: db.close()
PY
    for t in $(seq 20); do
        printf '\ndef test_%s(stock: Path = use(Stock)) -> None:\n    got = [str(stock), 1, 2, 3, 4]\n\n    assert len(got) == 5\n' "$t"
        [ "$n" = 5 ] && for i in 1 2 3 4; do echo "    assert got[$i] == $i"; done
    done >> "test_${kind}_$n.py"
done; done
uptime | sed 's/.*load/load/'
for kind in number hash rows; do for n in 1 5; do
    for _ in 1 2 3 4 5 6 7 8 9; do for wheel in main build; do
        start=$(date +%s%N); "${!wheel}" "test_${kind}_$n.py" > last.txt 2>&1 || echo "failed: $wheel $kind $n"; end=$(date +%s%N)
        echo "$wheel $(((end - start) / 1000))"
    done; done > times
    grep failed times
    for wheel in main build; do grep "^$wheel" times | cut -d' ' -f2 | sort -n | sed -n 5p; done | paste -sd' ' |
        awk -v k="$kind" -v n="$n" '{ printf "%-7s %d expectations: main %.1f ms a case, the build %.1f ms, %+.1f ms\n", k, n, $1 / 20000, $2 / 20000, ($2 - $1) / 20000 }'
done; done
rm -r "$folder"
