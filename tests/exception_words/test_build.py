from purba import Fingerprints, Samples, use


class Shelf:
    def __init__(self) -> None:
        self.count = 0


def size() -> int:
    try:
        return Shelf().counts
    except AttributeError as error:
        error.add_note("a shelf keeps its count")
        raise


class Rack(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        try:
            return Shelf().counts
        except AttributeError as error:
            error.add_note("a rack holds one shelf")
            error.add_note("a shelf holds ten books\nand no more")
            raise

    def discard(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


def test_fixture(n: int = use(size)) -> None:
    got = n
    assert got == 0


def test_stock(n: int = use(Rack)) -> None:
    got = n
    assert got == 0
