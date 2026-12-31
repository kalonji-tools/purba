from purba import Fingerprints, Samples, use


class Rows(Samples[list[int]], Fingerprints[list[int]]):
    def sample(self) -> list[int]:
        return []

    def discard(self, value: list[int], /) -> None:
        pass

    def fingerprint(self, value: list[int], /) -> object:
        return list(value)


# purba: suppress[stock-changed-in-reading] this case shows the departure
def test_suppressed(rows: list[int] = use(Rows)) -> None:
    rows.append(1)
    assert rows.pop() == 1
