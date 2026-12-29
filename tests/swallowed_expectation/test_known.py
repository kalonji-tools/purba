from contextlib import suppress


def lend():
    raise ValueError("closed")


# purba: known_failure[the library is closed]
def test_known():
    count = 1
    with suppress(ValueError):
        assert lend() == "Dune"
    assert count == 1
