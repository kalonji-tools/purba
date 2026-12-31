from typing import assert_type

from purba import Checkpoints, Fingerprints, Samples, case, use


class Pool: ...


async def pool() -> Pool:
    return Pool()


def plain() -> int:
    return 1


class Users(Samples[list[str]], Fingerprints[list[str]]):
    def __init__(self, pool: Pool = use(pool)) -> None: ...
    async def sample(self) -> list[str]:
        return []

    async def discard(self, value: list[str], /) -> None: ...
    async def fingerprint(self, value: list[str], /) -> object:
        return tuple(value)


class Rows(Checkpoints[dict[str, int], int], Fingerprints[dict[str, int]]):
    async def open(self) -> dict[str, int]:
        return {}

    async def checkpoint(self, value: dict[str, int], /) -> int:
        return len(value)

    async def restore(self, value: dict[str, int], mark: int, /) -> None: ...
    def fingerprint(self, value: dict[str, int], /) -> object:
        return tuple(value)


class Sync(Samples[list[int]], Fingerprints[list[int]]):
    def sample(self) -> list[int]:
        return []

    def discard(self, value: list[int], /) -> None: ...
    def fingerprint(self, value: list[int], /) -> object:
        return tuple(value)


assert_type(use(pool), Pool)
assert_type(use(plain), int)
assert_type(use(Users), list[str])
assert_type(use(Rows), dict[str, int])
assert_type(use(Sync), list[int])


async def test_one(n: int, pool: Pool = use(pool)) -> None: ...


one = case(test_one, 1)
