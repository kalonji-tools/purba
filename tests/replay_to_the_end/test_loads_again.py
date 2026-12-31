import threading
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path

from again import count

# A thread that the load leaves alive makes each case, and each replay, load the module.
threading.Thread(target=threading.Event().wait, daemon=True).start()


# Only the run of the case removes its file.
@contextmanager
def cache(run: int) -> Iterator[Path]:
    path = Path("cache.txt")
    path.write_text("a")
    yield path
    if run == 1:
        path.unlink()


def test_a_replay_leaves_a_file() -> None:
    with cache(count("loads")) as path:
        assert path.name == "cache.txt"
        assert path.read_text() == "a"
        assert path.suffix == ".txt"
