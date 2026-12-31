import atexit
import tempfile
from pathlib import Path

from folders import own
from purba import use


def folder() -> Path:
    return Path(tempfile.mkdtemp())


def test_a_fixture_builds_in_the_directory(made: Path = use(folder)) -> None:
    got = made.parent == own()
    assert got is True


def log(here: Path) -> None:
    (here / "log").write_text("end")
    Path("../wrote").write_text("end")


# Python calls `log` as the process ends.
def test_writes_as_it_ends() -> None:
    here = own()
    atexit.register(log, here)
    assert here.is_dir() is True
