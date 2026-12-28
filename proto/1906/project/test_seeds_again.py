import random

import numpy as np
from say import hold, say


def test_seeds_again() -> None:
    hold()
    random.seed()
    np.random.seed()
    say("random.seed() in the test", "random", random.random())
    got = say("np.random.seed() in the test", "numpy's np.random", np.random.random())
    assert got != 2
    assert got != 3
