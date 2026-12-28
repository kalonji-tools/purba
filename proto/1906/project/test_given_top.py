import random

import factory.random
import faker
import numpy as np
from say import hold, say

random.seed(42)
np.random.seed(42)
factory.random.reseed_random(42)
faker.Faker.seed(42)
FAKE = faker.Faker()


def test_given_top() -> None:
    hold()
    say("given at the top", "random", random.random())
    say("given at the top", "numpy's np.random", np.random.random())
    say("given at the top", "factory_boy", factory.random.randgen.random())
    got = say("given at the top", "Faker", FAKE.pyint(0, 10**6))
    assert got != -1
    assert got != -2
