from pathlib import Path


def test_passes() -> None:
    got = Path("passed.txt").write_text("a")
    assert got == 1


def test_fails() -> None:
    got = Path("failed.txt").write_text("a")
    assert got == 2


def test_raises() -> None:
    Path("raised.txt").write_text("a")
    raise ValueError("no")


def test_next() -> None:
    got = Path("passed.txt").read_text()
    assert got == "a"
