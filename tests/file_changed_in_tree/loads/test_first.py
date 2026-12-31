from pathlib import Path

Path("first.txt").write_text("a")


def test_next() -> None:
    got = Path("first.txt").read_text()
    assert got == "a"


def test_makes() -> None:
    got = Path("made.txt").write_text("a")
    assert got == 1
