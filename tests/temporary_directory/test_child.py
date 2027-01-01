import os
import subprocess
import time
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path

from folders import count, own, replayed


@contextmanager
def child(script: str) -> Iterator[Path]:
    here = own()
    process = subprocess.Popen(["sh", "-c", script], cwd=here)
    try:
        yield here
    finally:
        process.kill()
        process.wait()


def soon(path: Path, size: int) -> bool:
    for _ in range(500):
        if path.exists() and path.stat().st_size > size:
            return True
        time.sleep(0.01)
    return False


# The child holds `log` open, so a new file at that path gets no line of it.
def test_a_child_that_logs() -> None:
    with child("exec >log; while :; do echo line; sleep 0.01; done") as here:
        assert soon(here / "log", 0) is True
        assert soon(here / "log", 10) is True
        assert here.is_dir() is True


# A replay would start a second child beside the first.
def test_a_child_beside_a_folder_that_is_gone() -> None:
    count("beside")
    with child("exec sleep 20") as here:
        box = here / "box"
        box.mkdir()
        os.chdir(box)
        box.rmdir()
        assert box.name == "box"
        assert box.exists() is False


# A replay ends its child too, so the child writes nothing as purba removes the directory.
# The teardown of the test makes the file `stop`, which ends a child that still runs.
def test_a_child_of_a_replay() -> None:
    replayed()
    stop = Path("../stop").absolute()
    more = f"[ $i -lt 100000 ] && [ ! -e '{stop}' ]"
    with child(f"i=0; while {more} && echo x >f$i; do i=$((i+1)); done") as here:
        assert soon(here / "f1", 0) is True
        assert soon(here / "f2", 0) is True
