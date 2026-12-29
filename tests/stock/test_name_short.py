from pathlib import Path

from kept import Kept
from purba import use


def test_short(rows: Path = use(Kept)) -> None:
    got = rows.read_text()
    assert got == ""
