import os
import signal
import subprocess
import time
from pathlib import Path

from purba import Checkpoints, Fingerprints, Shared, use
from stocks import log


def reaches(place: str) -> None:
    """Hangs here when the test of bats names this place, and says so in `../marker`. It logs
    the interrupt that it catches."""
    hangs = os.environ.get("HANGS", "")
    if hangs.removesuffix(" twice") == place:
        Path("../marker").touch()
        try:
            time.sleep(20)
        except KeyboardInterrupt:
            log("interrupted")
            if not hangs.endswith(" twice"):
                raise
            time.sleep(20)


def keeps(pid: int) -> None:
    with Path("../pids").open("a") as pids:
        pids.write(f"{pid}\n")


# It starts a program, as a server does. The file `../pids` holds the pid of each start and
# of its program.
class Served(Shared[str], Fingerprints[str]):
    def start(self) -> str:
        log("start")
        keeps(os.getpid())
        reaches("start")
        if Path("../changed").exists() and os.environ.get("HANGS") == "again":
            Path("../again").touch()
            Path("../marker").touch()
        Path("../changed").unlink(missing_ok=True)
        self.program = subprocess.Popen(["sleep", "30"])
        keeps(self.program.pid)
        return "up"

    def stop(self, value: str, /) -> None:
        log("stop" if self.program.poll() is None else "stop after the program ended")
        reaches("stop")
        self.program.terminate()
        self.program.wait()
        log("stopped")

    def fingerprint(self, value: str, /) -> object:
        log("fingerprint")
        reaches("fingerprint")
        return Path("../changed").exists()


class Row(Checkpoints[str, None], Fingerprints[str]):
    def __init__(self, served: str = use(Served)) -> None:
        self.served = served

    def open(self) -> str:
        return self.served

    def checkpoint(self, value: str, /) -> None:
        return None

    def restore(self, value: str, mark: None, /) -> None:
        log("restore")

    def fingerprint(self, value: str, /) -> object:
        return 0


def test_hangs(value: str = use(Row)) -> None:
    log("the test")
    reaches("test")
    got = value
    assert got == "up"


def test_changes(value: str = use(Served)) -> None:
    Path("../changed").touch()
    reaches("test")
    got = value
    assert got == "up"


def test_later(value: str = use(Served)) -> None:
    log("the later test")
    reaches("later test")
    got = value
    assert got == "up"


def test_takes(value: str = use(Served)) -> None:
    got = value
    assert got == "up"


# purba runs it again alone, since test_takes took Served before it. That run sleeps when
# the test of bats names the place `again`, and takes the same path as the first.
def test_changes_again(value: str = use(Served)) -> None:
    Path("../changed").touch()
    time.sleep(20 * Path("../again").exists())
    got = value
    assert got == "up"


class Interrupted(Served):
    def start(self) -> str:
        signal.raise_signal(signal.SIGINT)
        return super().start()


def test_interrupted_start(value: str = use(Interrupted)) -> None:
    log("the test")
    got = value
    assert got == "up"


# Its fingerprint after the case interrupts itself.
class InterruptedLater(Served):
    def fingerprint(self, value: str, /) -> object:
        if Path("../ran").exists():
            signal.raise_signal(signal.SIGINT)
        return 0


def test_interrupted_fingerprint(value: str = use(InterruptedLater)) -> None:
    Path("../ran").touch()
    got = value
    assert got == "up"
