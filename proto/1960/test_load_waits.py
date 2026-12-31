"""A module whose load never ends."""

import time

time.sleep(300)


def test_never_runs() -> None:
    got = 1
    assert got == 1
