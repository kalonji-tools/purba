class Shelf:
    def __del__(self) -> None:
        raise RuntimeError("left open")


Shelf()


def test_one() -> None:
    size = len("ink")
    assert size == 3
