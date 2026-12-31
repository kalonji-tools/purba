import os

# https://docs.python.org/3/library/sys.html#sys.breakpointhook
os.environ["PYTHONBREAKPOINT"] = "time.sleep"


def test_waits_longer_than_the_limit() -> None:
    breakpoint(3)
    assert 1 == 1
