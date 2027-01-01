from collections.abc import AsyncIterator, Coroutine

from kept import later
from purba import Fingerprints, Samples, use


# Each function here is async, and gives what its caller must still await or iterate.
async def lazy() -> Coroutine[None, None, int]:
    return later()


async def numbers() -> AsyncIterator[int]:
    yield 1


class Lazy(Samples[int], Fingerprints[int]):
    async def sample(self) -> int:
        return later()  # type: ignore[return-value]

    async def discard(self, value: int, /) -> None:
        return None

    def fingerprint(self, value: int, /) -> object:
        return value


class Leaky(Lazy):
    async def sample(self) -> int:
        return 1

    async def discard(self, value: int, /) -> None:
        return later()  # type: ignore[return-value]


class Pours(Leaky):
    async def discard(self, value: int, /) -> None:
        return numbers()  # type: ignore[return-value]


async def test_fixture(n: int = use(lazy)) -> None:
    got = [n]
    assert got == [1]


async def test_sample(n: int = use(Lazy)) -> None:
    got = [n]
    assert got == [1]


async def test_discard(n: int = use(Leaky)) -> None:
    got = [n]
    assert got == [1]


async def test_discard_iterates(n: int = use(Pours)) -> None:
    got = [n]
    assert got == [1]
