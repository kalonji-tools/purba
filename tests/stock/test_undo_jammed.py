from pathlib import Path

from purba import use
from stocks import Jammed, Server


def test_jammed(url: str = use(Server), rows: Path = use(Jammed)) -> None:
    got = rows.read_text()
    assert got == ""


def test_later(rows: Path = use(Jammed)) -> None:
    Path("../later").touch()
    got = rows.read_text()
    assert got == ""
