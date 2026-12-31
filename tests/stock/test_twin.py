from pathlib import Path

from purba import Checkpoints, Fingerprints, use
from stocks import log


# A class of another module, with the name of the stock that test_leak.py
# leaves changed.
class Leaky(Checkpoints[Path, int], Fingerprints[Path]):
    def open(self) -> Path:
        log("test_twin.Leaky.open")
        rows = Path("../twin.txt")
        rows.touch()
        return rows

    def checkpoint(self, value: Path, /) -> int:
        return 0

    def restore(self, value: Path, mark: int, /) -> None:
        value.write_text("")

    def fingerprint(self, value: Path, /) -> object:
        return value.read_text().splitlines()


def test_twin(rows: Path = use(Leaky)) -> None:
    got = rows.read_text()
    assert got == ""
