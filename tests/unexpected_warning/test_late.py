import atexit
import warnings


def late() -> None:
    warnings.warn("late", UserWarning)


def test_late() -> None:
    atexit.register(late)
    got = 1
    assert got == 1
