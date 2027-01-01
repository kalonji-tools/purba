from typing import assert_type

from own import Books, Notes, double
from purba import Fingerprints, Samples, case, use


def plain() -> int:
    return 1


class Plain(Samples[list[int]], Fingerprints[list[int]]):
    def sample(self) -> list[int]:
        return []

    def discard(self, value: list[int], /) -> None: ...
    def fingerprint(self, value: list[int], /) -> object:
        return tuple(value)


assert_type(use(double, number=1), int)
assert_type(use(plain), int)
assert_type(use(Notes), list[str])
assert_type(use(Books), list[str])
assert_type(use(Plain), list[int])


async def test_typed(number: int, notes: list[str] = use(Notes)) -> None: ...


typed = case(test_typed, number=1)
