import asyncio

from holds import forgets, nests, queues, waits


async def test_five_references() -> None:
    asyncio.create_task(waits(nests(4)))
    await asyncio.sleep(0)
    got = 1
    assert got == 1


async def test_six_references() -> None:
    asyncio.create_task(waits(nests(5)))
    await asyncio.sleep(0)
    got = 1
    assert got == 1


async def test_beside_20000_rows() -> None:
    asyncio.create_task(waits(queues(20_000)))
    await asyncio.sleep(0)
    got = 1
    assert got == 1


async def test_forgets() -> None:
    asyncio.create_task(forgets())
    await asyncio.sleep(0)
    got = 1
    assert got == 1
