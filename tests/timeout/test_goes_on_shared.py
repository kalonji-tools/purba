from pathlib import Path

from own import goes_on
from purba import Fingerprints, Shared, use


class Rows(Shared[Path], Fingerprints[Path]):
    def start(self) -> Path:
        rows = Path("../shared_rows")
        rows.write_text("")
        return rows

    def stop(self, value: Path, /) -> None:
        pass

    def fingerprint(self, value: Path, /) -> object:
        return value.read_text()


def test_goes_on(rows: Path = use(Rows)) -> None:
    rows.write_text("left by test_goes_on")
    assert goes_on() == 1


def test_takes_the_rows(rows: Path = use(Rows)) -> None:
    got = rows.read_text()
    assert got == ""
