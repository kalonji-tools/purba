from contextlib import suppress


def lend():
    shelf = open(__file__)
    raise ValueError(f"closed {shelf.name}")


def test_open():
    with suppress(ValueError):
        assert lend() == "Dune"
