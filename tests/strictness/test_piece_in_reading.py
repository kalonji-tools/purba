from purba import raises


def refuses():
    with raises(ValueError, match="invalid"):
        int("x")
    return True


def test_refused():
    assert refuses() is True
