class Shelf:
    def __del__(self):
        raise RuntimeError("the shelf is open")


def count(name):
    Shelf()
    return len(name)


def test_refused():
    size = count("Emma")
    assert size == 4
