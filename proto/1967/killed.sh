#!/usr/bin/env bash
# killed.sh <purba>: a SIGKILL of purba, seen by a shell that reads `$(purba)`
purba=$1; d=$(mktemp -d); mkdir "$d/run"; cd "$d/run" || exit; echo '[tool.purba]' > pyproject.toml
cat > test_a.py <<'PY'
import time
from pathlib import Path

from purba import Checkpoints, Fingerprints, use


class Row(Checkpoints[Path, None], Fingerprints[Path]):
    def open(self) -> Path:
        return Path("../row")

    def checkpoint(self, value: Path, /) -> None:
        return None

    def restore(self, value: Path, checkpoint: None, /) -> None:
        time.sleep(1)
        value.write_text("clean")

    def fingerprint(self, value: Path, /) -> object:
        return value.exists() and value.read_text()


def test_hangs(row: Path = use(Row)) -> None:
    row.write_text("dirty")
    print("what the case wrote")
    Path("../ready").touch()
    time.sleep(60)
    assert row.read_text() == "dirty"
PY
( while [ ! -e ../ready ]; do sleep 0.05; done; pkill -KILL -o -f "$purba --random-seed 77" ) &
got=$("$purba" --random-seed 77 2>&1)
echo "the shell goes on, and the row is: $(cat ../row); it read: ${got:-nothing}"
sleep 2; echo "2 s later the row is: $(cat ../row)"
cd /; rm -rf "$d"
