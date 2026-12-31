print("the module says this")
compile("1 is 1", "made.py", "eval")


def test_one() -> None:
    print("HIDDEN of a pass")
    got = 1
    assert got == 1
