import os

child = os.fork()
if child:
    os.waitpid(child, 0)


def test_one() -> None:
    assert 1 == 1


def test_two() -> None:
    assert 2 == 2
