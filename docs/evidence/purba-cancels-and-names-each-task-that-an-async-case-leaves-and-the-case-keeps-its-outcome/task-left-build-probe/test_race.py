"""A task that ends near the return of its test, in a test that purba runs once for each expectation."""

import asyncio
import random


async def racer() -> None:
    await asyncio.sleep(random.SystemRandom().uniform(0.005, 0.015))
    raise RuntimeError("raced the test")


async def races() -> list[int]:
    asyncio.create_task(racer())
    await asyncio.sleep(0.01)
    return [1, 2, 3]


async def test_1() -> None:
    got = await races()
    assert got[0] == 1
    assert got[1] == 2
    assert got[2] == 3


async def test_2() -> None:
    got = await races()
    assert got[0] == 1
    assert got[1] == 2
    assert got[2] == 3


async def test_3() -> None:
    got = await races()
    assert got[0] == 1
    assert got[1] == 2
    assert got[2] == 3


async def test_4() -> None:
    got = await races()
    assert got[0] == 1
    assert got[1] == 2
    assert got[2] == 3


async def test_5() -> None:
    got = await races()
    assert got[0] == 1
    assert got[1] == 2
    assert got[2] == 3


async def test_6() -> None:
    got = await races()
    assert got[0] == 1
    assert got[1] == 2
    assert got[2] == 3


async def test_7() -> None:
    got = await races()
    assert got[0] == 1
    assert got[1] == 2
    assert got[2] == 3


async def test_8() -> None:
    got = await races()
    assert got[0] == 1
    assert got[1] == 2
    assert got[2] == 3


async def test_9() -> None:
    got = await races()
    assert got[0] == 1
    assert got[1] == 2
    assert got[2] == 3


async def test_10() -> None:
    got = await races()
    assert got[0] == 1
    assert got[1] == 2
    assert got[2] == 3


async def test_11() -> None:
    got = await races()
    assert got[0] == 1
    assert got[1] == 2
    assert got[2] == 3


async def test_12() -> None:
    got = await races()
    assert got[0] == 1
    assert got[1] == 2
    assert got[2] == 3


async def test_13() -> None:
    got = await races()
    assert got[0] == 1
    assert got[1] == 2
    assert got[2] == 3


async def test_14() -> None:
    got = await races()
    assert got[0] == 1
    assert got[1] == 2
    assert got[2] == 3


async def test_15() -> None:
    got = await races()
    assert got[0] == 1
    assert got[1] == 2
    assert got[2] == 3


async def test_16() -> None:
    got = await races()
    assert got[0] == 1
    assert got[1] == 2
    assert got[2] == 3


async def test_17() -> None:
    got = await races()
    assert got[0] == 1
    assert got[1] == 2
    assert got[2] == 3


async def test_18() -> None:
    got = await races()
    assert got[0] == 1
    assert got[1] == 2
    assert got[2] == 3


async def test_19() -> None:
    got = await races()
    assert got[0] == 1
    assert got[1] == 2
    assert got[2] == 3


async def test_20() -> None:
    got = await races()
    assert got[0] == 1
    assert got[1] == 2
    assert got[2] == 3
