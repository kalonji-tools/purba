import os

os.fork()


def test_one() -> None:
    assert 1 == 1


def test_two() -> None:
    assert 2 == 2
