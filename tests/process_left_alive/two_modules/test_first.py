import atexit

from processes import leave

STARTS = "until [ -e ../later ]; do sleep 0.01; done; sleep 20 >/dev/null 2>&1 & echo $! >>../pids"


def test_leaves_one_after_the_check() -> None:
    atexit.register(leave, "sh", "-c", STARTS)
    got = 1 + 1
    assert got == 2
