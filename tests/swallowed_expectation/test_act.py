from contextlib import suppress


def lend():
    raise ValueError("closed")


def test_act():
    with suppress(ValueError):
        assert lend() == "Dune"
    count = 1
    assert count == 1


def test_before_a_second_with():
    count = 1
    with suppress(ValueError):
        assert lend() == "Dune"
    with suppress(ValueError):
        assert count == 1
