import os
import signal
import time

HEARD = []
signal.signal(signal.SIGUSR1, lambda signum, frame: HEARD.append(signum))


def test_hears_its_own_signal() -> None:
    os.kill(os.getpid(), signal.SIGUSR1)
    assert len(HEARD) == 1


def test_sleeps() -> None:
    time.sleep(60)
    assert 1 == 1
