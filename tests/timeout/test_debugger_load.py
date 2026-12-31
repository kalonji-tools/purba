import time

breakpoint()


# A breakpoint that the tester sets at the prompt can stop each test of the module.
def test_waits() -> None:
    time.sleep(2.5)
    assert 1 == 1
