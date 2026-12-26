import os
import random
with open(os.environ["DRAWS"], "a") as _out:
    _out.write("load\n")


def test_p() -> None:
    got = os.getpid() > 0
    assert got == True


def test_q() -> None:
    got = os.getpid() > 0
    assert got == True
