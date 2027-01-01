import time


def test_one() -> None:
    try:
        time.sleep(30)
    finally:
        time.sleep(30)
    assert 1 == 1
