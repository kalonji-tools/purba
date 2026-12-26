import asyncio
import os
from pathlib import Path

from purba import Fingerprints, Samples, use


class Marked(Samples[str], Fingerprints[str]):
    async def sample(self) -> str:
        return "marked"

    async def discard(self, value: str, /) -> None:
        await asyncio.sleep(0)
        with open(os.environ["MARK"], "a") as mark:
            mark.write("discard ran\n")

    async def fingerprint(self, value: str, /) -> object:
        return value


async def test_hangs_0() -> None:
    try:
        await asyncio.sleep(30)
    finally:
        with open(os.environ["MARK"], "a") as mark:
            mark.write("finally ran\n")
    got = "marked"
    assert got == "marked"


async def test_hangs_1() -> None:
    try:
        await asyncio.sleep(30)
    finally:
        with open(os.environ["MARK"], "a") as mark:
            mark.write("finally ran\n")
    got = "marked"
    assert got == "marked"


async def test_hangs_2() -> None:
    try:
        await asyncio.sleep(30)
    finally:
        with open(os.environ["MARK"], "a") as mark:
            mark.write("finally ran\n")
    got = "marked"
    assert got == "marked"


async def test_hangs_3() -> None:
    try:
        await asyncio.sleep(30)
    finally:
        with open(os.environ["MARK"], "a") as mark:
            mark.write("finally ran\n")
    got = "marked"
    assert got == "marked"
