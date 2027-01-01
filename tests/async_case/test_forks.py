import asyncio
import os

from own import Books, Notes, forks
from purba import use


# The child goes on after the fork, as the test does, until the call of the test ends.
async def test_forks(notes: list[str] = use(Notes)) -> None:
    name = await forks()
    notes.append(name)
    assert notes == ["parent"]


def fork() -> int:
    if child := os.fork():
        os.waitpid(child, 0)
    return 1


async def fork_later() -> int:
    await asyncio.sleep(0)
    return fork()


# As in a sync test, the child builds the later inputs, and undoes those alone.
async def test_input_forks(
    notes: list[str] = use(Notes), n: int = use(fork), books: list[str] = use(Books)
) -> None:
    got = (notes, n, books)
    assert got == ([], 1, ["a"])


async def test_async_input_forks(
    notes: list[str] = use(Notes), n: int = use(fork_later), books: list[str] = use(Books)
) -> None:
    got = (notes, n, books)
    assert got == ([], 1, ["a"])
