from kept import Kept, Lazy, Leaky, Marked, Opened, Printed, Streamy, Stuck, Twice
from purba import use


def test_sample(kept: int = use(Kept), lazy: int = use(Lazy)) -> None:
    got = lazy
    assert got == 1


def test_stream(stream: int = use(Streamy)) -> None:
    got = stream
    assert got == 1


# Kept undoes after Leaky, so its discard shows that the undo goes on.
def test_discard(kept: int = use(Kept), leaky: int = use(Leaky)) -> None:
    got = leaky
    assert got == 1


def test_restore(rows: list[int] = use(Stuck)) -> None:
    got = rows
    assert got == []


def test_fingerprint(rows: list[int] = use(Twice)) -> None:
    got = rows
    assert got == []


# The coroutine of the fingerprint above left Twice unchecked, so this case waits.
def test_later(rows: list[int] = use(Twice)) -> None:
    got = rows
    assert got == []


def test_open(rows: list[int] = use(Opened)) -> None:
    got = rows
    assert got == []


def test_first(rows: list[int] = use(Printed)) -> None:
    got = rows
    assert got == []


def test_checkpoint(rows: list[int] = use(Marked)) -> None:
    got = rows
    assert got == []
