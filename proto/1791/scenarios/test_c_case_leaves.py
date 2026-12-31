import subprocess

from again import replays


STARTED = []


def start() -> int:
    STARTED.append(subprocess.Popen(["sleep", "60"]))
    return STARTED[-1].pid


def test_leaves_one_each_time() -> None:
    replays()
    pid = start()
    assert pid > 0
    assert pid > 1
    assert pid > 2


# purba: suppress[process-left-alive] the daemon stops by itself
def test_leaves_one_and_says_why() -> None:
    replays()
    pid = start()
    assert pid > 0
    assert pid > 1
    assert pid > 2
