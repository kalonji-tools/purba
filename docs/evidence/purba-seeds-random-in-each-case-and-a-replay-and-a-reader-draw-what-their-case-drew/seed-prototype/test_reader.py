import random


# A reader reads the second expectation alone, and its reading draws.
def test_reader() -> None:
    got = [0, 1]
    assert got != []
    assert random.choice(got) == 0
