from purba import use
from stocks import Unwatched


def test_elsewhere(n: int = use(Unwatched)) -> None:
    got = n
    assert got == 1
