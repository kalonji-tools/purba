import asyncio
import os


def ran(name: str) -> None:
    with open(os.environ["PROBE_LOG"], "a") as log:
        log.write(f"{name} {os.getpid()}\n")


async def test_three() -> None:
    ran("three")
    got = await asyncio.sleep(0, 7)
    assert got == 7
    assert got + 1 == 8
    assert got * 2 == 14


async def test_await_in_reading() -> None:
    ran("await")
    got = await asyncio.sleep(0, 7)
    assert got == 7
    assert await asyncio.sleep(0.001, 8) == 8


async def test_task_in_reading() -> None:
    ran("task")
    got = await asyncio.sleep(0, 7)
    assert got == 7
    assert isinstance(asyncio.current_task(), asyncio.Task)


def test_sync_three() -> None:
    ran("sync")
    got = 7
    assert got == 7
    assert got + 1 == 8
    assert got * 2 == 14
