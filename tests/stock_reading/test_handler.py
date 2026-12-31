import signal

from purba import Fingerprints, Samples, use


class TooLate(Exception):
    pass


def ring(signum: int, frame: object) -> None:
    raise TooLate("too late")


# The signal lands in its fingerprint before the reading.
class Before(Samples[list[int]], Fingerprints[list[int]]):
    taken = 0
    rings = 1

    def sample(self) -> list[int]:
        return []

    def discard(self, value: list[int], /) -> None:
        pass

    def fingerprint(self, value: list[int], /) -> object:
        self.taken += 1
        if self.taken == self.rings:
            signal.raise_signal(signal.SIGUSR1)
        return tuple(value)


class After(Before):
    rings = 2


class Print:
    def __ne__(self, other: object) -> bool:
        signal.raise_signal(signal.SIGUSR1)
        return False


class Compared(Before):
    def fingerprint(self, value: list[int], /) -> object:
        return Print()


def test_before(rows: list[int] = use(Before)) -> None:
    signal.signal(signal.SIGUSR1, ring)
    rows.append(1)
    assert rows == [1]


def test_after(rows: list[int] = use(After)) -> None:
    signal.signal(signal.SIGUSR1, ring)
    rows.append(1)
    assert rows == [1]


def test_compared(rows: list[int] = use(Compared)) -> None:
    signal.signal(signal.SIGUSR1, ring)
    rows.append(1)
    assert rows == [1]


class Shown:
    def __repr__(self) -> str:
        signal.raise_signal(signal.SIGUSR1)
        return "Shown()"


class Shows(Before):
    def fingerprint(self, value: list[int], /) -> object:
        return Shown()


def test_shown(rows: list[int] = use(Shows)) -> None:
    signal.signal(signal.SIGUSR1, ring)
    rows.append(1)
    assert rows == [1]
