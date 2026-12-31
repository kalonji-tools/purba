import os
import threading
from pathlib import Path

from purba import Checkpoints, Fingerprints, Samples

# Beside the folder of the run, so that no case writes a file in it.
BESIDE = Path("..")


# Counts the runs of a test by name, and gives the number of this one.
def runs(name: str) -> int:
    with (BESIDE / f"{name}.runs").open("a") as file:
        file.write("run\n")
    return len((BESIDE / f"{name}.runs").read_text().splitlines())


# A thread alive at the first expectation makes a replay read each later one.
def hold() -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()


# The lines of a file, which each process of a case shares.
class Queue:
    def __init__(self, name: str) -> None:
        self.path = BESIDE / name
        self.path.touch()

    def items(self) -> list[str]:
        return self.path.read_text().splitlines()

    def keep(self, items: list[str]) -> None:
        self.path.write_text("".join(f"{item}\n" for item in items))

    def put(self, item: str) -> None:
        self.keep([*self.items(), item])

    def pop(self) -> str:
        first, *others = self.items()
        self.keep(others)
        return first

    def clear(self) -> str:
        self.keep([])
        return "cleared"


# Its fingerprint logs its process and what it read.
class Jobs(Samples[Queue], Fingerprints[Queue]):
    def sample(self) -> Queue:
        return Queue("jobs.txt")

    def discard(self, value: Queue, /) -> None:
        value.path.unlink()

    def fingerprint(self, value: Queue, /) -> object:
        with (BESIDE / "log.txt").open("a") as file:
            file.write(f"{os.getpid()} {' '.join(value.items())}\n")
        return value.items()


class Users(Checkpoints[Queue, int], Fingerprints[Queue]):
    def open(self) -> Queue:
        return Queue("users.txt")

    def checkpoint(self, value: Queue, /) -> int:
        return len(value.items())

    def restore(self, value: Queue, mark: int, /) -> None:
        value.keep(value.items()[:mark])

    def fingerprint(self, value: Queue, /) -> object:
        return value.items()


# Its fingerprint reads a key that a test can drop.
class Late(Samples[dict[str, int]], Fingerprints[dict[str, int]]):
    def sample(self) -> dict[str, int]:
        return {"rows": 1}

    def discard(self, value: dict[str, int], /) -> None:
        pass

    def fingerprint(self, value: dict[str, int], /) -> object:
        return value["rows"]


def drop(rows: dict[str, int]) -> str:
    del rows["rows"]
    return "dropped"


# Counts each time that Python closes its value.
class Link:
    def __del__(self) -> None:
        runs("closed")


class Links(Samples[Link], Fingerprints[Link]):
    def sample(self) -> Link:
        return Link()

    def discard(self, value: Link, /) -> None:
        pass

    def fingerprint(self, value: Link, /) -> object:
        return "open"
