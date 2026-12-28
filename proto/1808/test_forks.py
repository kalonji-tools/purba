import os
import signal
import time


def test_forks() -> None:
    print("forks writes")
    if os.fork() == 0:
        signal.signal(signal.SIGINT, signal.SIG_IGN)
        signal.signal(signal.SIGHUP, signal.SIG_IGN)
        time.sleep(4)
        os.abort()
    try:
        time.sleep(60)
    except KeyboardInterrupt:
        time.sleep(60)
    got = 1
    assert got == 1


def test_fails() -> None:
    got = 1
    assert got == 2
