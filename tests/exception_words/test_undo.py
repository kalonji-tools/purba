from purba import Checkpoints, Fingerprints, use


class Shelf:
    def __init__(self) -> None:
        self.count = 0


class Drawer(Checkpoints[int, int], Fingerprints[int]):
    def open(self) -> int:
        return 0

    def checkpoint(self, value: int, /) -> int:
        return 0

    def restore(self, value: int, mark: int, /) -> None:
        try:
            Shelf().counts
        except AttributeError as error:
            error.add_note("a drawer puts its shelf back")
            raise

    def fingerprint(self, value: int, /) -> object:
        return value


class Lamp(Checkpoints[int, int], Fingerprints[int]):
    restored = False

    def open(self) -> int:
        return 0

    def checkpoint(self, value: int, /) -> int:
        return 0

    def restore(self, value: int, mark: int, /) -> None:
        self.restored = True

    def fingerprint(self, value: int, /) -> object:
        if not self.restored:
            return value
        try:
            return Shelf().counts
        except AttributeError as error:
            error.add_note("a lamp counts after restore")
            raise


def test_drawer(n: int = use(Drawer)) -> None:
    got = n
    assert got == 0


def test_lamp(n: int = use(Lamp)) -> None:
    got = n
    assert got == 0
