import os

if os.fork() == 0:
    raise RuntimeError("only in the child")


def test_one() -> None:
    assert 1 == 1
