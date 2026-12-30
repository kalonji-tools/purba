from pathlib import Path

Path("loaded.txt").write_text("a")


def test_one() -> None:
    got = Path("loaded.txt").read_text()

    assert got == "a"
