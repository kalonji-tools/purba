import asyncio
from collections.abc import Awaitable, Callable, Coroutine
from typing import Any

from own import double, hangs
from purba import Fingerprints, Samples


# It raises before it awaits its work.
async def counts(text: str) -> None:
    work = double(1)
    int(text)
    await work


async def wraps(text: str) -> None:
    try:
        await counts(text)
    except ValueError:
        raise RuntimeError("no count") from None


# It hands on a raise, whose traceback holds its frame, and goes on.
async def answers(answer: asyncio.Future[int]) -> None:
    try:
        answer.set_result(await double(-1))
    except ValueError as error:
        answer.set_exception(error)
    await hangs()


async def raises_as_it_closes(work: Coroutine[Any, Any, int]) -> None:
    try:
        await hangs()
        await work
    finally:
        raise RuntimeError("not closed")


# The function that it gives holds `work`.
def later(work: Coroutine[Any, Any, int]) -> Callable[[], Awaitable[int]]:
    async def runs() -> int:
        return await work

    return runs


async def calls(run: Callable[[], Awaitable[int]]) -> None:
    await hangs()
    await run()


class Pool:
    def __init__(self) -> None:
        self.works = asyncio.PriorityQueue[tuple[int, Coroutine[Any, Any, int]]]()

    async def runs(self) -> None:
        while True:
            _, work = await self.works.get()
            await work


class Server:
    def __init__(self) -> None:
        self.pool = Pool()

    async def runs(self) -> None:
        await self.pool.runs()


# Its clock stands still until the undo, which forgets an `await`.
class Still(Samples[float], Fingerprints[float]):
    async def sample(self) -> float:
        asyncio.get_running_loop().time = lambda: 5.0  # type: ignore[method-assign]
        return 5.0

    async def discard(self, value: float, /) -> None:
        loop = asyncio.get_running_loop()
        now = loop.time()
        del loop.time
        double(1)
        if now != value:
            raise RuntimeError("another clock")

    def fingerprint(self, value: float, /) -> object:
        return value
