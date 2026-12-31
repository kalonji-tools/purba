from pathlib import Path

from purba import Checkpoints, Fingerprints, use


class Rows(Checkpoints[Path, str], Fingerprints[Path]):
    def open(self) -> Path:
        return Path("rows.txt")

    def checkpoint(self, value: Path, /) -> str:
        return value.read_text()

    def restore(self, value: Path, mark: str, /) -> None:
        value.write_text(mark)

    def fingerprint(self, value: Path, /) -> object:
        return value.read_text()


def test_adds(rows: Path = use(Rows)) -> None:
    with rows.open("a") as text:
        text.write("two\n")
    got = rows.read_text()
    assert got == "one\ntwo\n"
