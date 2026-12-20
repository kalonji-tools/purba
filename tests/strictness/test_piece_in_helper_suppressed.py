from purba import raises


def expect_invalid():
    with raises(ValueError, match="invalid"):
        int("x")


# purba: suppress[piece-in-helper] this case shows the departure
def test_suppressed():
    expect_invalid()
    total = 1
    assert total == 1
