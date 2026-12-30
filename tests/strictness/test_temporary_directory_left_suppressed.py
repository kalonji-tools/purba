import tempfile
from pathlib import Path


def lock() -> str:
    box = Path(tempfile.gettempdir()) / "box"
    box.mkdir()
    (box / "key").write_text("1")
    box.chmod(0o500)
    return box.name


# purba: suppress[temporary-directory-left] this case shows the departure
def test_suppressed() -> None:
    got = lock()
    assert got == "box"
