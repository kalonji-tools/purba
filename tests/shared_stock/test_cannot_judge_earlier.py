from pathlib import Path

from purba import use
from stocks import KeptLate, land, plant


def test_plants(rows: Path = use(KeptLate)) -> None:
    plant("one")
    got = rows.name
    assert got == "rows.txt"


def test_lands() -> None:
    land("one")
    total = 1
    assert total == 1


def test_reads(rows: Path = use(KeptLate)) -> None:
    got = rows.read_text()
    assert got == ""
