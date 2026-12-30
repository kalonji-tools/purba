import threading
from contextlib import contextmanager
from pathlib import Path


@contextmanager
def scratch():
    path = Path("scratch.txt")
    path.write_text("a")
    try:
        yield path
    finally:
        path.unlink()


def test_replayed() -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    with scratch() as path:
        got = path.read_text()

        assert got == "a"
        assert len(got) == 1


def test_next() -> None:
    got = 1 + 1

    assert got == 2
