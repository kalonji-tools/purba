# purba: known_failure[the shop rounds down]
def test_does_not_hold() -> None:
    print("of the known failure")
    got = 1
    assert got == 2


# purba: known_failure[the shop rounds up]
def test_holds() -> None:
    print("of the one that holds")
    got = 1
    assert got == 1
