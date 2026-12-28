"""PROTOTYPE (#1897), throwaway: the stocks and the inputs of the probe modules."""

import itertools
import os
import tempfile
import time
from pathlib import Path

from purba import Checkpoints, Fingerprints, Samples


def pause(seconds: float) -> None:
    """Sleeps as long as the limit of the probe makes `seconds`."""
    time.sleep(seconds * float(os.environ.get("PROBE_SCALE", "1")))


class Rows(Checkpoints[Path, int], Fingerprints[Path]):
    """A file that the cases of a run share."""

    def open(self) -> Path:
        Path("begun.txt").touch()
        rows = Path("rows.txt")
        rows.touch()
        return rows

    def checkpoint(self, value: Path, /) -> int:
        return len(value.read_text().splitlines())

    def restore(self, value: Path, mark: int, /) -> None:
        kept = value.read_text().splitlines()[:mark]
        value.write_text("".join(f"{row}\n" for row in kept))
        print(f"undo: rows back to {mark}", flush=True)

    def fingerprint(self, value: Path, /) -> object:
        return value.read_text().splitlines()


class SlowRows(Rows):
    """A file whose undo never ends."""

    def restore(self, value: Path, mark: int, /) -> None:
        time.sleep(300)


class Text(Samples[str]):
    def sample(self) -> str:
        return "a"

    def discard(self, value: str, /) -> None:
        time.sleep(300)


def slow_input() -> str:
    time.sleep(300)
    return "never"


def stubborn(seconds: int) -> int:
    """Waits through each exception. It sits here since a strict check refuses this `except` in a test."""
    waited = 0
    while waited < seconds:
        try:
            time.sleep(1)
        except BaseException:
            pass
        waited += 1
    return waited


def catches(seconds: float) -> str:
    try:
        time.sleep(seconds)
    except BaseException:
        return "caught it"
    return "never"


class LateRows(Rows):
    """A file whose undo takes 0.8 s, which the grace of the Ctrl-C scenarios holds."""

    def restore(self, value: Path, mark: int, /) -> None:
        pause(0.8)
        super().restore(value, mark)


class StuckRows(Rows):
    """A file whose undo never leaves C code."""

    def restore(self, value: Path, mark: int, /) -> None:
        sum(itertools.repeat(1, 10**13))


def timed(seconds: float) -> None:
    """Sleeps, and writes how long the process of the case has run by then, or by the stop of the limit."""
    made = Path(tempfile.gettempdir(), f"purba-proto-1897-{os.getpid()}.where").stat().st_mtime  # as its clock began
    try:
        time.sleep(seconds)
    finally:
        Path(f"ran-{seconds:.2f}.txt").write_text(str(time.time() - made))
