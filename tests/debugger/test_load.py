import os

from debugger import in_case, trace

trace()


def count() -> int:
    return 3


def test_load() -> None:
    in_case()
    held = os.open("../held", os.O_CREAT | os.O_RDONLY)
    got = count()
    assert got == 3
    assert count() < 50
    assert held > 2
