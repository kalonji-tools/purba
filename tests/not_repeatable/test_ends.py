import os
import signal

from runs import count, replayed


# Each run after the case ends itself before its first expectation.
def test_ends() -> None:
    runs = count("ends")
    os.kill(os.getpid(), [0, signal.SIGKILL][runs > 1])
    replayed()
    assert runs > 0
    assert runs == 1
