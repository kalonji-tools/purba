import tempfile
from pathlib import Path


def lock() -> str:
    box = Path(tempfile.gettempdir()) / "box"
    box.mkdir()
    (box / "key").write_text("1")
    box.chmod(0o500)
    return box.name


def test_refused() -> None:
    got = lock()
    assert got == "box"
