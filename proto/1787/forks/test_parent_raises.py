import os

if os.fork() != 0:
    raise RuntimeError("only in the parent")


def test_one() -> None:
    assert 1 == 1
