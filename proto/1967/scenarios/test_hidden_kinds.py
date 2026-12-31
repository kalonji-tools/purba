"""A known failure, silent and beside a warning of CPython."""


# purba: known_failure[the shop rounds down]
def test_known_failure() -> None:
    print("HIDDEN of a known failure")
    got = 1
    assert got == 2


# purba: known_failure[the shop rounds down]
def test_known_failure_and_cpython_warns() -> None:
    print("beside a warning of CPython")
    compile("1 is 1", "made.py", "eval")
    got = 1
    assert got == 2
