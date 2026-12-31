from pathlib import Path

Path("second.txt").write_text("a")


def test_next() -> None:
    got = Path("second.txt").read_text()
    assert got == "a"
