from pathlib import Path

from purba import use
from stocks import Web, add, land


def test_lands(rows: Path = use(Web)) -> None:
    land("one")
    got = rows.name
    assert got == "rows.txt"


# A test of test_late.py has this name too, and this one changes Web at once. So a run of it
# would blame that other test. No query names it.
def test_plants(rows: Path = use(Web)) -> None:
    add(rows)
    got = rows.read_text()
    assert got == "x"


def test_reads(rows: Path = use(Web)) -> None:
    got = rows.read_text()
    assert got == ""
