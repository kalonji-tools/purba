import copy
import inspect
import pickle
import random
import secrets


class Counts(random.Random):
    seeds: list = []

    def seed(self, a=None, version=2):
        type(self).seeds.append(a)
        super().seed(a, version)


class OwnState(random.Random):
    def __init__(self):
        self.value = 1

    def random(self):
        return 0.5


def test_a_subclass_with_its_own_seed() -> None:
    made = Counts()
    given = Counts(5)
    got = (Counts.seeds, given.random() == random.Random(5).random(), type(made.random()).__name__)
    assert got == ([None, 5], True, "float")


def test_a_subclass_with_its_own_random() -> None:
    got = OwnState().random()
    assert got == 0.5


def test_system_random() -> None:
    system = random.SystemRandom()
    system.seed(5)
    got = (len(secrets.token_hex(4)), system.random() == system.random())
    assert got == (8, False)


def test_a_copy_draws_what_the_first_draws() -> None:
    made = random.Random()
    pickled = pickle.loads(pickle.dumps(made))
    copied = copy.copy(made)
    drawn = made.random()
    got = (pickled.random() == drawn, copied.random() == drawn)
    assert got == (True, True)


def test_the_signature() -> None:
    got = (str(inspect.signature(random.Random.seed)), random.Random.seed.__name__)
    assert got == ("(self, a=None, version=2)", "seed")


def test_a_wrong_seed_raises() -> None:
    got = ""
    try:
        random.Random([1])
    except TypeError:
        got = "TypeError"
    assert got == "TypeError"
