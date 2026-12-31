import os
import signal
import time
from pathlib import Path

PURBA = os.getppid()


# A signal can come just before a sleep, which then takes its whole time.
def wait() -> None:
    while True:
        time.sleep(0.1)


# A pipe holds less than this text.
def test_one() -> None:
    print("x" * 300_000)
    try:
        os.kill(PURBA, signal.SIGTERM)
        wait()
    except KeyboardInterrupt:
        Path("../struck").touch()
        os.kill(PURBA, signal.SIGTERM)
        wait()
    assert time.time() == 0
