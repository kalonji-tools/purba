"""Two tests that call the debugger, and one that sleeps."""

import time


def test_first() -> None:
    name = "first"
    breakpoint()
    assert name == "first"


def test_second() -> None:
    name = "second"
    breakpoint()
    assert name == "second"


def test_sleeps() -> None:
    time.sleep(300)
    got = 1
    assert got == 1
