import atexit
import os
import signal
import threading
import time
from pathlib import Path

from purba import Checkpoints, Fingerprints, use

PURBA = os.getppid()


# Its value is the file `../row`, which holds `clean` before the test and after the undo.
class Row(Checkpoints[Path, None], Fingerprints[Path]):
    def open(self) -> Path:
        row = Path("../row")
        row.write_text("clean")
        return row

    def checkpoint(self, value: Path, /) -> None:
        return None

    def restore(self, value: Path, checkpoint: None, /) -> None:
        value.write_text("clean")

    def fingerprint(self, value: Path, /) -> object:
        return value.read_text()


# Its undo takes half a second after `killed` makes the file `../resumed`, in short sleeps,
# since a long one can end while a Ctrl-Z holds it.
class Slow(Row):
    def restore(self, value: Path, checkpoint: None, /) -> None:
        Path("../undoing").touch()
        while not Path("../resumed").exists():
            time.sleep(0.01)
        for _ in range(50):
            time.sleep(0.01)
        super().restore(value, checkpoint)


# Says that the test got here, and outlives each wait of `killed`.
def hangs() -> None:
    Path("../marker").touch()
    time.sleep(60)


def test_call(row: Path = use(Row)) -> None:
    atexit.register(Path("../atexit").touch)
    row.write_text("dirty")
    hangs()
    assert row.read_text() == "dirty"


def test_slow(row: Path = use(Slow)) -> None:
    row.write_text("dirty")
    hangs()
    assert row.read_text() == "dirty"


def test_blocks(row: Path = use(Row)) -> None:
    signal.pthread_sigmask(signal.SIG_BLOCK, [signal.SIGTERM])
    row.write_text("dirty")
    hangs()
    assert row.read_text() == "dirty"


def test_alone(row: Path = use(Row)) -> None:
    case = os.getpid()

    def got() -> int:
        if os.getpid() != case:
            hangs()
        return 1

    row.write_text("dirty")
    assert row.read_text() == "dirty"
    assert got() == 1


def test_replay(row: Path = use(Row)) -> None:
    def got() -> int:
        if Path("../ran").exists():
            hangs()
        Path("../ran").touch()
        return 1

    # A thread alive at the first expectation makes a replay read each later one.
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    row.write_text("dirty")
    assert row.read_text() == "dirty"
    assert got() == 1


def test_ignores(row: Path = use(Row)) -> None:
    signal.signal(signal.SIGUSR1, signal.SIG_IGN)
    row.write_text("dirty")
    hangs()
    assert row.read_text() == "dirty"


# purba passes the SIGHUP on. Only the guard sends SIGTERM.
def test_hears() -> None:
    asked = []
    signal.signal(signal.SIGHUP, lambda signum, frame: None)
    signal.signal(signal.SIGTERM, lambda signum, frame: asked.append(signum))
    os.kill(PURBA, signal.SIGHUP)
    time.sleep(0.5)
    Path("../asked").write_text(f"{len(asked)} SIGTERM")
    assert 1 == 1


def test_ends() -> None:
    assert 1 == 1
