"""Where CPython ignores an exception, away from a line of the test."""

import threading
from collections.abc import Iterator
from contextlib import contextmanager

from purba import use


class Leaky:
    def __init__(self, name: str) -> None:
        self.name = name

    def __del__(self) -> None:
        raise RuntimeError(f"{self.name} was never closed")


def drop() -> None:
    Leaky("ink")


def shelf() -> list[str]:
    Leaky("shelf")
    return ["ink"]


@contextmanager
def desk() -> Iterator[list[str]]:
    yield ["pen"]
    Leaky("desk")


def test_in_a_thread() -> None:
    thread = threading.Thread(target=drop)
    thread.start()
    thread.join()
    lives = thread.is_alive()
    assert lives == False  # noqa: E712


def test_in_a_fixture(names: list[str] = use(shelf)) -> None:
    size = len(names)
    assert size == 1


def test_in_a_with() -> None:
    with desk() as names:
        size = len(names)
    assert size == 1
