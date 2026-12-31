import atexit
import time


@atexit.register
def ends() -> None:
    print("of the end")
    time.sleep(60)


def test_passes() -> None:
    assert 1 == 1
