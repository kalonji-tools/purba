import random
import uuid

import factory.random
import faker
import numpy as np
from purba import case, use
from say import hold, say

TOP = random.Random()
TOP_42 = random.Random(42)
RNG = np.random.default_rng()
STATE = np.random.RandomState()
FAKE = faker.Faker()
AT_LOAD = random.random()
NUMPY_AT_LOAD = np.random.random()


def build() -> random.Random:
    return random.Random()


def test_draws(tag: str, made: random.Random) -> None:
    hold()
    label = f"{__name__} {tag}"
    say(label, "random", random.random())
    say(label, "numpy's np.random", np.random.random())
    say(label, "Faker", FAKE.pyint(0, 10**6))
    say(label, "factory_boy", factory.random.randgen.random())
    say(label, "Random() at the top", TOP.random())
    say(label, "Random(42) at the top", TOP_42.random())
    say(label, "default_rng() at the top", RNG.random())
    say(label, "RandomState() at the top", STATE.random())
    say(label, "a draw of random at the top", AT_LOAD)
    say(label, "a draw of numpy at the top", NUMPY_AT_LOAD)
    say(label, "Random() in a fixture", made.random())
    say(label, "Random() in the test", random.Random().random())
    say(label, "default_rng() in the test", np.random.default_rng().random())
    say(label, "Faker() in the test", faker.Faker().pyint(0, 10**6))
    say(label, "uuid4()", uuid.uuid4().hex)
    got = tag
    assert got != "a"
    assert got != "b"


first = case(test_draws, tag="first", made=use(build))
second = case(test_draws, tag="second", made=use(build))
