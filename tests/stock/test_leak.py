from pathlib import Path

from purba import use
from stocks import Leaky


def table(rows: Path = use(Leaky)) -> Path:
    return rows


def test_leak(rows: Path = use(Leaky)) -> None:
    rows.write_text("a\n")
    got = rows.read_text()
    assert got == "a\n"


def test_later(rows: Path = use(Leaky)) -> None:
    Path("../later").touch()
    got = rows.read_text()
    assert got == ""


def test_via(rows: Path = use(table)) -> None:
    Path("../via").touch()
    got = rows.read_text()
    assert got == ""


def test_plain() -> None:
    total = 1
    assert total == 1
