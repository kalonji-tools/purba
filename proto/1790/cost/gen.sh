#!/usr/bin/env bash
# gen.sh: for each kind of fingerprint, 20 tests of one expectation and 20 of five
for kind in number hash rows; do for n in 1 5; do
  f=test_${kind}_$n.py
  cat > "$f" <<PY
import hashlib, os, sqlite3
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
        kind = "$kind"
        if kind == "number": return 1
        if kind == "hash": return hashlib.sha256(BIG.read_bytes()).hexdigest()
        db = sqlite3.connect(value)
        try: return db.execute("select * from t order by a").fetchall()
        finally: db.close()
PY
  for t in $(seq 20); do
    printf '\ndef test_%s(stock: Path = use(Stock)) -> None:\n    got = [str(stock), 1, 2, 3, 4]\n\n    assert len(got) == 5\n' "$t"
    [ "$n" = 5 ] && for i in 1 2 3 4; do echo "    assert got[$i] == $i"; done
  done >> "$f"
done; done
