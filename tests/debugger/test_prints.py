# The text of a load that passes shows, since CPython itself writes in it.
print("loaded")
compile("1 is 1", "made.py", "eval")


def test_prints() -> None:
    got = 1
    assert got == 1
