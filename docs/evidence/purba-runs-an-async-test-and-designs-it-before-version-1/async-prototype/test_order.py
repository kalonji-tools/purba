import asyncio

from purba import use

BUILT: list[str] = []


async def first() -> str:
    BUILT.append("first, async")
    return "first"


def second() -> str:
    BUILT.append("second, sync")
    return "second"


async def test_order(a: str = use(first), b: str = use(second)) -> None:
    await asyncio.sleep(0)
    got = list(BUILT)
    assert got == ["first, async", "second, sync"]
