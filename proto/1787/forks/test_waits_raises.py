import os

child = os.fork()
if child:
    os.waitpid(child, 0)
    raise RuntimeError("only in the process that purba started")


def test_one() -> None:
    assert 1 == 1
