"""Cases that the limit kills with a changed stock, then cases of that stock."""

import itertools
from pathlib import Path

from own import Rows, StuckRows
from purba import use


def test_changes_and_runs_c_code(rows: Path = use(Rows)) -> None:
    with rows.open("a") as file:
        file.write("left by the killed case\n")
    got = sum(itertools.repeat(1, 10**13))
    assert got == 1


def test_takes_the_rows(rows: Path = use(Rows)) -> None:
    got = rows.read_text()
    assert got == ""


def test_takes_nothing() -> None:
    got = 1
    assert got == 1


def test_undo_runs_c_code(rows: Path = use(StuckRows)) -> None:
    got = rows.read_text()
    assert got != "never"


def test_takes_the_stuck_rows(rows: Path = use(StuckRows)) -> None:
    got = rows.read_text()
    assert got != "never"
