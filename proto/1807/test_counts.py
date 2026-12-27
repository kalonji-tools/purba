"""Each case takes SIGINT and SIGTERM with a handler of its own, and writes to the terminal how many came."""

import signal
import time

CAME = []


def count(name: str) -> int:
    for signum in (signal.SIGINT, signal.SIGTERM):
        signal.signal(signum, lambda signum, _: CAME.append(signum))
    time.sleep(3)
    with open("/dev/tty", "w") as terminal:
        terminal.write(f"{name} took {len(CAME)}\n")
    return 1


def test_one() -> None:
    got = count("one")
    assert got == 1


def test_two() -> None:
    got = count("two")
    assert got == 1


def test_three() -> None:
    got = count("three")
    assert got == 1
