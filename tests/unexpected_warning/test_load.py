import warnings

warnings.warn("loud", UserWarning)


def test_one() -> None:
    got = 1
    assert got == 1
