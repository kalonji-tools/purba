from pathlib import Path


# purba: suppress[file-changed-in-tree] this case shows the departure
def test_suppressed():
    got = Path("made.txt").write_text("a")
    assert got == 1
