import os
import time


def test_hangs() -> None:
    try:
        time.sleep(30)
    finally:
        with open(os.environ["MARK"], "a") as mark:
            mark.write("finally ran\n")
    got = 1
    assert got == 1
