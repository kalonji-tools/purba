import sys
import time


def spent():
    start = time.perf_counter()
    import numpy
    import scipy.stats

    return (time.perf_counter() - start) * 1e3


def test_imports():
    got = spent()
    sys.stderr.write(f"{got:.0f} ms numpy + scipy.stats\n")
    assert isinstance(got, float)
