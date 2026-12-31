import tempfile
from pathlib import Path


# The bats test puts the temporary directory of each case in the tree.
def test_locks() -> None:
    box = Path(tempfile.gettempdir()) / "box"
    box.mkdir()
    (box / "key").write_text("a")
    box.chmod(0o500)
    assert box.name == "box"


def test_makes() -> None:
    got = Path("made.txt").write_text("a")
    assert got == 1
