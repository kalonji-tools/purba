from pathlib import Path

from purba import use
from stocks import Idle, Table, Web, add


def test_quiet(rows: Path = use(Web)) -> None:
    got = rows.read_text()
    assert got == ""


def test_adds(rows: Path = use(Web)) -> None:
    add(rows)
    got = rows.read_text()
    assert got == "x"


def test_undoes(rows: Path = use(Table)) -> None:
    add(rows)
    got = rows.read_text()
    assert got == "x"


def test_keeps(rows: Path = use(Idle)) -> None:
    add(rows)
    got = rows.read_text()
    assert got == "x"


# The test before it left Idle changed. So purba blocks this one, although Web starts anew.
def test_keeps_later(rows: Path = use(Idle)) -> None:
    got = rows.read_text()
    assert got == ""


def test_fails(rows: Path = use(Web)) -> None:
    add(rows)
    got = rows.read_text()
    assert got == "xx"


def test_reads(rows: Path = use(Web)) -> None:
    got = rows.read_text()
    assert got == ""
