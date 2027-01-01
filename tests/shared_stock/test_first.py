from pathlib import Path

from purba import use
from stocks import Web, log


def test_one(rows: Path = use(Web)) -> None:
    log("test_one")
    got = rows.read_text()
    assert got == ""


def test_plain() -> None:
    log("test_plain")
    total = 1
    assert total == 1


def test_two(rows: Path = use(Web)) -> None:
    log("test_two")
    got = rows.read_text()
    assert got == ""
