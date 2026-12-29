from pathlib import Path

from purba import Fingerprints, Samples, use
from stocks import Blind, log


class Late(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        log("Late.sample")
        raise OSError("down")

    def discard(self, value: int, /) -> None:
        log("Late.discard")

    def fingerprint(self, value: int, /) -> object:
        return value


# The build stops at Late, so purba undoes Blind, whose fingerprint then raises.
def test_stops(rows: Path = use(Blind), n: int = use(Late)) -> None:
    got = n
    assert got == 1


def test_later(rows: Path = use(Blind)) -> None:
    got = rows.read_text()
    assert got == ""
