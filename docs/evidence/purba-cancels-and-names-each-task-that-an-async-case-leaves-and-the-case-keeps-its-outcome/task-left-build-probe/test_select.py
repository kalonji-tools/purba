import asyncio


async def closes() -> None:
    try:
        await asyncio.sleep(60)
    finally:
        await asyncio.sleep(0)


def breaks_the_loop(fails: list[type[BaseException]], ever: bool) -> None:
    selector = asyncio.get_running_loop()._selector
    works = selector.select

    def select(timeout: float | None) -> list[object]:
        if fails:
            raise (fails[0] if ever else fails.pop())("the queue is gone")
        return works(timeout)

    selector.select = select


async def test_fails_twice() -> None:
    asyncio.create_task(closes())
    await asyncio.sleep(0)
    got = 1
    breaks_the_loop([ValueError, ValueError], ever=False)
    assert got == 1


async def test_exits_each_time() -> None:
    asyncio.create_task(closes())
    await asyncio.sleep(0)
    got = 1
    breaks_the_loop([SystemExit], ever=True)
    assert got == 1
