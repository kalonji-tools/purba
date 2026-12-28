import random

import faker
import numpy as np
from say import say

FAKE = faker.Faker()
TOP = random.Random()


# No thread is alive, so a fork of the case reads each later expectation alone.
def test_reader() -> None:
    got = [0, 1]
    assert got != []
    assert say("reader", "random", random.random()) != 2
    assert say("reader", "numpy's np.random", np.random.random()) != 2
    assert say("reader", "Faker", FAKE.pyint(0, 10**6)) != -1
    assert say("reader", "Random() at the top", TOP.random()) != 2
    assert say("reader", "Random() in the test", random.Random().random()) != 2
    assert say("reader", "default_rng() in the test", np.random.default_rng().random()) != 2
