# A file that the load leaves open makes each test load the module again.
import os

held = os.open("../held", os.O_CREAT | os.O_RDONLY)
breakpoint()


def test_one() -> None:
    got = 1
    assert got == 1


def test_two() -> None:
    got = 2
    assert got == 2
