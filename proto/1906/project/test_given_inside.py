import random

import faker
import numpy as np
from purba import use
from say import hold, say


def seeded() -> str:
    np.random.seed(42)
    return "seeded"


def test_given_inside(numpy_is: str = use(seeded)) -> None:
    hold()
    random.seed(42)
    faker.Faker.seed(42)
    say("given inside", "random", random.random())
    say("given inside", "numpy's np.random", np.random.random())
    say("given inside", "Faker", faker.Faker().pyint(0, 10**6))
    got = numpy_is
    assert got != ""
    assert got != "x"
