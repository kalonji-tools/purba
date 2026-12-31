class Shelf:
    def __del__(self):
        raise RuntimeError("the shelf is open")


def count(name):
    Shelf()
    return len(name)


# purba: suppress[ignored-exception] this case shows the departure
def test_suppressed():
    size = count("Emma")
    assert size == 4
