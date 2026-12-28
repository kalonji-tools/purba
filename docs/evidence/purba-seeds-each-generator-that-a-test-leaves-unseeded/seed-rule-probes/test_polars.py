import random

import polars as pl
from purba import case, use


def polars_seed():
    pl.set_random_seed(random.getrandbits(32))


def shuffled():
    return pl.Series(range(1000)).shuffle().to_list()[0]


def test_bare():
    got = shuffled()
    assert got == -1


def test_seeded(ready):
    got = shuffled()
    assert got == -1


seeded = case(test_seeded, ready=use(polars_seed))
