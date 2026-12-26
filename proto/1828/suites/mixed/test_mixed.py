import asyncio
import time
from pathlib import Path

from purba import use
from stocks import Pool, Rows

ORDER: list[str] = []


async def slow() -> int:
    ORDER.append("slow")
    await asyncio.sleep(0.02)
    return 1


def plain(n: int = use(slow)) -> int:
    ORDER.append("plain")
    return n + 1


async def test_00(a: int = use(slow), b: int = use(plain)) -> None:
    got = (a, b, list(ORDER))
    assert got == (1, 2, ["slow", "plain"])


async def test_01(a: int = use(slow), b: int = use(plain)) -> None:
    got = (a, b, list(ORDER))
    assert got == (1, 2, ["slow", "plain"])


async def test_02(rows: Path = use(Rows)) -> None:
    with rows.open("a") as file:
        file.write("row\n")
    await asyncio.sleep(0.01)
    got = rows.read_text().splitlines()
    assert got == ["row"]


def test_03() -> None:
    time.sleep(0.02)
    got = 1
    assert got == 1


async def test_04() -> None:
    got = await asyncio.sleep(0.01, 7)
    assert got == 7
    assert got + 1 == 8


async def test_05(pool: asyncio.Queue = use(Pool)) -> None:
    await pool.put(1)
    got = pool.qsize()
    assert got == 1


async def test_06(a: int = use(slow), b: int = use(plain)) -> None:
    got = (a, b, list(ORDER))
    assert got == (1, 2, ["slow", "plain"])


async def test_07(a: int = use(slow), b: int = use(plain)) -> None:
    got = (a, b, list(ORDER))
    assert got == (1, 2, ["slow", "plain"])


async def test_08(rows: Path = use(Rows)) -> None:
    with rows.open("a") as file:
        file.write("row\n")
    await asyncio.sleep(0.01)
    got = rows.read_text().splitlines()
    assert got == ["row"]


def test_09() -> None:
    time.sleep(0.02)
    got = 1
    assert got == 1


async def test_10() -> None:
    got = await asyncio.sleep(0.01, 7)
    assert got == 7
    assert got + 1 == 8


async def test_11(pool: asyncio.Queue = use(Pool)) -> None:
    await pool.put(1)
    got = pool.qsize()
    assert got == 1


async def test_12(a: int = use(slow), b: int = use(plain)) -> None:
    got = (a, b, list(ORDER))
    assert got == (1, 2, ["slow", "plain"])


async def test_13(a: int = use(slow), b: int = use(plain)) -> None:
    got = (a, b, list(ORDER))
    assert got == (1, 2, ["slow", "plain"])


async def test_14(rows: Path = use(Rows)) -> None:
    with rows.open("a") as file:
        file.write("row\n")
    await asyncio.sleep(0.01)
    got = rows.read_text().splitlines()
    assert got == ["row"]


def test_15() -> None:
    time.sleep(0.02)
    got = 1
    assert got == 1


async def test_16() -> None:
    got = await asyncio.sleep(0.01, 7)
    assert got == 7
    assert got + 1 == 8


async def test_17(pool: asyncio.Queue = use(Pool)) -> None:
    await pool.put(1)
    got = pool.qsize()
    assert got == 1


async def test_18(a: int = use(slow), b: int = use(plain)) -> None:
    got = (a, b, list(ORDER))
    assert got == (1, 2, ["slow", "plain"])


async def test_19(a: int = use(slow), b: int = use(plain)) -> None:
    got = (a, b, list(ORDER))
    assert got == (1, 2, ["slow", "plain"])


async def test_20(rows: Path = use(Rows)) -> None:
    with rows.open("a") as file:
        file.write("row\n")
    await asyncio.sleep(0.01)
    got = rows.read_text().splitlines()
    assert got == ["row"]


def test_21() -> None:
    time.sleep(0.02)
    got = 1
    assert got == 1


async def test_22() -> None:
    got = await asyncio.sleep(0.01, 7)
    assert got == 7
    assert got + 1 == 8


async def test_23(pool: asyncio.Queue = use(Pool)) -> None:
    await pool.put(1)
    got = pool.qsize()
    assert got == 1


async def test_24(a: int = use(slow), b: int = use(plain)) -> None:
    got = (a, b, list(ORDER))
    assert got == (1, 2, ["slow", "plain"])


async def test_25(a: int = use(slow), b: int = use(plain)) -> None:
    got = (a, b, list(ORDER))
    assert got == (1, 2, ["slow", "plain"])


async def test_26(rows: Path = use(Rows)) -> None:
    with rows.open("a") as file:
        file.write("row\n")
    await asyncio.sleep(0.01)
    got = rows.read_text().splitlines()
    assert got == ["row"]


def test_27() -> None:
    time.sleep(0.02)
    got = 1
    assert got == 1


async def test_28() -> None:
    got = await asyncio.sleep(0.01, 7)
    assert got == 7
    assert got + 1 == 8


async def test_29(pool: asyncio.Queue = use(Pool)) -> None:
    await pool.put(1)
    got = pool.qsize()
    assert got == 1


async def test_30(a: int = use(slow), b: int = use(plain)) -> None:
    got = (a, b, list(ORDER))
    assert got == (1, 2, ["slow", "plain"])


async def test_31(a: int = use(slow), b: int = use(plain)) -> None:
    got = (a, b, list(ORDER))
    assert got == (1, 2, ["slow", "plain"])


async def test_32(rows: Path = use(Rows)) -> None:
    with rows.open("a") as file:
        file.write("row\n")
    await asyncio.sleep(0.01)
    got = rows.read_text().splitlines()
    assert got == ["row"]


def test_33() -> None:
    time.sleep(0.02)
    got = 1
    assert got == 1


async def test_34() -> None:
    got = await asyncio.sleep(0.01, 7)
    assert got == 7
    assert got + 1 == 8


async def test_35(pool: asyncio.Queue = use(Pool)) -> None:
    await pool.put(1)
    got = pool.qsize()
    assert got == 1


async def test_36(a: int = use(slow), b: int = use(plain)) -> None:
    got = (a, b, list(ORDER))
    assert got == (1, 2, ["slow", "plain"])


async def test_37(a: int = use(slow), b: int = use(plain)) -> None:
    got = (a, b, list(ORDER))
    assert got == (1, 2, ["slow", "plain"])


async def test_38(rows: Path = use(Rows)) -> None:
    with rows.open("a") as file:
        file.write("row\n")
    await asyncio.sleep(0.01)
    got = rows.read_text().splitlines()
    assert got == ["row"]


def test_39() -> None:
    time.sleep(0.02)
    got = 1
    assert got == 1


async def test_40() -> None:
    got = await asyncio.sleep(0.01, 7)
    assert got == 7
    assert got + 1 == 8


async def test_41(pool: asyncio.Queue = use(Pool)) -> None:
    await pool.put(1)
    got = pool.qsize()
    assert got == 1


async def test_42(a: int = use(slow), b: int = use(plain)) -> None:
    got = (a, b, list(ORDER))
    assert got == (1, 2, ["slow", "plain"])


async def test_43(a: int = use(slow), b: int = use(plain)) -> None:
    got = (a, b, list(ORDER))
    assert got == (1, 2, ["slow", "plain"])


async def test_44(rows: Path = use(Rows)) -> None:
    with rows.open("a") as file:
        file.write("row\n")
    await asyncio.sleep(0.01)
    got = rows.read_text().splitlines()
    assert got == ["row"]


def test_45() -> None:
    time.sleep(0.02)
    got = 1
    assert got == 1


async def test_46() -> None:
    got = await asyncio.sleep(0.01, 7)
    assert got == 7
    assert got + 1 == 8


async def test_47(pool: asyncio.Queue = use(Pool)) -> None:
    await pool.put(1)
    got = pool.qsize()
    assert got == 1
