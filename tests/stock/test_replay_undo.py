import threading
from pathlib import Path

from purba import Checkpoints, Fingerprints, use
from stocks import Server, log


# Its restore raises from its second undo on, which is the undo of the first
# replay.
class Picky(Checkpoints[Path, int], Fingerprints[Path]):
    def open(self) -> Path:
        log("Picky.open")
        rows = Path("../picky.txt")
        rows.touch()
        return rows

    def checkpoint(self, value: Path, /) -> int:
        return 0

    def restore(self, value: Path, mark: int, /) -> None:
        log("Picky.restore")
        done = Path("../restored")
        if done.exists():
            raise OSError("database is locked")
        done.touch()

    def fingerprint(self, value: Path, /) -> object:
        log("Picky.fingerprint")
        return value.read_text().splitlines()


# A thread alive at the first expectation makes a replay read each later one.
# The case reads `seen` as 0, and the replay of `seen == 1` reads 1, since the
# restore of the case left `restored`.
def test_picky(url: str = use(Server), rows: Path = use(Picky)) -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    got = len(rows.read_text())
    seen = len(list(Path("..").glob("restored")))
    assert got == 0
    assert seen == 1
    assert got == 2
