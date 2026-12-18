# purba: suppress-module[unexpected-warning] the module loads a library that warns
import warnings

warnings.warn("loud", UserWarning)


def test_one() -> None:
    got = 1
    assert got == 1


def test_two() -> None:
    got = 2
    assert got == 2
