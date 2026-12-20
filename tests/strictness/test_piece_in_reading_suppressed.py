from purba import raises


def refuses():
    with raises(ValueError, match="invalid"):
        int("x")
    return True


# purba: suppress[piece-in-reading] this case shows the departure
def test_suppressed():
    assert refuses() is True
