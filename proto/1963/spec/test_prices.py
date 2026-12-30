import numpy as np


def test_the_mean_of_two_prices():
    got = np.mean([2.0, 4.0])
    assert got == 3.0
