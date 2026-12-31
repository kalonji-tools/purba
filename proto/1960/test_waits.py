"""A test, an input, and an undo that never end, beside tests that do."""

import time
from pathlib import Path

from own import Rows, SlowRows, slow_input
from purba import use


def test_ends() -> None:
    got = 1
    assert got == 1


def test_sleeps(rows: Path = use(Rows)) -> None:
    with rows.open("a") as file:
        file.write("left by test_sleeps\n")
    print("the test wrote this")
    time.sleep(300)
    assert rows.read_text() == "never"


def test_takes_the_rows_after_it(rows: Path = use(Rows)) -> None:
    got = rows.read_text()
    assert got == ""


def test_input(text: str = use(slow_input)) -> None:
    assert text == "never"


def test_undo(rows: Path = use(SlowRows)) -> None:
    got = rows.read_text()
    assert got == ""


def test_ends_too() -> None:
    got = 1
    assert got == 1
