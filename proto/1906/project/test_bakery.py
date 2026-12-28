from lib_bakery import random_gen
from say import hold, say


def test_bakery() -> None:
    hold()
    got = say("bakery", "model_bakery", random_gen.gen_integer(0, 10**6))
    assert got != -1
    assert got != -2
