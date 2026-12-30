from processes import leave


def serve() -> int:
    leave("sleep", "20")
    return 8001


# A process of its own reads the second expectation alone, and calls `serve` again.
def test_serves() -> None:
    got = 1 + 1
    assert got == 2
    assert serve() == 8001
