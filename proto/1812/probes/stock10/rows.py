from pathlib import Path

from purba import Checkpoints, Fingerprints


class Rows(Checkpoints[Path, int], Fingerprints[Path]):
    def open(self) -> Path:
        rows = Path("rows.txt")
        rows.touch()
        return rows

    def checkpoint(self, value: Path, /) -> int:
        return len(value.read_text().splitlines())

    def restore(self, value: Path, mark: int, /) -> None:
        kept = value.read_text().splitlines()[:mark]
        value.write_text("".join(f"{row}\n" for row in kept))

    def fingerprint(self, value: Path, /) -> object:
        return value.read_text().splitlines()
