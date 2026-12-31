from pathlib import Path


def test_refused():
    got = Path("made.txt").write_text("a")
    assert got == 1
