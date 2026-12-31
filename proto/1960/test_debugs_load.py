"""A module that calls the debugger as it loads."""

import time

NAME = "load"
breakpoint()


def test_runs_past_the_limit() -> None:
    time.sleep(1.5)
    got = NAME
    assert got == "load"
