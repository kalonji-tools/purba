import asyncio
import sys
import time
from collections.abc import Awaitable, Coroutine
from typing import Any
from unittest import mock

from ends_late import rows
from own import double, hangs

KEPT: list[Coroutine[Any, Any, int]] = []


# It does not await the close of its rows, and CPython 3.12 does not warn of that.
async def reads() -> None:
    source = rows()
    try:
        async for _ in source:
            pass
    finally:
        source.aclose()


# It awaits the work that it holds, and then forgets to await another, often at the same address.
async def awaits_then_forgets() -> None:
    work = double(1)
    try:
        await hangs()
    finally:
        await work
        del work
        await asyncio.sleep(0)
        double(1)


# Its cleanup drops what others put in `KEPT`.
async def clears() -> None:
    try:
        await hangs()
    finally:
        KEPT.clear()


async def awaits_each(*works: Coroutine[Any, Any, int]) -> None:
    for work in works:
        await work


# Its cancel does not end it, and `bell` does. Then it drops `work`.
async def holds(work: Coroutine[Any, Any, int], bell: asyncio.Event) -> None:
    try:
        await hangs()
    except asyncio.CancelledError:
        await bell.wait()
    else:
        await work


# Its cleanup takes two steps of the loop, and then exits.
async def closes_then_exits() -> None:
    try:
        await hangs()
    finally:
        await asyncio.sleep(0)
        sys.exit(3)


# It gives the loop a clock of its own, takes it back in its cleanup, and stops it.
async def waits_on_its_own_clock() -> None:
    loop = asyncio.get_running_loop()
    stopped: list[float] = []
    try:
        with mock.patch.object(loop, "time", lambda: (stopped or [time.monotonic()])[0]):
            try:
                await hangs()
            finally:
                await asyncio.sleep(0.01)
    finally:
        stopped.append(time.monotonic())


async def gathers(*works: Awaitable[object]) -> None:
    await asyncio.gather(*works)


async def exits_at(bell: asyncio.Event) -> None:
    await bell.wait()
    sys.exit(3)


# Its cleanup lets another task run.
async def rings(bell: asyncio.Event) -> None:
    try:
        await hangs()
    finally:
        bell.set()
        await asyncio.sleep(0)
        await asyncio.sleep(0)
