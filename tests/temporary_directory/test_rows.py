from folders import append, own


def test_both_write() -> None:
    row = own() / "row"
    assert append(row) == 1
    assert append(row) == 2


def test_only_the_second_writes() -> None:
    row = own() / "row"
    row.write_text("x")
    assert len(row.read_text()) == 1
    assert append(row) == 2


# Two forks write, so purba puts the directory back twice.
def test_the_second_and_the_third_write() -> None:
    row = own() / "row"
    other = own() / "other"
    row.write_text("x")
    assert len(row.read_text()) == 1
    assert append(row) == 2
    assert append(other) == 1
