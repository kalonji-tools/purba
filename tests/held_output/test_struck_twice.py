import os
import signal
import time

PURBA = os.getppid()


# A signal can come just before a sleep, which then takes its whole time.
def wait() -> None:
    while True:
        time.sleep(0.1)


def test_one() -> None:
    print("connecting")
    try:
        os.kill(PURBA, signal.SIGTERM)
        wait()
    except KeyboardInterrupt:
        print("closing")
        os.kill(PURBA, signal.SIGTERM)
        wait()
    assert time.time() == 0
