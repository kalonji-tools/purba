import numpy as np


def test_draw():
    drawn = int(np.random.default_rng().integers(0, 1000))
    assert drawn == -1
