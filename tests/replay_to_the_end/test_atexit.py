import atexit
from pathlib import Path

from again import replayed


def write(name: str) -> Path:
    path = Path(name)
    path.write_text("a")
    atexit.register(path.unlink)
    return path


def test_removes_its_file_at_exit() -> None:
    replayed()
    path = write("made.txt")
    assert path.name == "made.txt"
    assert path.read_text() == "a"


def test_next() -> None:
    got = Path("made.txt").exists()
    assert got is False
