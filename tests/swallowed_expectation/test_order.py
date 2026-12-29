from contextlib import suppress


class Closed(Exception):
    pass


def lend(book):
    raise Closed(f"no {book}")


def test_between():
    count = 1
    with suppress(Closed):
        assert count == 2
        assert lend("Dune") == "Dune"
    assert count == 3


def test_nested():
    count = 1
    with suppress(Closed):
        with suppress(Closed):
            assert lend("Dune") == "Dune"
        assert lend("Emma") == "Emma"
    assert count == 1
