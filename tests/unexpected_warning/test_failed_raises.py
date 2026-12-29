from purba import raises


def lend():
    shelf = open(__file__)
    raise ValueError("closed")


# purba: known_failure[the library is closed]
def test_known():
    with raises(ValueError, match="open"):
        lend()
