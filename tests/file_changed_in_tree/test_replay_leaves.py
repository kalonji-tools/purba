import threading
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path


@contextmanager
def scratch() -> Iterator[Path]:
    path = Path("scratch.txt")
    path.write_text("a")
    try:
        yield path
    finally:
        path.unlink()


# The case removes its file. The replay ends at its expectation, inside the `with`.
def test_replayed() -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    with scratch() as path:
        got = path.read_text()
        assert len(got) == 1
        assert got == "a"


def test_next() -> None:
    got = Path("scratch.txt").read_text()
    assert got == "a"


def test_makes() -> None:
    got = Path("made.txt").write_text("a")
    assert got == 1
