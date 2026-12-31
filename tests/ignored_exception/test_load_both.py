import warnings


class Shelf:
    def __del__(self) -> None:
        raise RuntimeError("left open")


Shelf()
warnings.warn("old", stacklevel=1)


def test_one() -> None:
    size = len("ink")
    assert size == 3
