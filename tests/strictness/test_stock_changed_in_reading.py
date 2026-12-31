from purba import Fingerprints, Samples, use


class Rows(Samples[list[int]], Fingerprints[list[int]]):
    def sample(self) -> list[int]:
        return []

    def discard(self, value: list[int], /) -> None:
        pass

    def fingerprint(self, value: list[int], /) -> object:
        return list(value)


def test_refused(rows: list[int] = use(Rows)) -> None:
    rows.append(1)
    assert rows.pop() == 1
