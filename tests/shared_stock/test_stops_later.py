from pathlib import Path

from purba import use
from test_faults import Right
from test_stops import StopRaises, Wheel


# Each of its fingerprints writes in the folder of the run.
class Writes(Right):
    def fingerprint(self, value: object, /) -> object:
        with Path("prints.txt").open("a") as prints:
            prints.write("x")
        return 0


def test_busy(value: object = use(StopRaises)) -> None:
    Path("../busy").touch()
    got = value
    assert got == "up"


def test_busy_later(value: object = use(StopRaises)) -> None:
    got = value
    assert got == "up"


def test_uses_the_wheel(wheel: Path = use(Wheel)) -> None:
    Path("../used").touch()
    got = wheel.exists()
    assert got == True


def test_no_stock() -> None:
    got = Path("dist").exists()
    assert got == False


def test_writes(value: object = use(Writes)) -> None:
    got = value
    assert got == "up"


def test_no_stock_later() -> None:
    got = Path("prints.txt").exists()
    assert got == True
