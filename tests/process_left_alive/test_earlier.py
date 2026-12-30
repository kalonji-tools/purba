import atexit

from processes import leave


def test_leaves_one_after_the_check() -> None:
    atexit.register(leave, "sleep", "20")
    got = 1 + 1
    assert got == 2


def test_leaves_none() -> None:
    got = 1 + 1
    assert got == 2
