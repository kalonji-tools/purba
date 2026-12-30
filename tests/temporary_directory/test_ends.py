import os
import signal

from folders import append, own


def test_passes() -> None:
    got = append(own() / "row")
    assert got == 1


def test_fails() -> None:
    got = append(own() / "row")
    assert got == 2


def test_raises() -> None:
    got = append(own() / "row")
    int("x")
    assert got == 1


def test_exits() -> None:
    got = append(own() / "row")
    os._exit(0)
    assert got == 1


def die() -> str:
    os.kill(os.getpid(), signal.SIGKILL)
    return "alive"


def test_is_killed() -> None:
    got = append(own() / "row")
    die()
    assert got == 1


# purba copied the directory before the process dies.
def test_is_killed_after_the_copy() -> None:
    got = append(own() / "row")
    assert got == 1
    assert die() == "alive"
