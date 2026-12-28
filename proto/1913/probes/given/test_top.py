import random

import numpy as np
from purba import case

rng = np.random.default_rng()
plain = random.Random()


def test_numpy(n):
    drawn = int(rng.integers(0, 1000))
    assert drawn == n


def test_python(n):
    drawn = plain.randrange(1000)
    assert drawn == n


numpy_one = case(test_numpy, n=-1)
numpy_two = case(test_numpy, n=-2)
python_one = case(test_python, n=-1)
python_two = case(test_python, n=-2)
