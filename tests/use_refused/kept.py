from collections.abc import AsyncIterator, Iterator
from pathlib import Path

from purba import Checkpoints, Fingerprints, Samples

LOG = Path("../log.txt")


def log(line: str) -> None:
    with LOG.open("a") as file:
        file.write(f"{line}\n")


async def later() -> int:
    return 1


async def rows() -> AsyncIterator[int]:
    yield 1


# Its first yield of its own sits below the yield of a nested function.
def counted() -> Iterator[int]:
    def inner() -> Iterator[int]:
        yield 0

    first = list(inner())
    yield first[0]
    yield 1


class Kept(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        log("Kept.sample")
        return 1

    def discard(self, value: int, /) -> None:
        log("Kept.discard")

    def fingerprint(self, value: int, /) -> object:
        return value


# Its sample gives a coroutine, which nobody awaits.
class Lazy(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        return later()  # type: ignore[return-value]

    def discard(self, value: int, /) -> None:
        log("Lazy.discard")

    def fingerprint(self, value: int, /) -> object:
        return value


# Its discard gives a coroutine, as purba undoes it.
class Leaky(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        return 1

    def discard(self, value: int, /) -> None:
        return later()  # type: ignore[return-value]

    def fingerprint(self, value: int, /) -> object:
        return value


# Its sample gives an async generator.
class Streamy(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        return rows()  # type: ignore[return-value]

    def discard(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


# Its restore gives a coroutine.
class Stuck(Checkpoints[list[int], int], Fingerprints[list[int]]):
    def open(self) -> list[int]:
        return []

    def checkpoint(self, value: list[int], /) -> int:
        return len(value)

    def restore(self, value: list[int], mark: int, /) -> None:
        return later()  # type: ignore[return-value]

    def fingerprint(self, value: list[int], /) -> object:
        return list(value)


# Its fingerprint gives a coroutine only after restore.
class Twice(Checkpoints[list[int], int], Fingerprints[list[int]]):
    def __init__(self) -> None:
        self.restored = False

    def open(self) -> list[int]:
        return []

    def checkpoint(self, value: list[int], /) -> int:
        return len(value)

    def restore(self, value: list[int], mark: int, /) -> None:
        del value[mark:]
        self.restored = True

    def fingerprint(self, value: list[int], /) -> object:
        return later() if self.restored else list(value)


class Sized(Samples[int], Fingerprints[int]):
    def __init__(self, size: int = 1) -> None:
        self.size = size

    def sample(self) -> int:
        return self.size

    def discard(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


# Its open gives a coroutine.
class Opened(Checkpoints[list[int], int], Fingerprints[list[int]]):
    def open(self) -> list[int]:
        return later()  # type: ignore[return-value]

    def checkpoint(self, value: list[int], /) -> int:
        return len(value)

    def restore(self, value: list[int], mark: int, /) -> None:
        del value[mark:]

    def fingerprint(self, value: list[int], /) -> object:
        return list(value)


# Its first fingerprint gives a coroutine, as purba opens it.
class Printed(Checkpoints[list[int], int], Fingerprints[list[int]]):
    def open(self) -> list[int]:
        return []

    def checkpoint(self, value: list[int], /) -> int:
        return len(value)

    def restore(self, value: list[int], mark: int, /) -> None:
        del value[mark:]

    def fingerprint(self, value: list[int], /) -> object:
        return later()


# Its checkpoint gives a coroutine.
class Marked(Checkpoints[list[int], int], Fingerprints[list[int]]):
    def open(self) -> list[int]:
        return []

    def checkpoint(self, value: list[int], /) -> int:
        return later()  # type: ignore[return-value]

    def restore(self, value: list[int], mark: int, /) -> None:
        del value[mark:]

    def fingerprint(self, value: list[int], /) -> object:
        return list(value)


class Two(Samples[int], Fingerprints[int]):
    def __init__(self, size: int = 1, colour: int = 0) -> None:
        self.size = size + colour

    def sample(self) -> int:
        return self.size

    def discard(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value
