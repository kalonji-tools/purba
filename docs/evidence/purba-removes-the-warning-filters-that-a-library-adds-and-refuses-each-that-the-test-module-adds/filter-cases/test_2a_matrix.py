from app import matrix, matrix_after_scipy


def test_act() -> None:
    got = matrix()
    assert got == [[1, 2]]


def test_act_after_scipy() -> None:
    got = matrix_after_scipy()
    assert got == [[1, 2]]


def test_reading() -> None:
    assert matrix() == [[1, 2]]


def test_reading_after_scipy() -> None:
    assert matrix_after_scipy() == [[1, 2]]


def test_scipy_one_line_before() -> None:
    import scipy.sparse

    got = matrix()
    assert got == [[1, 2]]
