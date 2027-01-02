from pathlib import Path

from own import meets, started, until
from purba import Fingerprints, Samples, use


class Name(Samples[str], Fingerprints[str]):
    def sample(self) -> str:
        return "a name"

    def discard(self, value: str, /) -> None:
        pass

    def fingerprint(self, value: str, /) -> object:
        return value


def test_writes() -> None:
    until(lambda: "beside" in started())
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


# No case runs beside this one, which takes no stock.
def test_writes_between() -> None:
    between = Path("between.txt")
    between.write_text("between")
    assert between.read_text() == "between"


def test_alone_again(name: str = use(Name)) -> None:
    assert Path("between.txt").read_text() == "between"


def test_writes_again() -> None:
    until(lambda: "beside again" in started())
    Path("written.txt").write_text("side by side, again")
    assert meets("writes again", "beside again") == "writes again"


def test_beside_again() -> None:
    assert meets("beside again", "writes again") == "beside again"
