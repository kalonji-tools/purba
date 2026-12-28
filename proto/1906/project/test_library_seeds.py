import random

import lib_seeds  # noqa: F401
from say import hold, say


def test_library_seeds() -> None:
    hold()
    got = say("a library calls random.seed(0)", "random", random.random())
    assert got != -1
    assert got != -2
