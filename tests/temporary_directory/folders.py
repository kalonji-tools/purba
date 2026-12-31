import shutil
import tempfile
import threading
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path


def own() -> Path:
    return Path(tempfile.gettempdir())


# The directory that purba gave the case, for a test that removes it, or that locks it or
# its parent. Without one, that path is the folder of every program, such as `/tmp`.
def given() -> Path:
    here = own()
    if not here.name.startswith("purba-"):
        raise RuntimeError(f"purba gave the case no directory, and {here} is not its own")
    return here


# Counts this run of the act, or this reading, beside the folder where the run starts.
def count(name: str) -> int:
    runs = Path(f"../{name}.runs")
    with runs.open("a") as file:
        file.write("run\n")
    return len(runs.read_text().splitlines())


# A thread alive at the first expectation makes a replay read each later one.
def replayed() -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()


def append(path: Path) -> int:
    with path.open("a") as file:
        file.write("x")
    return len(path.read_text())


def lock(box: Path, mode: int = 0o500) -> Path:
    box.mkdir()
    (box / "key").write_text("1")
    box.chmod(mode)
    return box


@contextmanager
def locked(box: Path) -> Iterator[Path]:
    lock(box)
    try:
        yield box
    finally:
        box.chmod(0o700)


# Makes the put-back fail. Not each machine lets a test make a file of another user, so
# this removes the copy that purba puts back.
def drop_the_copy() -> str:
    shutil.rmtree(f"{given()}.first", ignore_errors=True)
    return "dropped"
