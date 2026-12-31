from pathlib import Path

from purba import Checkpoints, Fingerprints, use


class Rows:
    """A fingerprint whose `repr` spans one line for each row."""

    def __init__(self, rows: list[str]) -> None:
        self.rows = rows

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Rows) and other.rows == self.rows

    def __repr__(self) -> str:
        return "\n".join(["rows:", *self.rows])


class Tall(Checkpoints[Path, int], Fingerprints[Path]):
    def open(self) -> Path:
        rows = Path("../tall.txt")
        rows.write_text("x\n")
        return rows

    def checkpoint(self, value: Path, /) -> int:
        return 0

    def restore(self, value: Path, mark: int, /) -> None:
        pass

    def fingerprint(self, value: Path, /) -> object:
        return Rows(value.read_text().splitlines())


def test_tall(rows: Path = use(Tall)) -> None:
    rows.write_text("x\ny\n")
    got = rows.read_text()
    assert got == "x\ny\n"
