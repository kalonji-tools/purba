from pathlib import Path

from purba import Checkpoints, Fingerprints, Samples
from runs import count


# The third run of a test is its first extra run, which reads in order.
class Third(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        if count("third") == 3:
            raise OSError("down in run 3")
        return 0

    def discard(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


# The fourth run is the second extra run, which reads one expectation alone.
class Fourth(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        if count("fourth") == 4:
            raise OSError("down in run 4")
        return 0

    def discard(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


# Its restore puts nothing back in the third run.
class Sloppy(Checkpoints[Path, int], Fingerprints[Path]):
    def open(self) -> Path:
        self.runs = count("sloppy")
        rows = Path("../rows.txt")
        rows.touch()
        return rows

    def checkpoint(self, value: Path, /) -> int:
        return len(value.read_text().splitlines())

    def restore(self, value: Path, mark: int, /) -> None:
        if self.runs == 3:
            return
        kept = value.read_text().splitlines()[:mark]
        value.write_text("".join(f"{row}\n" for row in kept))

    def fingerprint(self, value: Path, /) -> object:
        return value.read_text().splitlines()
