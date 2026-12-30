import sys

import hot


def test_hot():
    got = hot.hot(20000)
    sys.stderr.write(f"{got:.2f} us per block\n")
    assert got > 0
