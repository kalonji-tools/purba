import random


def test_self_seeded() -> None:
    random.seed(5)
    got = random.randrange(10**6)
    assert got == 653159
