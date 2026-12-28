import time


def test_quick() -> None:
    got = 1
    assert got == 1


def test_first() -> None:
    name = "first"
    breakpoint()
    assert name == "first"


def test_fails() -> None:
    time.sleep(0.5)
    got = 1
    assert got == 2


def test_second() -> None:
    name = "second"
    time.sleep(0.2)
    breakpoint()
    assert name == "second"
