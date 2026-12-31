import os
import signal
import time


def test_sends_itself_the_signal() -> None:
    os.kill(os.getpid(), signal.SIGUSR1)
    assert 1 == 1


def test_blocks_the_signal() -> None:
    signal.pthread_sigmask(signal.SIG_BLOCK, [signal.SIGUSR1])
    time.sleep(60)
    assert 1 == 1
