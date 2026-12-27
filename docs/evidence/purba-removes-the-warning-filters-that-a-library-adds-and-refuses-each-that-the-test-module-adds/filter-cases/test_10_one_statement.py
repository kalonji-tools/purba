import warnings

from app import edit, quiet, turn_off, warn_now


def library_call():
    turn_off()
    return warn_now()


def library_block():
    with quiet():
        return warn_now()


def own_edit():
    warnings.filters.insert(0, ("ignore", None, Warning, None, 0))
    return warn_now()


def test_library_call_in_the_act() -> None:
    got = library_call()
    assert got == 1


def test_library_call_in_a_reading() -> None:
    assert library_call() == 1


def test_library_block_in_the_act() -> None:
    got = library_block()
    assert got == 1


def test_library_block_in_a_reading() -> None:
    assert library_block() == 1


def test_own_edit_in_the_act() -> None:
    got = own_edit()
    assert got == 1


def test_own_edit_in_a_reading() -> None:
    assert own_edit() == 1


def test_own_edit_and_nothing_warns() -> None:
    got = len(warnings.filters.copy())
    warnings.filters.append(("ignore", None, Warning, None, 0))
    assert got > 0


def test_library_edit_and_nothing_warns() -> None:
    got = edit()
    assert got == 1
