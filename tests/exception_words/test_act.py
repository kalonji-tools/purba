def stack(books: int) -> int:
    error = ValueError("no shelf")
    error.add_note("a shelf holds ten books")
    raise error


def test_count() -> None:
    count = 1
    got = counts + 1
    assert got == 2


def test_stack() -> None:
    got = stack(11)
    assert got == 11
