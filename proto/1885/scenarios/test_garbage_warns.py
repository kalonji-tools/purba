import warnings


class Warny:
    def __init__(self) -> None:
        self.me = self

    def __del__(self) -> None:
        warnings.warn("the load left it", UserWarning, stacklevel=1)


Warny()


def test_does_little() -> None:
    size = len("ink")
    assert size == 3


def test_does_little_too() -> None:
    size = len("pen")
    assert size == 3
