import os
import signal

CASE = []


class Slow:
    def __init__(self, at):
        self.at = at

    def __eq__(self, other):
        if os.getpid() not in CASE and other == 3:
            os.kill(os.getpid(), signal.SIGINT)
            signal.signal(signal.SIGINT, signal.SIG_DFL)
            signal.pthread_sigmask(signal.SIG_UNBLOCK, {signal.SIGINT})
        return True


def test_one():
    CASE.append(os.getpid())
    n, slow = 1, Slow(0)
    assert n == 1
    assert slow == 2
    assert slow == 3


def test_two():
    assert 1 == 1
