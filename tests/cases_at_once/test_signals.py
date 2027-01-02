import os
import signal
import time
from pathlib import Path

from own import log, started, until

HOW = os.environ.get("HOW", "")


# Each of the three sleeps once all of them run, and its cleanup tells so in the log. The
# signal comes half a second later, since CPython can skip a `finally` when a signal handler
# raises in a `while` loop.
def hangs(name: str) -> None:
    print(f"what {name} wrote")
    try:
        log(f"+{name}")
        until(lambda: started() >= {"one", "two", "three"})
        if name == "two":
            time.sleep(0.5)
            Path("../marker").touch()
            if HOW == "itself":
                os.kill(os.getpid(), signal.SIGTERM)
        time.sleep(60)
    finally:
        if HOW == "goes on":
            time.sleep(60)
        if HOW == "slowly" and name != "one":
            time.sleep(2)
        log(f"-{name}")


def test_one() -> None:
    hangs("one")


def test_two() -> None:
    hangs("two")


def test_three() -> None:
    hangs("three")


def test_never_starts() -> None:
    log("+never")
    assert 1 == 1
