from purba import Fingerprints, Samples, use


# The raise sits in a frame with no `self`, since Python 3.12 asks
# `hasattr(self, name)` for its suggestion, and `Odd.__getattr__` raises again.
# https://github.com/python/cpython/blob/v3.12.15/Lib/traceback.py#L1098-L1100
def marker(name: str) -> object:
    try:
        return names
    except NameError as error:
        error.add_note("a marker reads its name")
        raise


class Odd:
    def __getattr__(self, name: str) -> object:
        return marker(name)


class Rack(Samples[int], Fingerprints[int]):
    sample = Odd()

    def discard(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


def test_rack(n: int = use(Rack)) -> None:
    got = n
    assert got == 0
