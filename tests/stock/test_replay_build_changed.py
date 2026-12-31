import threading
from pathlib import Path

from purba import Checkpoints, Fingerprints, Samples, use
from stocks import log


# Its restore empties the rows in the case, and from the replay on writes a
# row of its own.
class Scribble(Checkpoints[Path, int], Fingerprints[Path]):
    def open(self) -> Path:
        log("Scribble.open")
        rows = Path("../scribble.txt")
        rows.touch()
        return rows

    def checkpoint(self, value: Path, /) -> int:
        return 0

    def restore(self, value: Path, mark: int, /) -> None:
        log("Scribble.restore")
        done = Path("../scribbled")
        if done.exists():
            value.write_text("b\n")
            return
        done.touch()
        value.write_text("")

    def fingerprint(self, value: Path, /) -> object:
        log("Scribble.fingerprint")
        return value.read_text().splitlines()


# The build of the case leaves `built`, so only the build of the replay raises.
class Late(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        log("Late.sample")
        if Path("../built").exists():
            raise OSError("down in the replay")
        Path("../built").touch()
        return 1

    def discard(self, value: int, /) -> None:
        log("Late.discard")

    def fingerprint(self, value: int, /) -> object:
        return value


# A thread alive at the first expectation makes a replay read each later one.
# The build of the replay of `got > 0` stops, and its undo leaves a row.
def test_writes(rows: Path = use(Scribble), n: int = use(Late)) -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    got = n
    assert got == 1
    assert got > 0
    assert got < 2


def test_reads(rows: Path = use(Scribble)) -> None:
    got = rows.read_text()
    assert got == ""
