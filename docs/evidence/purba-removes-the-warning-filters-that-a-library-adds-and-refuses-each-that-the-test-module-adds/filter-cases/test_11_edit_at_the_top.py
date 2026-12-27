import warnings

from app import warn_now

warnings.filters.insert(0, ("ignore", None, Warning, None, 0))


def test_after_the_edit() -> None:
    got = warn_now()
    assert got == 1
