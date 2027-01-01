from collections.abc import Iterator
from pathlib import Path

from purba import Checkpoints, Fingerprints, Samples, Shared, use
from stocks import Table, Web, log


class Port(Shared[int], Fingerprints[int]):
    def __init__(self, number: int = 1) -> None:
        self.number = number

    def start(self) -> int:
        log("Port.start")
        return self.number

    def stop(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return 0


def number(at: int = 1) -> int:
    return at


class Below(Port):
    def __init__(self, number: int = use(number)) -> None:
        self.number = number


class Folder(Samples[str], Fingerprints[str]):
    def sample(self) -> str:
        return "folder"

    def discard(self, value: str, /) -> None:
        pass

    def fingerprint(self, value: str, /) -> object:
        return 0


class OnSamples(Port):
    def __init__(self, folder: str = use(Folder)) -> None:
        self.number = len(folder)


def size(rows: Path = use(Table)) -> int:
    return len(rows.name)


class OnCheckpoints(Port):
    def __init__(self, number: int = use(size)) -> None:
        self.number = number


class Async(Port):
    async def start(self) -> int:
        return 1


class AsyncStop(Port):
    async def stop(self, value: int, /) -> None:
        pass


class YieldsPrint(Port):
    def fingerprint(self, value: int, /) -> Iterator[int]:
        yield 0


class Yields(Port):
    def start(self) -> Iterator[int]:
        yield 1


class NoStart(Shared[int], Fingerprints[int]):
    def starts(self) -> int:
        return 1

    def stop(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return 0


class NoFingerprints(Shared[int]):
    def start(self) -> int:
        return 1

    def stop(self, value: int, /) -> None:
        pass


class TwoBases(Shared[int], Samples[int], Fingerprints[int]):
    def start(self) -> int:
        return 1

    def stop(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return 0


class ThreeBases(Samples[int], Checkpoints[int, int], Shared[int], Fingerprints[int]):
    def fingerprint(self, value: int, /) -> object:
        return 0


def make() -> type[Shared[int]]:
    class Made(Port):
        pass

    return Made


Made = make()


class Same(Port):
    pass


First = Same


class Same(Port):  # type: ignore[no-redef]
    pass


def test_sets(port: int = use(Port, number=2)) -> None:
    got = port
    assert got == 2


# purba: suppress[stock-parameter-set] this case shows that no suppression helps
def test_sets_suppressed(port: int = use(Port, number=3)) -> None:
    got = port
    assert got == 3


def test_sets_below(port: int = use(Below), at: int = use(number, at=2)) -> None:
    got = (port, at)
    assert got == (1, 2)


# purba: suppress[stock-parameter-set] this case shows that no suppression helps
def test_sets_below_suppressed(port: int = use(Below), at: int = use(number, at=2)) -> None:
    got = (port, at)
    assert got == (1, 2)


def test_on_samples(port: int = use(OnSamples)) -> None:
    got = port
    assert got == 6


def test_on_checkpoints(port: int = use(OnCheckpoints)) -> None:
    got = port
    assert got == 8


def test_async(port: int = use(Async)) -> None:
    got = port
    assert got == 1


async def test_async_too(port: int = use(Async)) -> None:
    got = port
    assert got == 1


def test_async_stop(port: int = use(AsyncStop)) -> None:
    got = port
    assert got == 1


def test_yields_print(port: int = use(YieldsPrint)) -> None:
    got = port
    assert got == 1


def test_yields(port: int = use(Yields)) -> None:
    got = port
    assert got == 1


def test_no_start(port: int = use(NoStart)) -> None:
    got = port
    assert got == 1


# The stock that comes first is right, and must not start.
def test_no_start_second(rows: Path = use(Web), port: int = use(NoStart)) -> None:
    got = (rows.name, port)
    assert got == ("rows.txt", 1)


def test_no_fingerprints(port: int = use(NoFingerprints)) -> None:
    got = port
    assert got == 1


def test_two_bases(port: int = use(TwoBases)) -> None:
    got = port
    assert got == 1


def test_three_bases(port: int = use(ThreeBases)) -> None:
    got = port
    assert got == 1


def test_made(port: int = use(Made)) -> None:
    got = port
    assert got == 1


def test_first(port: int = use(First)) -> None:
    got = port
    assert got == 1


def test_right(port: int = use(Port)) -> None:
    got = port
    assert got == 1


# No change of a test mends these two, so the line names both.
class AsyncTwice(Port):
    async def stop(self, value: int, /) -> None:
        pass

    async def fingerprint(self, value: int, /) -> object:
        return 0


def test_async_twice(value: int = use(AsyncTwice)) -> None:
    got = value
    assert got == 1
