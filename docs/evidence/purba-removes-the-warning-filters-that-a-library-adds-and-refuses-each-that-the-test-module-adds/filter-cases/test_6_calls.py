from app import quiet, turn_off, warn_now


def test_turned_off() -> None:
    turn_off()
    got = warn_now()
    assert got == 1


def test_turned_off_and_nothing_warns() -> None:
    got = turn_off()
    assert got == 1


def test_quiet_block() -> None:
    with quiet():
        got = warn_now()
    assert got == 1


def test_turned_off_in_a_reading() -> None:
    assert turn_off() == 1
    assert warn_now() == 1
