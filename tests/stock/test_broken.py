from collections.abc import AsyncIterator, Iterator
from pathlib import Path

from purba import Checkpoints, Fingerprints, Samples, use


def touched() -> int:
    Path("../touched").touch()
    return 1


class Both(Samples[int], Checkpoints[int, int], Fingerprints[int]):
    def sample(self) -> int:
        return 1

    def discard(self, value: int, /) -> None:
        pass

    def open(self) -> int:
        return 1

    def checkpoint(self, value: int, /) -> int:
        return 0

    def restore(self, value: int, mark: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


def wraps(n: int = use(Both)) -> int:
    return n


class OverBoth(Samples[int], Fingerprints[int]):
    def __init__(self, n: int = use(Both)) -> None:
        self.n = n

    def sample(self) -> int:
        return self.n

    def discard(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


class Neither(Fingerprints[int]):
    def fingerprint(self, value: int, /) -> object:
        return value


class BareSamples(Samples[int]):
    def sample(self) -> int:
        return 1

    def discard(self, value: int, /) -> None:
        pass


class NoPrint(Checkpoints[int, int], Fingerprints[int]):
    def open(self) -> int:
        return 1

    def checkpoint(self, value: int, /) -> int:
        return 0

    def restore(self, value: int, mark: int, /) -> None:
        pass


class AsyncOpen(Checkpoints[int, int], Fingerprints[int]):
    async def open(self) -> int:
        return 1

    def checkpoint(self, value: int, /) -> int:
        return 0

    def restore(self, value: int, mark: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


class Orphan(Samples[str], Fingerprints[str]):
    def __init__(self, url: str) -> None:
        self.url = url

    def sample(self) -> str:
        return self.url

    def discard(self, value: str, /) -> None:
        pass

    def fingerprint(self, value: str, /) -> object:
        return value


class Loop(Samples[str], Fingerprints[str]):
    def __init__(self, other: str = "") -> None:
        self.other = other

    def sample(self) -> str:
        return self.other

    def discard(self, value: str, /) -> None:
        pass

    def fingerprint(self, value: str, /) -> object:
        return value


# The cycle closes once the class exists, as in tests/use/test_cycle.py.
Loop.__init__.__defaults__ = (use(Loop),)


class Lacking(Checkpoints[int, int], Fingerprints[int]):
    def open(self) -> int:
        return 1

    def checkpoint(self, value: int, /) -> int:
        return 0

    def fingerprint(self, value: int, /) -> object:
        return value


class Async(Samples[int], Fingerprints[int]):
    async def sample(self) -> int:
        return 1

    async def discard(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


class AsyncGen(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        return 1

    async def discard(self, value: int, /) -> AsyncIterator[None]:
        yield

    def fingerprint(self, value: int, /) -> object:
        return value


class Gen(Checkpoints[int, int], Fingerprints[int]):
    def open(self) -> int:
        return 1

    def checkpoint(self, value: int, /) -> int:
        return 0

    def restore(self, value: int, mark: int, /) -> Iterator[None]:
        yield

    def fingerprint(self, value: int, /) -> object:
        return value


class GenCheckpoint(Checkpoints[int, int], Fingerprints[int]):
    def open(self) -> int:
        return 1

    def checkpoint(self, value: int, /) -> Iterator[int]:
        yield 0

    def restore(self, value: int, mark: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


class GenSample(Samples[int], Fingerprints[int]):
    def sample(self) -> Iterator[int]:
        value = 1
        yield value

    def discard(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


class GenOpen(Checkpoints[int, int], Fingerprints[int]):
    def open(self) -> Iterator[int]:
        yield 1

    def checkpoint(self, value: int, /) -> int:
        return 0

    def restore(self, value: int, mark: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


class AsyncGenSample(Samples[int], Fingerprints[int]):
    async def sample(self) -> AsyncIterator[int]:
        yield 1

    def discard(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


class AsyncGenOpen(Checkpoints[int, int], Fingerprints[int]):
    async def open(self) -> AsyncIterator[int]:
        yield 1

    def checkpoint(self, value: int, /) -> int:
        return 0

    def restore(self, value: int, mark: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


class NoSample(Samples[int], Fingerprints[int]):
    def discard(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


class NoDiscard(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        return 1

    def drop(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


class NoOpen(Checkpoints[int, int], Fingerprints[int]):
    def checkpoint(self, value: int, /) -> int:
        return 0

    def restore(self, value: int, mark: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


class NoCheckpoint(Checkpoints[int, int], Fingerprints[int]):
    def open(self) -> int:
        return 1

    def restore(self, value: int, mark: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


def test_both(n: int = use(touched), m: int = use(Both)) -> None:
    got = n + m
    assert got == 2


def test_both_through_a_fixture(n: int = use(wraps)) -> None:
    got = n
    assert got == 1


def test_both_through_a_stock(n: int = use(OverBoth)) -> None:
    got = n
    assert got == 1


def test_neither(n: int = use(Neither)) -> None:
    got = n
    assert got == 1


def test_bare_samples(n: int = use(BareSamples)) -> None:
    got = n
    assert got == 1


def test_lacking(n: int = use(Lacking)) -> None:
    got = n
    assert got == 1


def test_no_print(n: int = use(NoPrint)) -> None:
    got = n
    assert got == 1


def test_async(n: int = use(Async)) -> None:
    got = n
    assert got == 1


def test_async_open(n: int = use(AsyncOpen)) -> None:
    got = n
    assert got == 1


def test_async_gen(n: int = use(AsyncGen)) -> None:
    got = n
    assert got == 1


def test_gen(n: int = use(Gen)) -> None:
    got = n
    assert got == 1


def test_gen_checkpoint(n: int = use(GenCheckpoint)) -> None:
    got = n
    assert got == 1


def test_gen_sample(n: int = use(GenSample)) -> None:
    got = n
    assert got == 1


def test_gen_open(n: int = use(GenOpen)) -> None:
    got = n
    assert got == 1


def test_async_gen_sample(n: int = use(AsyncGenSample)) -> None:
    got = n
    assert got == 1


def test_async_gen_open(n: int = use(AsyncGenOpen)) -> None:
    got = n
    assert got == 1


def test_no_sample(n: int = use(NoSample)) -> None:
    got = n
    assert got == 1


def test_no_discard(n: int = use(NoDiscard)) -> None:
    got = n
    assert got == 1


def test_no_open(n: int = use(NoOpen)) -> None:
    got = n
    assert got == 1


def test_no_checkpoint(n: int = use(NoCheckpoint)) -> None:
    got = n
    assert got == 1


def test_orphan(url: str = use(Orphan)) -> None:
    got = url
    assert got == ""


def test_loop(url: str = use(Loop)) -> None:
    got = url
    assert got == ""


def test_other() -> None:
    total = 1
    assert total == 1
