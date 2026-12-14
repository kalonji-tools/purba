from purba import Checkpoints, Fingerprints, use


# Its restore puts nothing back.
class Rows(Checkpoints[list[int], int], Fingerprints[list[int]]):
    def open(self) -> list[int]:
        return []

    def checkpoint(self, value: list[int], /) -> int:
        return len(value)

    def restore(self, value: list[int], mark: int, /) -> None:
        pass

    def fingerprint(self, value: list[int], /) -> object:
        return list(value)


# purba: suppress[stock-left-changed] this case shows the departure
def test_suppressed(rows: list[int] = use(Rows)) -> None:
    rows.append(1)
    got = len(rows)
    assert got == 1
