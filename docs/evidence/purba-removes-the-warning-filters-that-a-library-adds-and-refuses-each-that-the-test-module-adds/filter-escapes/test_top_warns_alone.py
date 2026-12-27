from app import warn_now

GOT = warn_now()


def test_got() -> None:
    got = GOT + 1
    assert got == 2
