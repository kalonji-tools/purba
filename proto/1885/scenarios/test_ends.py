"""CPython ignores an exception after the call of the test."""

import atexit

from purba import Checkpoints, Fingerprints, use


class Leaky:
    def __del__(self) -> None:
        raise RuntimeError("never closed")


class Drawer(Checkpoints[int, int], Fingerprints[int]):
    def open(self) -> int:
        return 0

    def checkpoint(self, value: int, /) -> int:
        return 0

    def restore(self, value: int, mark: int, /) -> None:
        Leaky()

    def fingerprint(self, value: int, /) -> object:
        return value


def save() -> None:
    raise LookupError("no file")


def later() -> int:
    atexit.register(save)
    return 1


def test_undo(n: int = use(Drawer)) -> None:
    got = n
    assert got == 0


def test_at_exit() -> None:
    got = later()
    assert got == 1


# purba: suppress[ignored-exception] the library saves nothing
def test_at_exit_suppressed() -> None:
    got = later()
    assert got == 1


def test_at_exit_fails() -> None:
    got = later()
    assert got == 2
