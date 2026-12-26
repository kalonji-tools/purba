import asyncio
from pathlib import Path

from purba import use
from stocks import SEEN, Pool, Rows, SyncRows


async def test_pool(pool: asyncio.Queue = use(Pool)) -> None:
    await pool.put(1)
    same = asyncio.current_task() is SEEN["sample"]
    assert same is True


async def test_rows(rows: Path = use(Rows)) -> None:
    with rows.open("a") as file:
        file.write("row\n")
    same = asyncio.current_task() is SEEN["open"]
    assert same is True


async def test_sync_stock(rows: Path = use(SyncRows)) -> None:
    with rows.open("a") as file:
        file.write("row\n")
    await asyncio.sleep(0)
    got = rows.read_text()
    assert got.endswith("row\n")


def test_sync_test_async_stock(pool: asyncio.Queue = use(Pool)) -> None:
    got = pool.qsize()
    assert got == 0


async def test_rows_two_readings(rows: Path = use(Rows)) -> None:
    with rows.open("a") as file:
        file.write("row\n")
    got = await asyncio.sleep(0, rows.read_text().splitlines())
    assert got == ["row"]
    assert got[0] == "row"


async def test_sync_rows_two_readings(rows: Path = use(SyncRows)) -> None:
    with rows.open("a") as file:
        file.write("row\n")
    got = await asyncio.sleep(0, rows.read_text().splitlines())
    assert got == ["row"]
    assert got[0] == "row"
