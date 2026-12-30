import warnings

warnings.filters.insert(0, ("ignore", None, Warning, None, 0))


def test_one() -> None:
    got = 1
    assert got == 1
