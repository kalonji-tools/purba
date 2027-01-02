import time

from purba import Fingerprints, Samples, use
from turns import ASKS, STOPPED, until


class Name(Samples[str], Fingerprints[str]):
    def sample(self) -> str:
        return "a name"

    def discard(self, value: str, /) -> None:
        pass

    def fingerprint(self, value: str, /) -> object:
        return value


# It runs alone, and its turn of the debugger ends with it.
def test_alone(name: str = use(Name)) -> None:
    breakpoint()
    upper = name.upper()
    assert upper == "A NAME"


def test_first() -> None:
    breakpoint()
    STOPPED.touch()
    until(ASKS)
    time.sleep(0.3)
    breakpoint()
    got = 1
    assert got == 1


def test_second() -> None:
    until(STOPPED)
    ASKS.touch()
    breakpoint()
    got = 1
    assert got == 1
