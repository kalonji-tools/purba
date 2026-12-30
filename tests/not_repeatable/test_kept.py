import warnings

from runs import count, replayed


def test_one() -> None:
    runs = count("one")
    replayed()
    assert runs == 1


def test_raises() -> None:
    runs = count("raises")
    replayed()
    assert runs > 0
    assert runs == 1
    assert int("x" * runs) == 1


def test_warns() -> None:
    runs = count("warns")
    replayed()
    warnings.warn("old", stacklevel=1)
    assert runs > 0
    assert runs == 1
