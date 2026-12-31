import os

from debugger import in_case

held = os.open("../held", os.O_CREAT | os.O_RDONLY)
breakpoint()


def test_again() -> None:
    in_case()
    got = 3
    breakpoint()
    assert got == 3
    assert got < 50
