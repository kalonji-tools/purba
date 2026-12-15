from purba import Fingerprints, Samples, use


class Sized(Samples[int], Fingerprints[int]):
    def __init__(self, size: int = 1) -> None:
        self.size = size

    def sample(self) -> int:
        return self.size

    def discard(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


# purba: suppress[stock-parameter-set] this case shows the departure
def test_suppressed(size: int = use(Sized, size=3)) -> None:
    got = size
    assert got == 3
