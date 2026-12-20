import warnings

from purba import Checkpoints, Fingerprints, use


def made() -> int:
    warnings.warn("made", UserWarning)
    return 1


class Drawer(Checkpoints[int, int], Fingerprints[int]):
    def open(self) -> int:
        return 0

    def checkpoint(self, value: int, /) -> int:
        return 0

    def restore(self, value: int, mark: int, /) -> None:
        warnings.warn("put back", UserWarning)

    def fingerprint(self, value: int, /) -> object:
        return value


def retire() -> int:
    warnings.warn("old", DeprecationWarning)
    return 1


def test_fixture(n: int = use(made)) -> None:
    got = n
    assert got == 1


def test_undo(n: int = use(Drawer)) -> None:
    got = n
    assert got == 0


def test_act() -> None:
    got = retire()
    assert got == 1


def test_quiet() -> None:
    got = 1
    assert got == 1
