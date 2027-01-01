import os
import signal
import subprocess
from pathlib import Path

from purba import Fingerprints, Shared, use
from stocks import Kept, log

STARTED: list[subprocess.Popen[bytes]] = []


# Each stock below names in a method what it does wrong, and is right in the others.
class Right(Shared[object], Fingerprints[object]):
    def start(self) -> object:
        return "up"

    def stop(self, value: object, /) -> None:
        pass

    def fingerprint(self, value: object, /) -> object:
        return 0


class NoStart(Right):
    def start(self) -> object:
        log("NoStart.start")
        print("looking for a port", flush=True)
        raise OSError("no port")


# A Popen holds a lock, which pickle refuses. Python warns of one that nothing keeps.
class GivesProcess(Right):
    def start(self) -> object:
        STARTED.append(subprocess.Popen(["sleep", "60"]))
        Path("../pid").write_text(str(STARTED[0].pid))
        return STARTED[0]


class NoPrint(Right):
    def fingerprint(self, value: object, /) -> object:
        print("asking", flush=True)
        raise OSError("no reply")


class Ends(Kept):
    def fingerprint(self, value: Path, /) -> object:
        with value.open() as rows:
            return rows.read()


class Dies(Right):
    def start(self) -> object:
        return os.getpid()


def test_no_start(value: object = use(NoStart)) -> None:
    got = value
    assert got == "up"


def test_no_start_later(value: object = use(NoStart)) -> None:
    got = value
    assert got == "up"


def test_gives_process(value: object = use(GivesProcess)) -> None:
    got = value
    assert got == "up"


def test_no_print(value: object = use(NoPrint)) -> None:
    got = value
    assert got == "up"


def test_no_print_later(value: object = use(NoPrint)) -> None:
    got = value
    assert got == "up"


def test_ends(rows: Path = use(Ends)) -> None:
    rows.unlink()
    got = rows.exists()
    assert got == False


def test_ends_later(rows: Path = use(Ends)) -> None:
    got = rows.read_text()
    assert got == ""


def test_kills(pid: int = use(Dies)) -> None:
    Path("../killed").write_text(str(pid))
    os.kill(pid, signal.SIGKILL)
    got = type(pid).__name__
    assert got == "int"


def test_kills_later(pid: int = use(Dies)) -> None:
    got = str(pid) == Path("../killed").read_text()
    assert got is False
