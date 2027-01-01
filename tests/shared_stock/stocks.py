import os
import threading
import time
from pathlib import Path

from purba import Checkpoints, Fingerprints, Shared, use

LOG = Path("../log.txt")
ROWS = Path("../rows.txt")
PLANTED = Path("../planted")
SLOW = Path("../slow")
SLOW_START = Path("../slow-start")


def log(line: str) -> None:
    with LOG.open("a") as file:
        file.write(f"{line}\n")


def add(rows: Path) -> None:
    """Adds one row, as one write, so that no fingerprint reads half of it."""
    with rows.open("a") as file:
        file.write("x")


def plant(name: str) -> None:
    """Asks Web for a row that lands once a test calls `land` with this name. The name `end`
    ends the process of Web in place of that."""
    PLANTED.write_text(name)


def land(name: str) -> None:
    """Lets the row `name` land, and waits for it. It returns at once when none is planted."""
    Path(f"../land-{name}").touch()
    while PLANTED.exists():
        time.sleep(0.005)


def lands() -> None:
    while True:
        if PLANTED.exists() and Path(f"../land-{PLANTED.read_text()}").exists():
            ends = PLANTED.read_text() == "end"
            if not ends:
                add(ROWS)
            PLANTED.unlink()
            if ends:
                os._exit(3)
        # A test that makes this file gets its row a second later.
        if SLOW.exists():
            SLOW.unlink()
            time.sleep(1)
            add(ROWS)
        time.sleep(0.005)


# A file of rows, and a thread that adds a planted row, as a server does its late work.
class Web(Shared[Path], Fingerprints[Path]):
    def start(self) -> Path:
        log("Web.start")
        # A test that makes this file slows each start after it.
        time.sleep(1.5 * SLOW_START.exists())
        PLANTED.unlink(missing_ok=True)
        SLOW.unlink(missing_ok=True)
        ROWS.write_text("")
        threading.Thread(target=lands, daemon=True).start()
        return ROWS

    def stop(self, value: Path, /) -> None:
        log("Web.stop")

    def fingerprint(self, value: Path, /) -> object:
        return value.read_text()


# A stock of one case on Web. Its restore takes each row of the case away.
class Table(Checkpoints[Path, int], Fingerprints[Path]):
    def __init__(self, rows: Path = use(Web)) -> None:
        self.rows = rows

    def open(self) -> Path:
        return self.rows

    def checkpoint(self, value: Path, /) -> int:
        return len(value.read_text())

    def restore(self, value: Path, mark: int, /) -> None:
        value.write_text(value.read_text()[:mark])

    def fingerprint(self, value: Path, /) -> object:
        return value.read_text()


# Its restore puts nothing back.
class Idle(Table):
    def restore(self, value: Path, mark: int, /) -> None:
        pass


# A shared stock on Web.
class Shop(Shared[str], Fingerprints[str]):
    def __init__(self, rows: Path = use(Web)) -> None:
        self.rows = rows

    def start(self) -> str:
        log(f"Shop.start on {self.rows.name}")
        return "shop"

    def stop(self, value: str, /) -> None:
        log("Shop.stop")

    def fingerprint(self, value: str, /) -> object:
        return 0


# A shared stock on Web that reads the rows of Web too.
class Counts(Shop):
    def fingerprint(self, value: str, /) -> object:
        return len(self.rows.read_text())


# What its start reads stays after its stop.
class Kept(Shared[Path], Fingerprints[Path]):
    def start(self) -> Path:
        log("Kept.start")
        rows = Path("../kept.txt")
        rows.touch()
        return rows

    def stop(self, value: Path, /) -> None:
        log("Kept.stop")

    def fingerprint(self, value: Path, /) -> object:
        return value.read_text()


# Its second start fails, since its stop leaves the file.
class Once(Kept):
    def start(self) -> Path:
        log("Once.start")
        rows = Path("../once.txt")
        rows.touch(exist_ok=False)
        return rows


# Each start after the first one gives a row, since its stop leaves the file.
class KeptLate(Web):
    def start(self) -> Path:
        rows = super().start()
        kept = Path("../kept-late.txt")
        rows.write_text("x" * kept.exists())
        kept.touch()
        return rows
