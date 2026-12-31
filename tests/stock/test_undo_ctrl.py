from pathlib import Path

from purba import Checkpoints, Fingerprints, Samples, use
from stocks import Breaks, Server, log


# Its own `KeyboardInterrupt`, which no signal caused, stops its discard.
class Snaps(Samples[str], Fingerprints[str]):
    def sample(self) -> str:
        log("Snaps.sample")
        return "snaps"

    def discard(self, value: str, /) -> None:
        log("Snaps.discard")
        raise KeyboardInterrupt

    def fingerprint(self, value: str, /) -> object:
        return value


# Its own `KeyboardInterrupt`, which no signal caused, stops its fingerprint
# once its restore ran.
class Flinch(Checkpoints[Path, int], Fingerprints[Path]):
    restored = False

    def open(self) -> Path:
        log("Flinch.open")
        rows = Path("../flinch.txt")
        rows.touch()
        return rows

    def checkpoint(self, value: Path, /) -> int:
        return 0

    def restore(self, value: Path, mark: int, /) -> None:
        log("Flinch.restore")
        self.restored = True

    def fingerprint(self, value: Path, /) -> object:
        log("Flinch.fingerprint")
        if self.restored:
            raise KeyboardInterrupt
        return value.read_text().splitlines()


def test_breaks(url: str = use(Server), rows: Path = use(Breaks)) -> None:
    got = rows.read_text()
    assert got == ""


def test_snaps(snaps: str = use(Snaps)) -> None:
    got = snaps
    assert got == "snaps"


def test_flinch(rows: Path = use(Flinch)) -> None:
    got = rows.read_text()
    assert got == ""


def test_later(rows: Path = use(Flinch)) -> None:
    Path("../later").touch()
    got = rows.read_text()
    assert got == ""


# The run goes on, since no signal caused any `KeyboardInterrupt`.
def test_next() -> None:
    total = 1
    assert total == 1
