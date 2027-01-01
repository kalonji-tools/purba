from pathlib import Path

from purba import use
from stocks import Kept, Once, add


def test_kept(rows: Path = use(Kept)) -> None:
    got = rows.read_text()
    assert got == ""


def test_kept_adds(rows: Path = use(Kept)) -> None:
    add(rows)
    got = rows.read_text()
    assert got == "x"


def test_kept_reads(rows: Path = use(Kept)) -> None:
    got = rows.read_text()
    assert got == ""


def test_once(rows: Path = use(Once)) -> None:
    got = rows.read_text()
    assert got == ""


def test_once_adds(rows: Path = use(Once)) -> None:
    add(rows)
    got = rows.read_text()
    assert got == "x"


def test_once_reads(rows: Path = use(Once)) -> None:
    got = rows.read_text()
    assert got == ""
