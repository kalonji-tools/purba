import subprocess
from pathlib import Path

from purba import use
from test_faults import Right

STARTED: list[subprocess.Popen[bytes]] = []


def sleeps(seconds: int) -> None:
    """Starts a program, and keeps it, since Python warns of one that nothing keeps."""
    STARTED.append(subprocess.Popen(["sleep", str(seconds)]))
    with Path("../pids").open("a") as pids:
        pids.write(f"{STARTED[-1].pid}\n")


class StopRaises(Right):
    def start(self) -> object:
        Path("../busy").unlink(missing_ok=True)
        return "up"

    def stop(self, value: object, /) -> None:
        print("closing", flush=True)
        raise OSError("still busy")

    def fingerprint(self, value: object, /) -> object:
        return Path("../busy").exists()


class LeavesOne(Right):
    def start(self) -> object:
        sleeps(61)
        return "up"


class LeavesTwo(Right):
    def start(self) -> object:
        sleeps(62)
        sleeps(62)
        return "up"


# It writes in the folder of the run, and its stop removes that.
class Wheel(Right):
    def start(self) -> object:
        Path("../used").unlink(missing_ok=True)
        Path("dist").mkdir()
        Path("dist/a.whl").touch()
        return Path("dist/a.whl")

    def stop(self, value: Path, /) -> None:
        value.unlink()
        Path("dist").rmdir()

    def fingerprint(self, value: object, /) -> object:
        return Path("../used").exists()


def test_stop_raises(value: object = use(StopRaises)) -> None:
    got = value
    assert got == "up"


def test_leaves_one(value: object = use(LeavesOne)) -> None:
    got = value
    assert got == "up"


def test_leaves_two(value: object = use(LeavesTwo)) -> None:
    got = value
    assert got == "up"


def test_wheel(wheel: Path = use(Wheel)) -> None:
    got = wheel.exists()
    assert got == True


def test_wheel_later(wheel: Path = use(Wheel)) -> None:
    got = wheel.exists()
    assert got == True
