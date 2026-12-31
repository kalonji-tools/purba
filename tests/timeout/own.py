import itertools
import threading
import time
from pathlib import Path

from purba import Checkpoints, Fingerprints


# A file beside the folder of the run, which each undo empties.
class Rows(Checkpoints[Path, None], Fingerprints[Path]):
    def open(self) -> Path:
        rows = Path("../rows")
        rows.touch()
        return rows

    def checkpoint(self, value: Path, /) -> None:
        return None

    def restore(self, value: Path, checkpoint: None, /) -> None:
        value.write_text("")

    def fingerprint(self, value: Path, /) -> object:
        return value.read_text()


# Its undo is at work as the limit of 2 seconds passes.
class LateRows(Rows):
    def restore(self, value: Path, checkpoint: None, /) -> None:
        time.sleep(3)
        super().restore(value, checkpoint)


class StuckRows(Rows):
    def restore(self, value: Path, checkpoint: None, /) -> None:
        runs_c_code()


def slow_input() -> str:
    time.sleep(60)
    return "built"


# `sum` stays in C code, where no signal handler of Python runs.
def runs_c_code() -> int:
    return sum(itertools.repeat(1, 10**13))


# It leaves the name of what it caught beside the folder of the run.
def catches() -> str:
    try:
        time.sleep(60)
    except BaseException as caught:
        Path("../caught").write_text(type(caught).__name__)
        return "caught"
    return "slept"


def goes_on() -> int:
    while True:
        try:
            time.sleep(60)
        except BaseException:
            pass


# Counts the runs of a test in a file, and gives the count: 1 in its case. The thread that
# it leaves alive makes a replay read each expectation after the first.
def run_of(test: str) -> int:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    with Path("..", test).open("a") as runs:
        runs.write("x")
        return runs.tell()
