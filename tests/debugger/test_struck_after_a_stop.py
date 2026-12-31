import os
import signal
import time

PURBA = os.getppid()


# A signal can come just before a sleep, which then takes its whole time.
def wait() -> None:
    while True:
        time.sleep(0.1)


def test_one() -> None:
    print("before the stop")
    breakpoint()
    try:
        os.kill(PURBA, signal.SIGTERM)
        wait()
    except KeyboardInterrupt:
        print("closing", flush=True)
        os.kill(PURBA, signal.SIGTERM)
        wait()
