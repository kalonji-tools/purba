import asyncio
import contextvars

from own import runs
from purba import Checkpoints, Fingerprints, use

shelf = contextvars.ContextVar("shelf", default="none")


async def shop() -> str:
    await asyncio.sleep(0)
    runs("shop")
    shelf.set("top")
    return "shop"


def sign(shop: str = use(shop)) -> str:
    runs("sign")
    return shop.upper()


class Rows(Checkpoints[list[str], int], Fingerprints[list[str]]):
    def __init__(self, sign: str = use(sign)) -> None:
        runs("Rows")

    async def open(self) -> list[str]:
        await asyncio.sleep(0)
        runs("open")
        return ["a"]

    def checkpoint(self, value: list[str], /) -> int:
        runs("checkpoint")
        return len(value)

    async def restore(self, value: list[str], mark: int, /) -> None:
        await asyncio.sleep(0)
        runs("restore")
        del value[mark:]

    async def fingerprint(self, value: list[str], /) -> object:
        await asyncio.sleep(0)
        runs("fingerprint")
        return tuple(value)


# `shelf` holds what `shop` set, since both run in one task.
async def test_one_task(sign: str = use(sign), rows: list[str] = use(Rows)) -> None:
    rows.append("b")
    await asyncio.sleep(0)
    runs("test")
    got = [sign, shelf.get(), *rows]
    assert got == ["SHOP", "top", "a", "b"]
