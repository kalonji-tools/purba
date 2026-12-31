from pathlib import Path

from purba import Checkpoints, Fingerprints, use


class Rows(Checkpoints[Path, int], Fingerprints[Path]):
    def open(self) -> Path:
        path = Path("../rows.txt")
        path.touch()
        return path

    def checkpoint(self, value: Path, /) -> int:
        return len(value.read_text())

    def restore(self, value: Path, mark: int, /) -> None:
        value.write_text(value.read_text()[:mark])

    def fingerprint(self, value: Path, /) -> object:
        return value.read_text()


class Sold(Exception):
    def __init__(self, rows: Path) -> None:
        self.rows = rows

    def __str__(self) -> str:
        text = self.rows.read_text().removesuffix(", soap")
        self.rows.write_text(f"{text}, soap")
        return f"the rows are {text}"


def test_text(rows: Path = use(Rows)) -> None:
    rows.write_text("tea, milk")
    raise Sold(rows)


def test_later(rows: Path = use(Rows)) -> None:
    assert rows.read_text() == ""
