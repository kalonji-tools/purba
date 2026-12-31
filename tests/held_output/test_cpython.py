def test_passes() -> None:
    print("before the source")
    compile("1 is 1", "made.py", "eval")
    got = 1
    assert got == 1


# purba: known_failure[the shop rounds down]
def test_known_failure() -> None:
    compile("1 is 1", "made.py", "eval")
    got = 1
    assert got == 2


def test_passes_later() -> None:
    print("HIDDEN of a pass after CPython wrote")
    got = 1
    assert got == 1
