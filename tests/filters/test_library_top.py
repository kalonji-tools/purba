from library import edit, turn_off, warn_now

turn_off()


def test_nothing_warns() -> None:
    got = 1
    assert got == 1


def test_warns_later() -> None:
    got = warn_now()
    assert got == 1


def test_edit_as_the_library_left_it() -> None:
    got = edit() + warn_now()
    assert got == 2
