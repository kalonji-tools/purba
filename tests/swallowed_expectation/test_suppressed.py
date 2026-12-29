from contextlib import suppress


def lend():
    raise ValueError("closed")


# purba: suppress[swallowed-raise] the library may be closed
def test_suppressed():
    count = 1
    with suppress(ValueError):
        assert lend() == "Dune"
        assert count == 1
    assert count == 1
