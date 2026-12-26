import asyncio
import os
from pathlib import Path

from purba import Checkpoints, Fingerprints, Samples

SEEN: dict[str, object] = {}


class Pool(Samples[asyncio.Queue], Fingerprints[asyncio.Queue]):
    async def sample(self) -> asyncio.Queue:
        await asyncio.sleep(0)
        SEEN["sample"] = asyncio.current_task()
        return asyncio.Queue()

    async def discard(self, value: asyncio.Queue, /) -> None:
        await asyncio.sleep(0)
        assert asyncio.current_task() is SEEN["sample"], "discard ran in another task"

    async def fingerprint(self, value: asyncio.Queue, /) -> object:
        return value.qsize()


class Rows(Checkpoints[Path, int], Fingerprints[Path]):
    async def open(self) -> Path:
        rows = Path(os.environ["ROWS"])
        rows.touch()
        SEEN["open"] = asyncio.current_task()
        return rows

    async def checkpoint(self, value: Path, /) -> int:
        await asyncio.sleep(0)
        return len(value.read_text().splitlines())

    async def restore(self, value: Path, mark: int, /) -> None:
        await asyncio.sleep(0)
        assert asyncio.current_task() is SEEN["open"], "restore ran in another task"
        if os.environ.get("BREAK_RESTORE"):
            return
        kept = value.read_text().splitlines()[:mark]
        value.write_text("".join(f"{row}\n" for row in kept))

    async def fingerprint(self, value: Path, /) -> object:
        await asyncio.sleep(0)
        return value.read_text().splitlines()


class SyncRows(Checkpoints[Path, int], Fingerprints[Path]):
    def open(self) -> Path:
        rows = Path(os.environ["ROWS"] + ".sync")
        rows.touch()
        return rows

    def checkpoint(self, value: Path, /) -> int:
        return len(value.read_text().splitlines())

    def restore(self, value: Path, mark: int, /) -> None:
        kept = value.read_text().splitlines()[:mark]
        value.write_text("".join(f"{row}\n" for row in kept))

    def fingerprint(self, value: Path, /) -> object:
        return value.read_text().splitlines()
