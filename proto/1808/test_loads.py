import time

print("load writes")
try:
    time.sleep(60)
finally:
    print("load holds the first interrupt back")
    time.sleep(60)


def test_after() -> None:
    assert time is not None
