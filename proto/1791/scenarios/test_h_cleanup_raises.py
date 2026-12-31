from collections.abc import Iterator
from contextlib import contextmanager

from again import replays


class Mock:
    def __init__(self) -> None:
        self.left = ["/a", "/b"]

    def get(self, url: str) -> int:
        self.left.remove(url)
        return 200


@contextmanager
def requests() -> Iterator[Mock]:
    mock = Mock()
    yield mock
    if mock.left:
        raise RuntimeError(f"never requested: {mock.left}")


def test_each_request_is_answered() -> None:
    replays()
    with requests() as mock:
        assert mock.get("/a") == 200
        assert mock.get("/b") == 200
