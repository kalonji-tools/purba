import warnings

from app import warn_now


def test_test_edits() -> None:
    warnings.filters.insert(0, ("ignore", None, Warning, None, 0))
    got = warn_now()
    assert got == 1
