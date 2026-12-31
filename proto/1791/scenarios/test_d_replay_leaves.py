import os
import subprocess
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path

from again import replays


def first() -> bool:
    try:
        Path(os.environ["SCEN_FLAG"]).open("x").close()
    except FileExistsError:
        return False
    return True


@contextmanager
def helper() -> Iterator[int]:
    process = subprocess.Popen(["sleep", "60"])
    yield process.pid
    if first():
        process.kill()
        process.wait()


def test_only_a_replay_leaves_one() -> None:
    replays()
    with helper() as pid:
        assert pid > 0
        assert pid > 1
        assert pid > 2
