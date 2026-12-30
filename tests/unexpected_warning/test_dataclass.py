import warnings
from dataclasses import dataclass

from purba import Fingerprints, Samples, use


@dataclass
class Drawer(Samples[int], Fingerprints[int]):
    size: int = 3

    def __post_init__(self) -> None:
        warnings.warn("starts", UserWarning)

    def sample(self) -> int:
        return self.size

    def discard(self, value: int, /) -> None:
        return None

    def fingerprint(self, value: int, /) -> object:
        return value


def test_built(size: int = use(Drawer)) -> None:
    got = size
    assert got == 3
