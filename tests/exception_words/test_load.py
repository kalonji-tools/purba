count = 0
try:
    total = counts + 1
except NameError as error:
    error.add_note("the module keeps a count")
    raise


def test_total() -> None:
    got = total
    assert got == 1
