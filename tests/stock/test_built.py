import json
from dataclasses import dataclass

from purba import Fingerprints, Samples, use


class Parsed(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        return json.loads("{")

    def discard(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


# A dataclass writes its __init__ for it, with no source of its own.
@dataclass
class Config(Samples[str], Fingerprints[str]):
    url: str

    def sample(self) -> str:
        return self.url

    def discard(self, value: str, /) -> None:
        pass

    def fingerprint(self, value: str, /) -> object:
        return value


def test_parsed(n: int = use(Parsed)) -> None:
    got = n
    assert got == 1


def test_config(url: str = use(Config)) -> None:
    got = url
    assert got == "x"
