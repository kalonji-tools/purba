from pathlib import Path

from purba import Checkpoints, Fingerprints, Samples, use


def wipe(value: Path) -> None:
    raise OSError("database is locked")


# Its restore raises in a function that it calls.
class Nested(Checkpoints[Path, int], Fingerprints[Path]):
    def open(self) -> Path:
        rows = Path("../nested.txt")
        rows.touch()
        return rows

    def checkpoint(self, value: Path, /) -> int:
        return 0

    def restore(self, value: Path, mark: int, /) -> None:
        wipe(value)

    def fingerprint(self, value: Path, /) -> object:
        return value.read_text().splitlines()


# Its discard raises in the standard library, since its file does not exist.
class Gone(Samples[Path], Fingerprints[Path]):
    def sample(self) -> Path:
        return Path("gone.txt")

    def discard(self, value: Path, /) -> None:
        value.read_text()

    def fingerprint(self, value: Path, /) -> object:
        return value.name


def test_nested(rows: Path = use(Nested)) -> None:
    got = rows.read_text()
    assert got == ""


def test_gone(path: Path = use(Gone)) -> None:
    got = path.name
    assert got == "gone.txt"
