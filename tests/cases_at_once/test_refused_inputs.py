from own import meets
from purba import Fingerprints, Samples, use


class NoDiscard(Samples[str], Fingerprints[str]):
    def sample(self) -> str:
        return "a name"

    def fingerprint(self, value: str, /) -> object:
        return value


def test_no_discard(name: str = use(NoDiscard)) -> None:
    assert name.upper() == "A NAME"


# Python has no signature for `type`.
def test_no_signature(name: object = use(type)) -> None:
    assert repr(name) == "a name"


def test_one() -> None:
    assert meets("one") == "one"


def test_two() -> None:
    assert meets("two") == "two"
