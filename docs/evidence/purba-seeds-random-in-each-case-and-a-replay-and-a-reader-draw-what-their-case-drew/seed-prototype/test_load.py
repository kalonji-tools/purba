import random

AT_LOAD = random.randrange(10**6)
OWN = random.Random()


def test_at_load() -> None:
    got = (AT_LOAD, OWN.randrange(10**6))
    assert got == (-1, -1)
