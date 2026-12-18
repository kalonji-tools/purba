from purba import raises


def shelve():
    return "Dune"


# purba: known_failure[the shelf raises nothing yet]
def test_known():
    with raises(KeyError, match="Dune"):
        shelve()
