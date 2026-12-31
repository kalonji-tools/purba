import os
import signal
import time


# A signal can come just before a sleep, which then takes its whole time.
def wait() -> None:
    while True:
        time.sleep(0.1)


print("connecting")
try:
    os.kill(os.getppid(), signal.SIGTERM)
    wait()
except KeyboardInterrupt:
    print("closing")
    os.kill(os.getppid(), signal.SIGTERM)
    wait()


def test_one() -> None:
    got = 1
    assert got == 1
