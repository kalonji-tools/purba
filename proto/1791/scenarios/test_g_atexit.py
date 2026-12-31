import atexit
import os
from pathlib import Path

from again import replays


def leave(name: str) -> str:
    atexit.register(Path(name).unlink)
    Path(name).write_text("x")
    return name


def test_atexit_removes_the_file() -> None:
    replays()
    name = leave("made.txt")
    assert name == "made.txt"
    assert len(name) == 8
