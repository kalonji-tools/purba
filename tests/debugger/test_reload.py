import os

from debugger import trace

held = os.open("../held", os.O_CREAT | os.O_RDONLY)
trace()


def count() -> int:
    return 3


def test_reload() -> None:
    got = count()
    assert got == 3
    assert got < 50
