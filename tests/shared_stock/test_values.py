from purba import use
from test_faults import Right


class Refusal(Exception):
    def __init__(self, why: str, code: int) -> None:
        super().__init__(why)
        self.code = code


# pickle takes the value, and cannot make it again, since it keeps one argument of the two.
class GivesRefusal(Right):
    def start(self) -> object:
        return Refusal("no port", 3)


# Longer than a pipe holds.
class Long(Right):
    def start(self) -> object:
        return "x" * 300_000

    def fingerprint(self, value: object, /) -> object:
        return value


class Nothing(Right):
    def start(self) -> object:
        return None


class Talks(Right):
    def start(self) -> object:
        print("listening", flush=True)
        return "up"

    def fingerprint(self, value: object, /) -> object:
        print("asked", flush=True)
        return 0


def test_refusal(value: object = use(GivesRefusal)) -> None:
    got = type(value).__name__
    assert got == "Refusal"


def test_long(value: object = use(Long)) -> None:
    got = len(str(value))
    assert got == 300_000


def test_nothing(value: object = use(Nothing)) -> None:
    got = value
    assert got is None


def test_talks(value: object = use(Talks)) -> None:
    got = value
    assert got == "down"
