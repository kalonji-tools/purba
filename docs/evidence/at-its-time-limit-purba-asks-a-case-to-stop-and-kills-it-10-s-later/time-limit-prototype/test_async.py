"""Async tests that swallow the cancel, or that never give the loop a turn."""

import asyncio
import time
from pathlib import Path

from own import Rows
from purba import use


async def test_swallows_the_cancel() -> None:
    got = 0
    try:
        await asyncio.sleep(300)
    except asyncio.CancelledError as cancelled:
        got = len(str(cancelled))
        await asyncio.sleep(300)
    assert got == 1


async def test_swallows_the_cancel_and_ends() -> None:
    got = "ran on"
    try:
        await asyncio.sleep(300)
    except asyncio.CancelledError as cancelled:
        got = f"caught it{cancelled}"
    assert got == "caught it"


async def test_never_awaits() -> None:
    time.sleep(300)
    got = 1
    assert got == 1


async def block() -> None:
    time.sleep(300)


async def test_another_task_never_awaits(rows: Path = use(Rows)) -> None:
    with rows.open("a") as file:
        file.write("left by the async test\n")
    task = asyncio.create_task(block())
    await task
    assert rows.read_text() == "never"


async def test_waits_for_a_task() -> None:
    task = asyncio.create_task(asyncio.sleep(300))
    got = await asyncio.gather(task)
    assert got == [None]


async def test_ends() -> None:
    got = 1
    assert got == 1
