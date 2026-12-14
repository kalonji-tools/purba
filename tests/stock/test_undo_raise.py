from pathlib import Path

from purba import Checkpoints, Fingerprints, use
from stocks import Server


class Stuck(Checkpoints[Path, int], Fingerprints[Path]):
    def open(self) -> Path:
        rows = Path("stuck.txt")
        rows.touch()
        return rows

    def checkpoint(self, value: Path, /) -> int:
        return 0

    def restore(self, value: Path, mark: int, /) -> None:
        raise OSError("database is locked")

    def fingerprint(self, value: Path, /) -> object:
        return value.read_text().splitlines()


def test_stuck(url: str = use(Server), rows: Path = use(Stuck)) -> None:
    got = rows.read_text()
    assert got == ""
