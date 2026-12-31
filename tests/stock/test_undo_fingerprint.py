from pathlib import Path

from purba import use
from stocks import Blind, Server


def test_blind(url: str = use(Server), rows: Path = use(Blind)) -> None:
    got = rows.read_text()
    assert got == ""


def test_later(rows: Path = use(Blind)) -> None:
    Path("../later").touch()
    got = rows.read_text()
    assert got == ""


def test_plain() -> None:
    total = 1
    assert total == 1
