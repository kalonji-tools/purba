"""The code under test."""

import warnings
from contextlib import contextmanager


def warn_now():
    warnings.warn("now", UserWarning, stacklevel=2)
    return 1


def lazy_numpy():
    import numpy

    return int(numpy.int64(3))


def matrix():
    import numpy

    return numpy.matrix([[1, 2]]).tolist()


def matrix_after_scipy():
    import numpy
    import scipy.sparse

    return numpy.matrix([[1, 2]]).tolist()


def scoped():
    """Hides a warning for its own block alone, and imports inside the block."""
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        import hides

        warn_now()
        return hides.noisy()


def turn_off():
    """Adds a filter when it is called, and keeps it."""
    warnings.simplefilter("ignore")
    return 1


@contextmanager
def quiet():
    """Holds a filter open for the block of its caller."""
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        yield


def edit():
    """Edits the list by hand when it is called, and keeps the edit."""
    warnings.filters.insert(0, ("ignore", None, Warning, None, 0))
    return 1
