import tempfile
from pathlib import Path


# The bats test puts the temporary directory of each case in the tree.
def test_writes_in_its_directory() -> None:
    here = Path(tempfile.gettempdir())
    got = (here / "row").write_text("a")
    assert (got, here.parent.name) == (1, "tmp")


def test_makes() -> None:
    got = Path("made.txt").write_text("a")
    assert got == 1
