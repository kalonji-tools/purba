from pathlib import Path

from own import meets
from purba import Fingerprints, Samples, use


class Name(Samples[str], Fingerprints[str]):
    def sample(self) -> str:
        return "a name"

    def discard(self, value: str, /) -> None:
        pass

    def fingerprint(self, value: str, /) -> object:
        return value


def test_writes() -> None:
    Path("written.txt").write_text("side by side")
    assert meets("writes", "beside") == "writes"


def test_beside() -> None:
    assert meets("beside", "writes") == "beside"


# purba runs this one alone, after a file changed side by side.
def test_alone(name: str = use(Name)) -> None:
    assert Path("written.txt").read_text() == "side by side"


def test_writes_alone(name: str = use(Name)) -> None:
    alone = Path("alone.txt")
    alone.write_text(name)
    assert alone.read_text() == "a name"
