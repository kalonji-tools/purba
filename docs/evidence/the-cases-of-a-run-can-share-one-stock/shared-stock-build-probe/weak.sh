#!/usr/bin/env bash
# weak.sh <purba>: two weak points of a shared stock. The fingerprint of `Random` never repeats. In the second run,
# `test_hangs` changes `Web` and hangs, after `test_before` took it. The file log.txt holds each start of `test_hangs`.
set -euo pipefail
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
export PYTHONDONTWRITEBYTECODE=1
mkdir "${work}/run"
cd "${work}/run"
echo '[tool.purba]' >pyproject.toml
cat >stocks.py <<'PY'
import uuid
from pathlib import Path

from purba import Fingerprints, Shared


class Random(Shared[str], Fingerprints[str]):
    def start(self) -> str:
        return "up"

    def stop(self, value: str, /) -> None:
        pass

    def fingerprint(self, value: str, /) -> object:
        return uuid.uuid4().hex


class Web(Shared[Path], Fingerprints[Path]):
    def start(self) -> Path:
        rows = Path("../rows.txt").resolve()
        rows.write_text("")
        return rows

    def stop(self, value: Path, /) -> None:
        value.unlink()

    def fingerprint(self, value: Path, /) -> object:
        return value.read_text()
PY
cat >test_random.py <<'PY'
from stocks import Random

from purba import use


def test_a(value: str = use(Random)) -> None:
    got = value
    assert got == "up"


def test_b(value: str = use(Random)) -> None:
    got = value
    assert got == "up"
PY
cat >test_hangs.py <<'PY'
import time
from pathlib import Path

from purba import use
from stocks import Web


def test_before(rows: Path = use(Web)) -> None:
    got = rows.read_text()
    assert got == ""


def test_hangs(rows: Path = use(Web)) -> None:
    with Path("../log.txt").open("a") as log:
        log.write("test_hangs starts\n")
    rows.write_text("x")
    time.sleep(20)
    got = rows.read_text()
    assert got == "x"


def test_after(rows: Path = use(Web)) -> None:
    got = rows.read_text()
    assert got == ""
PY
for module in test_random.py test_hangs.py; do
  echo "\$ purba ${module} --timeout 1s --random-seed 81"
  "$1" "${module}" --timeout 1s --random-seed 81 || echo "exit $?"
done
echo '$ cat ../log.txt'
cat ../log.txt
