import threading
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path

threading.Thread(target=threading.Event().wait, daemon=True).start()
Path("loaded.txt").write_text("x")


class Hits:
    def __init__(self) -> None:
        self.count = 0

    def hit(self) -> int:
        self.count += 1
        return 1


@contextmanager
def cache() -> Iterator[Hits]:
    hits = Hits()
    path = Path("cache.txt")
    path.write_text("x")
    yield hits
    if hits.count == 3:
        path.unlink()


def test_the_cleanup_needs_each_hit() -> None:
    with cache() as hits:
        assert hits.hit() == 1
        assert hits.hit() > 0
        assert hits.hit() < 2


def test_next() -> None:
    got = Path("other.txt").exists()
    assert got is False
