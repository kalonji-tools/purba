import os
import time

# https://docs.python.org/3/library/sys.html#sys.breakpointhook
os.environ["PYTHONBREAKPOINT"] = "0"


def test_breakpoint_that_does_nothing() -> None:
    breakpoint()
    time.sleep(60)
    assert 1 == 1
