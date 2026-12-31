import time
from pathlib import Path

from own import Rows, catches, slow_input
from purba import use


def test_sleeps(rows: Path = use(Rows)) -> None:
    rows.write_text("left by test_sleeps")
    time.sleep(60)
    assert rows.read_text() == "left by test_sleeps"


def test_takes_the_rows(rows: Path = use(Rows)) -> None:
    assert rows.read_text() == ""


def test_input(text: str = use(slow_input)) -> None:
    assert text == "built"


def test_catches() -> None:
    assert catches() == "caught"


def test_computes() -> None:
    n = 0
    # The ask can come at each line of the loop, so the loop has one.
    while n >= 0: n += 1
    assert n == -1


def test_ends() -> None:
    assert 1 == 1
