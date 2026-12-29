from pathlib import Path

from kept import Named
from purba import use


class Rows(Named):
    rows = "own.txt"


def test_own(rows: Path = use(Rows)) -> None:
    got = rows.read_text()
    assert got == ""
