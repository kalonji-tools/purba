import pdb
import time


# Each prompt stands for longer than the limit.
def test_breakpoint() -> None:
    n = 1
    breakpoint()
    assert n == 1


def test_set_trace() -> None:
    n = 1
    pdb.set_trace()
    assert n == 1


def fails() -> int:
    try:
        raise ValueError
    except ValueError as error:
        pdb.post_mortem(error.__traceback__)
    return 1


def test_post_mortem() -> None:
    n = fails()
    time.sleep(2.5)
    assert n == 1


def test_calls_no_debugger() -> None:
    time.sleep(60)
    assert 1 == 1
