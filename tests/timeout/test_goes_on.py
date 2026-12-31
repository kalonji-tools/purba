from pathlib import Path

from own import Rows, goes_on
from purba import use


def test_goes_on(rows: Path = use(Rows)) -> None:
    rows.write_text("left by test_goes_on")
    assert goes_on() == 1


def test_takes_the_rows(rows: Path = use(Rows)) -> None:
    assert rows.read_text() == ""


def test_ends() -> None:
    assert 1 == 1
