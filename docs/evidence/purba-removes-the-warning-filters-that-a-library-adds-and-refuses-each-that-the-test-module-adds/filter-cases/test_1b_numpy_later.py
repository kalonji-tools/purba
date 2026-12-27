from app import lazy_numpy


def test_body() -> None:
    import numpy as np

    got = int(np.int64(3))
    assert got == 3


def test_code_under_test() -> None:
    got = lazy_numpy()
    assert got == 3


def test_reading() -> None:
    assert lazy_numpy() == 3
