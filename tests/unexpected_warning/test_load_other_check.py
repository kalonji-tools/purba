# purba: suppress-module[swallowed-raise] the module once swallowed a raise
import warnings

warnings.warn("loud", UserWarning)


def test_one() -> None:
    got = 1
    assert got == 1
