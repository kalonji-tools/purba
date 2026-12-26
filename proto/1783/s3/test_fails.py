import random


def test_fails() -> None:
    got = random.randrange(10**6)
    assert got == -1
