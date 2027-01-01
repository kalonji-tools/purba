import asyncio

from debugger import monitor, trace
from purba import Fingerprints, Samples, case, use


async def count() -> int:
    await asyncio.sleep(0)
    return 3


class Shelves(Samples[list[int]], Fingerprints[list[int]]):
    async def sample(self) -> list[int]:
        return [3]

    async def discard(self, value: list[int], /) -> None:
        value.clear()

    async def fingerprint(self, value: list[int], /) -> object:
        return tuple(value)


class Traced(Shelves):
    async def sample(self) -> list[int]:
        trace()
        return [3]


class Monitored(Shelves):
    async def sample(self) -> list[int]:
        monitor()
        return [3]


async def test_counts(shelf: list[int]) -> None:
    got = await count()
    shelf.append(got)
    assert await count() == 3


traced = case(test_counts, shelf=use(Traced))
monitored = case(test_counts, shelf=use(Monitored))


async def test_pdb() -> None:
    breakpoint()
    got = await count()
    more = got + 1
    assert more == 4
    assert got == 3
