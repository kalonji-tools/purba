import tempfile
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path

from again import count, replayed


# Only the run of the case unlocks its folder.
@contextmanager
def locked(run: int) -> Iterator[Path]:
    box = Path(tempfile.gettempdir()) / "box"
    box.mkdir()
    (box / "key").write_text("1")
    box.chmod(0o500)
    yield box
    if run == 1:
        box.chmod(0o700)


def test_a_replay_leaves_a_lock() -> None:
    replayed()
    with locked(count("directory")) as box:
        assert box.name == "box"
        assert box.is_dir() is True
        assert (box / "key").read_text() == "1"
