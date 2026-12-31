import os
import sys
import threading
import warnings
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path

from again import replays

FLAG = Path(os.environ["SCEN_FLAG"])


def fails() -> None:
    raise ValueError("in a thread")


@contextmanager
def loud() -> Iterator[int]:
    again = FLAG.exists()
    FLAG.touch()
    yield 1
    if again:
        warnings.warn("only a replay warns", UserWarning, stacklevel=2)
        threading.Thread(target=fails).start()
        sys.excepthook = print


def test_only_a_replay_warns_and_fails_in_a_thread() -> None:
    replays()
    with loud() as got:
        assert got == 1
        assert got > 0
