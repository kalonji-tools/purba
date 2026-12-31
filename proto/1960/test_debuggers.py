"""Each way to call the debugger, each held at its prompt for longer than the limit."""

import pdb
import time


def test_set_trace() -> None:
    name = "set_trace"
    pdb.set_trace()
    time.sleep(1.5)
    assert name == "set_trace"


def fails() -> str:
    try:
        raise ValueError("no")
    except ValueError as error:
        pdb.post_mortem(error.__traceback__)
    return "post_mortem"


def test_post_mortem() -> None:
    name = fails()
    assert name == "post_mortem"


def test_calls_none_and_hangs() -> None:
    time.sleep(300)
    got = 1
    assert got == 1
