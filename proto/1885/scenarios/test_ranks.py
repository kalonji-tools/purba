"""What the line of a case is when something else happens in it too."""

import sys


class Leaky:
    def __init__(self, name: str) -> None:
        self.name = name

    def __del__(self) -> None:
        raise RuntimeError(f"{self.name} was never closed")


def drop(name: str) -> int:
    Leaky(name)
    return len(name)


def drop_and_raise(name: str) -> int:
    Leaky(name)
    raise LookupError(name)


def test_own_raise() -> None:
    size = drop_and_raise("ink")
    assert size == 3


def test_does_not_hold() -> None:
    size = drop("ink")
    assert size == 4


def test_two() -> None:
    size = drop("ink")
    size += drop("pen")
    assert size == 6


def test_twice_the_same() -> None:
    size = 0
    for _ in range(2):
        size += drop("ink")
    assert size == 6


# purba: known_failure[the size is wrong]
def test_known_failure() -> None:
    size = drop("ink")
    assert size == 4


# purba: suppress[ignored-exception] the library drops it
def test_suppressed() -> None:
    size = drop("ink")
    assert size == 3


# purba: suppress[ignored-exception] the library drops it
def test_nothing_to_suppress() -> None:
    size = len("ink")
    assert size == 3


def test_in_a_reading() -> None:
    name = "ink"
    assert drop(name) == 3


def test_three_expectations() -> None:
    size = drop("ink")
    assert size == 3
    assert size != 4
    assert size < 5


def test_drops_to_the_end() -> None:
    held = Leaky("ink")
    assert held.name == "ink"


def test_a_cycle() -> None:
    held = Leaky("ink")
    held.name = held  # type: ignore[assignment]
    size = sys.getsizeof(held)
    del held
    assert size > 0
