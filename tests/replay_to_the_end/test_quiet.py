import threading
import warnings
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path

from again import count, replayed


def fail() -> None:
    raise ValueError("in a thread")


# The replay goes through all of this after its reading.
@contextmanager
def loud(run: int) -> Iterator[int]:
    yield run
    if run > 1:
        warnings.warn("only a replay warns", UserWarning, stacklevel=2)
        threading.Thread(target=fail).start()
        warnings.filterwarnings("ignore")
        Path("../after").touch()


def test_a_replay_is_loud_after_its_reading() -> None:
    replayed()
    with loud(count("quiet")) as run:
        assert run > 0
        assert run < 3


# A raise decides a case before its warnings do, so it has a test of its own.
@contextmanager
def raising(run: int) -> Iterator[int]:
    yield run
    if run > 1:
        Path("../raised").touch()
        raise RuntimeError("only a replay raises")


def test_a_replay_raises_after_its_reading() -> None:
    replayed()
    with raising(count("raising")) as run:
        assert run > 0
        assert run < 3
