import time
from pathlib import Path

from purba import use
from stocks import SLOW, SLOW_START, Web, land, plant


def test_plants(rows: Path = use(Web)) -> None:
    plant("one")
    got = rows.name
    assert got == "rows.txt"


def test_quick(rows: Path = use(Web)) -> None:
    got = rows.name
    assert got == "rows.txt"


def test_lands(rows: Path = use(Web)) -> None:
    land("one")
    got = rows.name
    assert got == "rows.txt"


def test_lands_with_no_stock() -> None:
    land("one")
    total = 1
    assert total == 1


def test_plants_again(rows: Path = use(Web)) -> None:
    plant("two")
    got = rows.name
    assert got == "rows.txt"


def test_lands_again(rows: Path = use(Web)) -> None:
    land("two")
    got = rows.name
    assert got == "rows.txt"


# Its second run takes longer than the row took to show after the first one.
def test_plants_slowly(rows: Path = use(Web)) -> None:
    time.sleep(3 * SLOW_START.exists())
    SLOW.touch()
    SLOW_START.touch()
    got = rows.name
    assert got == "rows.txt"


# The row of the test before it lands as it sleeps.
def test_sleeps(rows: Path = use(Web)) -> None:
    time.sleep(2)
    got = rows.name
    assert got == "rows.txt"


def test_plants_the_end(rows: Path = use(Web)) -> None:
    plant("end")
    got = rows.name
    assert got == "rows.txt"


def test_lands_the_end(rows: Path = use(Web)) -> None:
    land("end")
    got = rows.name
    assert got == "rows.txt"


def test_reads(rows: Path = use(Web)) -> None:
    got = rows.read_text()
    assert got == ""
