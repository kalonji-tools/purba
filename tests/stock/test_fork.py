import os

from purba import Checkpoints, Fingerprints, Samples, use
from stocks import log

# The process that writes a line: the case's, or the child of its fork.
WHO = ["case"]


def fork() -> int:
    if pid := os.fork():
        os.waitpid(pid, 0)
    else:
        WHO[0] = "child"
    return 1


def late() -> int:
    log(f"late {WHO[0]}")
    if WHO[0] == "child":
        raise OSError("down")
    return 2


class First(Samples[str], Fingerprints[str]):
    def sample(self) -> str:
        log(f"First.sample {WHO[0]}")
        return "first"

    def discard(self, value: str, /) -> None:
        log(f"First.discard {WHO[0]}")

    def fingerprint(self, value: str, /) -> object:
        return value


class Second(Samples[str], Fingerprints[str]):
    def sample(self) -> str:
        log(f"Second.sample {WHO[0]}")
        return "second"

    def discard(self, value: str, /) -> None:
        log(f"Second.discard {WHO[0]}")

    def fingerprint(self, value: str, /) -> object:
        return value


class Rows(Checkpoints[int, int], Fingerprints[int]):
    def open(self) -> int:
        log(f"Rows.open {WHO[0]}")
        return 0

    def checkpoint(self, value: int, /) -> int:
        log(f"Rows.checkpoint {WHO[0]}")
        return value

    def restore(self, value: int, mark: int, /) -> None:
        log(f"Rows.restore {WHO[0]}")

    def fingerprint(self, value: int, /) -> object:
        log(f"Rows.fingerprint {WHO[0]}")
        return value


# purba: suppress[second-path] the child of the fork returns from the test
def test_in_call(first: str = use(First), rows: int = use(Rows)) -> None:
    fork()
    got = (first, rows)
    assert got == ("first", 0)


def test_in_build(first: str = use(First), n: int = use(fork), second: str = use(Second)) -> None:
    got = (first, n, second)
    assert got == ("first", 1, "second")


def test_in_stopped_build(first: str = use(First), n: int = use(fork), m: int = use(late)) -> None:
    got = (first, n, m)
    assert got == ("first", 1, 2)
