class Shelf:
    def __init__(self, name: str) -> None:
        self.name = name

    def __del__(self) -> None:
        raise RuntimeError(f"{self.name} left open")


def count(name: str) -> int:
    Shelf(name)
    return len(name)


def fill(name: str) -> int:
    Shelf(name)
    raise LookupError(name)


def test_holds() -> None:
    size = count("ink")
    assert size == 3
    assert size != 4


def test_does_not_hold() -> None:
    size = count("ink")
    assert size == 4


# purba: known_failure[the shop rounds down]
def test_known_failure() -> None:
    size = count("ink")
    assert size == 4


def test_raises() -> None:
    size = fill("ink")
    assert size == 3


def test_two() -> None:
    size = count("ink")
    size += count("pen")
    assert size == 6


def test_twice_the_same() -> None:
    size = 0
    for _ in range(2):
        size += count("ink")
    assert size == 6


def test_in_an_expectation() -> None:
    name = "ink"
    assert count(name) == 3
