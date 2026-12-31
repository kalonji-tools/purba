import json
import threading
from collections.abc import Iterator
from contextlib import contextmanager

from purba import Checkpoints, Fingerprints, use


class Shelf:
    def __init__(self, name: str) -> None:
        self.name = name

    def __del__(self) -> None:
        raise RuntimeError(f"{self.name} left open")


class Reader:
    def __del__(self) -> None:
        json.loads("{")


def shelf() -> int:
    Shelf("shelf")
    return 1


@contextmanager
def desk() -> Iterator[int]:
    yield 1
    Shelf("desk")


class Drawer(Checkpoints[int, int], Fingerprints[int]):
    def open(self) -> int:
        return 0

    def checkpoint(self, value: int, /) -> int:
        return 0

    def restore(self, value: int, mark: int, /) -> None:
        Shelf("drawer")

    def fingerprint(self, value: int, /) -> object:
        return value


def test_in_a_fixture(size: int = use(shelf)) -> None:
    got = size
    assert got == 1


def test_in_an_undo(size: int = use(Drawer)) -> None:
    got = size
    assert got == 0


def test_in_a_with() -> None:
    with desk() as size:
        got = size
    assert got == 1


def test_in_a_thread() -> None:
    thread = threading.Thread(target=Shelf, args=("thread",))
    thread.start()
    thread.join()
    got = 1
    assert got == 1


def test_as_the_call_ends() -> None:
    held = Shelf("held")
    assert held.name == "held"


def test_in_the_standard_library() -> None:
    Reader()
    got = 1
    assert got == 1


def pen() -> int:
    held = Shelf("pen")
    return len(held.name)


class Chest(Drawer):
    def restore(self, value: int, mark: int, /) -> None:
        held = Shelf("chest")
        held.name = "chest"


def test_as_a_fixture_returns(size: int = use(pen)) -> None:
    got = size
    assert got == 3


def test_as_an_undo_returns(size: int = use(Chest)) -> None:
    got = size
    assert got == 0
