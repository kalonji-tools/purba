#!/usr/bin/env bash
# edges.sh <venv>: lines at the edges of the rule, at 4 cases at once
set -u
P=$1/bin T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
run() { mkdir "$T/$1"; cd "$T/$1" || exit 1; echo '[tool.purba]' >pyproject.toml; cat >test_it.py; echo "######## $1"; }
show() { "$P/purba" --cases-at-once 4 --random-seed 1 test_it.py 2>&1 | grep -vE '^(rerun|--random)'; }

run cases-with-names <<'PY'
from pathlib import Path

from purba import case


def test_label(item: str) -> None:
    Path(f"{item}.txt").write_text(item)
    size = len(item)
    assert size == 3


mug = case(test_label, item="mug")
cup = case(test_label, item="cup")


def test_plain() -> None:
    assert 1 + 1 == 2
PY
show

run a-later-test-replaces-the-file <<'PY'
import os, time
from pathlib import Path


def test_makes() -> None:
    Path("prices.json").write_text("{}")
    assert 1 + 1 == 2


def test_waits_1() -> None:
    time.sleep(0.05)
    assert 1 + 1 == 2


def test_waits_2() -> None:
    time.sleep(0.05)
    assert 1 + 1 == 2


def test_waits_3() -> None:
    time.sleep(0.05)
    assert 1 + 1 == 2


def test_replaces() -> None:
    time.sleep(0.2)
    Path("new.tmp").write_text("{1}")
    os.replace("new.tmp", "prices.json")
    assert 1 + 1 == 2
PY
show

run another-program-writes-all-the-time <<'PY'
import time


def test_a() -> None:
    time.sleep(0.03)
    assert 1 + 1 == 2


def test_b() -> None:
    time.sleep(0.03)
    assert 1 + 1 == 2
PY
"$P/python" - <<'PY' &
import pathlib, time
end = time.monotonic() + 1.5
i = 0
while time.monotonic() < end:
    pathlib.Path(f"f{i:05}").write_text("x"); i += 1; time.sleep(0.0001)
PY
sleep 0.1; show | cut -c1-240; wait

run a-folder-alone <<'PY'
from pathlib import Path


def test_a() -> None:
    Path("empty").mkdir()
    assert 1 + 1 == 2


def test_b() -> None:
    assert 1 + 1 == 2
PY
show
