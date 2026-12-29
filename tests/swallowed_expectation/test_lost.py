from contextlib import nullcontext, suppress


class Closed(Exception):
    pass


class Loud:
    def __eq__(self, other):
        raise Closed("no equal")


class Quiet:
    def __enter__(self):
        return self

    def __exit__(self, *raised):
        return True


def lend():
    raise Closed("the library is closed")


def test_call():
    count = 1
    with suppress(Closed):
        assert lend() == "Dune"
    assert count == 1


def test_operator():
    book = Loud()
    count = 1
    with suppress(Closed):
        assert book == "Dune"
    assert count == 1


def test_not():
    count = 1
    with suppress(Closed):
        assert not lend()
    assert count == 1


def test_all():
    count = 1
    with suppress(Closed):
        assert all(book == "Dune" for book in lend())
    assert count == 1


def test_outer_swallows():
    count = 1
    with suppress(Closed):
        with nullcontext():
            assert lend() == "Dune"
    assert count == 1


def test_two_items():
    count = 1
    with Quiet(), nullcontext():
        assert lend() == "Dune"
    assert count == 1


def test_after_one_that_holds():
    count = 1
    with suppress(Closed):
        assert count == 1
        assert lend() == "Dune"


def test_alone():
    with suppress(Closed):
        assert lend() == "Dune"


def test_nothing_raises():
    count = 1
    with suppress(Closed):
        assert count == 1
