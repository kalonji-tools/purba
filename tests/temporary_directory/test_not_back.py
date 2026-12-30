from pathlib import Path

from folders import count, drop_the_copy, own

# The third expectation counts its readings.


def test_would_pass() -> None:
    (own() / "row").write_text("1")
    assert own().is_dir() is True
    assert drop_the_copy() == "dropped"
    assert count("third") == 1


def test_would_fail() -> None:
    (own() / "row").write_text("1")
    assert own().is_dir() is False
    assert drop_the_copy() == "dropped"


def drop_both(row: Path) -> str:
    row.unlink()
    return drop_the_copy()


def drop_and_add(seen: list[int]) -> int:
    drop_the_copy()
    seen.append(1)
    return len(seen)


# Read alone, the second expectation gives 1.
def test_would_differ() -> None:
    seen: list[int] = []
    assert seen.append(1) is None
    assert drop_and_add(seen) == 2


# With no put-back, the first expectation finds no file.
def test_would_raise() -> None:
    row = own() / "row"
    row.write_text("1")
    assert row.read_text() == "1"
    assert drop_both(row) == "dropped"
