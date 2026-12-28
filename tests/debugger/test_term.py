import os
import signal

os.kill(os.getpid(), signal.SIGTERM)


def test_term() -> None:
    got = 1
    assert got == 1
