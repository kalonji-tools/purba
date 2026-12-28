"""Tests that compute for ever, one shape each."""

import asyncio
from pathlib import Path

from own import Rows, Text
from purba import use


def test_sync_pass(rows: Path = use(Rows)) -> None:
    rows.write_text("sync\n")
    while True:
        pass
    assert rows.read_text() == "never"


def test_sync_adds() -> None:
    n = 0
    while True:
        n += 1
    assert n == 1


def count_for_ever() -> int:
    n = 0
    while True:
        n += 1


def test_sync_calls() -> None:
    got = count_for_ever()
    assert got == 1


async def test_async_pass() -> None:
    while True:
        pass
    got = 1
    assert got == 1


async def test_async_adds() -> None:
    n = 0
    while True:
        n += 1
    assert n == 1


async def test_async_calls() -> None:
    got = count_for_ever()
    assert got == 1
