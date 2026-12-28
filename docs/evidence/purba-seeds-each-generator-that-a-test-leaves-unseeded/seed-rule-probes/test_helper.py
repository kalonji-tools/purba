import random

from lib_helper import seed_everything

seed_everything(42)


def test_draw():
    assert random.randrange(1000) == -1
