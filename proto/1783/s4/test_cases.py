import random

from purba import case


def test_draw(tag: str) -> None:
    got = random.randrange(10**6)
    assert got == -1


first = case(test_draw, tag="first")
second = case(test_draw, tag="second")
