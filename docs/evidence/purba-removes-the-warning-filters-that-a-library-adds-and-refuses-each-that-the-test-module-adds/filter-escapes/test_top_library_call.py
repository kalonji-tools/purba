from app import turn_off, warn_now

turn_off()
GOT = warn_now()


def test_got() -> None:
    got = GOT + 1
    assert got == 2
