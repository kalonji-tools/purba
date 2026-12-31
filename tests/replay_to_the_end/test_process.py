from collections.abc import Iterator
from contextlib import contextmanager

from again import count, replayed, start


# Only the run of the case ends its process.
@contextmanager
def helper(run: int) -> Iterator[int]:
    process = start()
    yield process.pid
    if run == 1:
        process.kill()
        process.wait()


def test_a_replay_leaves_a_process() -> None:
    replayed()
    with helper(count("process")) as pid:
        assert pid > 0
        assert pid > 1
        assert pid > 2
