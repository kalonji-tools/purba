from pathlib import Path

from purba import Checkpoints, Fingerprints, use
from stocks import Leaky, Server


class Over(Checkpoints[Path, int], Fingerprints[Path]):
    def __init__(self, rows: Path = use(Leaky)) -> None:
        self.rows = rows

    def open(self) -> Path:
        return self.rows

    def checkpoint(self, value: Path, /) -> int:
        return 0

    def restore(self, value: Path, mark: int, /) -> None:
        pass

    def fingerprint(self, value: Path, /) -> object:
        return value.read_text().splitlines()


def test_other_module(rows: Path = use(Leaky)) -> None:
    Path("../other").touch()
    got = rows.read_text()
    assert got == ""


def test_through_stock(rows: Path = use(Over)) -> None:
    Path("../through").touch()
    got = rows.read_text()
    assert got == ""


# Another stock of the module of `Leaky`, which no case left changed.
def test_other_stock(url: str = use(Server)) -> None:
    got = url
    assert got == "url"
