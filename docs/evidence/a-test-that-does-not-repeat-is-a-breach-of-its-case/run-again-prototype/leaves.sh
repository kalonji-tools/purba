#!/usr/bin/env bash
# counts the rows that a test leaves in a file outside its temporary directory, one row for each run of its act
export PURBA=${PURBA:?}; d=$(mktemp -d); cd "$d" || exit 1; printf '[tool.purba]\n' > pyproject.toml
cat > test_row.py <<'P'
import threading
import uuid
from pathlib import Path

ROWS = Path(__file__).parent / "rows.txt"


def test_adds_a_row() -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    with ROWS.open("a") as rows:
        rows.write("row\n")
    got = uuid.uuid4().int % 2
    assert got >= 0
    assert got == 0
P
cat > test_row_ticks.py <<'P'
import threading
from pathlib import Path

ROWS = Path(__file__).parent / "rows.txt"


class Shelf:
    def __init__(self) -> None:
        self.count = 0

    def tick(self) -> int:
        self.count += 1
        return self.count


def test_adds_a_row() -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    with ROWS.open("a") as rows:
        rows.write("row\n")
    shelf = Shelf()
    assert shelf.tick() == 1
    assert shelf.tick() == 2
P
rows() { rm -f rows.txt; "$@" >/dev/null 2>&1; wc -l < rows.txt; }
echo "an expectation is the cause, rows: main $(rows "$PURBA" test_row_ticks.py), k=3 $(rows env PURBA_PROTO_TELL=again "$PURBA" test_row_ticks.py)"
for t in main again; do for _ in $(seq 40); do if [ $t = main ]; then rows "$PURBA" test_row.py; else rows env PURBA_PROTO_TELL=again "$PURBA" test_row.py; fi; done | sort -n | uniq -c | awk -v t=$t '{printf "a uuid4 is the cause, %s: %s runs left %s rows\n", t, $1, $2}'; done
rm -rf "$d"
