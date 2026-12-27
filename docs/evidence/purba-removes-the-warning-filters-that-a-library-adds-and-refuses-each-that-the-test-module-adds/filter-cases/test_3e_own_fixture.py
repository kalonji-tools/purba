import warnings

from app import turn_off, warn_now
from purba import Fingerprints, Samples, use


def own_hushed() -> int:
    warnings.simplefilter("ignore")
    return 1


def library_hushed() -> int:
    return turn_off()


class Undo(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        return 1

    def discard(self, value: int, /) -> None:
        warnings.simplefilter("ignore")
        warn_now()

    def fingerprint(self, value: int, /) -> object:
        return value


def test_own_filter_in_a_fixture(n: int = use(own_hushed)) -> None:
    got = n + warn_now()
    assert got == 2


def test_library_filter_in_a_fixture(n: int = use(library_hushed)) -> None:
    got = n + warn_now()
    assert got == 2


def test_own_filter_in_the_undo(n: int = use(Undo)) -> None:
    got = n + 1
    assert got == 2
