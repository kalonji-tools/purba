import json
import os
from pathlib import Path

from purba import Fingerprints, Samples, use


class Late(Samples[Path], Fingerprints[Path]):
    """Its fingerprint reads a key that the act or a reading removes."""

    def sample(self):
        path = Path(f"../late-{os.getpid()}.json")
        path.write_text('{"rows": 1}')
        return path

    def discard(self, value, /):
        value.unlink()

    def fingerprint(self, value, /):
        return json.loads(value.read_text())["rows"]


def drop(path):
    path.write_text("{}")
    return True


def test_before(late: Path = use(Late)) -> None:
    drop(late)

    assert late.read_text() == "{}"


def test_after(late: Path = use(Late)) -> None:
    late.write_text('{"rows": 2}')

    assert drop(late) == True


def test_after_the_second(late: Path = use(Late)) -> None:
    late.write_text('{"rows": 2}')

    assert late.exists() == True
    assert drop(late) == True


class Coro(Samples[int], Fingerprints[int]):
    asked = 0

    def sample(self):
        return 1

    def discard(self, value, /):
        pass

    def fingerprint(self, value, /):
        async def later():
            return value

        return later()


def test_coroutine(one: int = use(Coro)) -> None:
    two = [one, one]

    assert two == [1, 1]
