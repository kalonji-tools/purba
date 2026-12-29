from contextlib import suppress


def lend():
    raise ValueError("closed")


lend.__code__ = lend.__code__.replace(co_linetable=b"")


def test_no_line():
    with suppress(ValueError):
        lend()
    count = 1
    assert count == 1
