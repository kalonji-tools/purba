from collections.abc import Iterator

from purba import Checkpoints, Fingerprints, Samples, Shared, use


class Three(Samples[int], Checkpoints[int, int], Shared[int], Fingerprints[int]):
    def fingerprint(self, value: int, /) -> object:
        return 0


class Nothing(Fingerprints[int]):
    def fingerprint(self, value: int, /) -> object:
        return 0


class Yields(Shared[int], Fingerprints[int]):
    def start(self) -> Iterator[int]:
        yield 1

    def stop(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return 0


class Typo(Shared[int], Fingerprints[int]):
    def strat(self) -> int:
        return 1

    def stop(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return 0


def test_three(value: int = use(Three)) -> None:
    one = value
    assert one == 1


def test_nothing(value: int = use(Nothing)) -> None:
    one = value
    assert one == 1


def test_yields(value: int = use(Yields)) -> None:
    one = value
    assert one == 1


def test_typo(value: int = use(Typo)) -> None:
    one = value
    assert one == 1
