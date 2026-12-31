# purba: suppress-module[ignored-exception] the library leaves its shelf open


class Shelf:
    def __del__(self) -> None:
        raise RuntimeError("left open")


Shelf()


def test_one() -> None:
    size = len("ink")
    assert size == 3


def test_two() -> None:
    size = len("pen")
    assert size == 3
