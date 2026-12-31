import os

held = os.open("../held", os.O_CREAT | os.O_RDONLY)
breakpoint()


def test_one() -> None:
    assert 1 == 1


def test_two() -> None:
    breakpoint()
    assert 1 == 1
