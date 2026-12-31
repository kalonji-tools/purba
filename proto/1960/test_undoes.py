"""A test that ends before the limit, and an undo that is still at work when it passes."""

from pathlib import Path

from own import LateRows, pause
from purba import use


def test_ends_and_undoes_late(rows: Path = use(LateRows)) -> None:
    with rows.open("a") as file:
        file.write("left by the first case\n")
    pause(0.6)
    assert rows.read_text() == "left by the first case\n"


def test_takes_the_rows(rows: Path = use(LateRows)) -> None:
    got = rows.read_text()
    assert got == ""
