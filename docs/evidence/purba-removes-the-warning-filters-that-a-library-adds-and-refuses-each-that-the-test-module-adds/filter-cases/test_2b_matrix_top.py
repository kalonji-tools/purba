import scipy.sparse
from app import matrix


def test_scipy_at_the_top() -> None:
    got = matrix()
    assert got == [[1, 2]]
