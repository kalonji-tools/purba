from processes import leave
from purba import Checkpoints, Fingerprints, use

leave("sleep", "20")


class Drawer(Checkpoints[list[int], None], Fingerprints[list[int]]):
    def open(self) -> list[int]:
        return []

    def checkpoint(self, value: list[int], /) -> None:
        return None

    def restore(self, value: list[int], saved: None, /) -> None:
        return None

    def fingerprint(self, value: list[int], /) -> object:
        return tuple(value)


def test_changes(drawer: list[int] = use(Drawer)) -> None:
    drawer.append(1)
    got = len(drawer)
    assert got == 1


def test_takes(drawer: list[int] = use(Drawer)) -> None:
    got = len(drawer)
    assert got == 0
