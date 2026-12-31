import tempfile
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path

from again import replays


class Hits:
    def __init__(self) -> None:
        self.count = 0

    def hit(self) -> int:
        self.count += 1
        return 1


@contextmanager
def locked() -> Iterator[Hits]:
    hits = Hits()
    box = Path(tempfile.gettempdir()) / "box"
    box.mkdir()
    (box / "key").write_text("x")
    box.chmod(0o500)
    yield hits
    if hits.count == 3:
        box.chmod(0o700)


def test_the_unlock_needs_each_hit() -> None:
    replays()
    with locked() as hits:
        assert hits.hit() == 1
        assert hits.hit() > 0
        assert hits.hit() < 2
