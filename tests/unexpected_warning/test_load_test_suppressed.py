import warnings

warnings.warn("loud", UserWarning)


# purba: suppress[unexpected-warning] a warning of the test, not of the load
def test_one() -> None:
    got = 1
    assert got == 1
