import time

from purba import use
from stocks import log
from test_faults import Right


# Each call stays below the limit of 2 seconds, and no two of them do together.
class Slow(Right):
    def start(self) -> object:
        time.sleep(1.1)
        return "up"

    def stop(self, value: object, /) -> None:
        time.sleep(1.1)
        log("Slow.stop")

    def fingerprint(self, value: object, /) -> object:
        time.sleep(1.1)
        return 0


def test_slow(value: object = use(Slow)) -> None:
    time.sleep(1.1)
    got = value
    assert got == "up"
