print("HIDDEN of a load")
print("HIDDEN with no newline", end="")


def test_one() -> None:
    got = 1
    assert got == 1


def test_two() -> None:
    print("of the case")
    got = 1
    assert got == 2
