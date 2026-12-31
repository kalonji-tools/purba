from typing import Never

from purba import Checkpoints, Fingerprints, use


class Shelf:
    size = 3

    def __del__(self) -> None:
        raise RuntimeError("left open")


class Shop(Checkpoints[Shelf, int], Fingerprints[Shelf]):
    def open(self) -> Shelf:
        return Shelf()

    def checkpoint(self, value: Shelf, /) -> int:
        return value.size

    def restore(self, value: Shelf, mark: int, /) -> None:
        value.size = mark

    def fingerprint(self, value: Shelf, /) -> object:
        return value.size


def test_of_a_class(shelf: Shelf = use(Shelf)) -> None:
    got = shelf.size
    assert got == 3


def test_of_a_stock(shelf: Shelf = use(Shop)) -> None:
    got = shelf.size
    assert got == 3


# purba: suppress[ignored-exception] the library never closes a shelf
def test_suppressed(shelf: Shelf = use(Shelf)) -> None:
    got = shelf.size
    assert got == 3


def test_raises(shelf: Shelf = use(Shelf)) -> Never:
    raise LookupError(shelf.size)


def stops(shelf: Shelf = use(Shelf)) -> Never:
    raise LookupError(shelf.size)


def test_not_built(got: int = use(stops)) -> None:
    assert got == 3
