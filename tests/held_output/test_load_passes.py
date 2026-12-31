print("HIDDEN of a load")
print("HIDDEN with no newline", end="")


def test_passes() -> None:
    print("HIDDEN of a pass")
    got = 1
    assert got == 1


def test_fails() -> None:
    print("of the case")
    got = 1
    assert got == 2
