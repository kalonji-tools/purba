"""cashews' tests/test_add_prefix.py, ported to oxitest.

Each test runs once per backend case, ``memory`` and ``transactional``. The
``raw_backend`` fixture in ``__fixtures__.py`` reads the case id to pick one.
"""

from dataclasses import dataclass
from typing import TYPE_CHECKING
from unittest.mock import ANY, Mock

import oxitest as oxi
from cashews import Cache
from cashews.helpers import add_prefix

if TYPE_CHECKING:
    # pyright and ty read oxitest's `Fixture[T]` as `Fixture`, not `T` (see NOTES.md).
    type Fixture[T] = T
else:
    from oxitest import Fixture


@dataclass(frozen=True)
class BackendCase:
    backend: str


# The original conftest fixture's `params=["memory", "transactional"]`.
_backends = oxi.parametrize(
    memory=BackendCase(backend="memory"),
    transactional=BackendCase(backend="transactional"),
)


# Arranged on each test, not autouse: oxitest refuses an async autouse fixture
# at function lifetime, and it must be async to depend on `cache`.
@oxi.fixture(lifetime="function")
async def _add_prefix(cache: Fixture[Cache], target: Fixture[Mock]) -> None:
    cache.add_middleware(add_prefix("prefix!"))


@_backends
@oxi.arrange("_add_prefix")
async def test_add_prefix_get(backend: str, cache: Fixture[Cache], target: Fixture[Mock]) -> None:
    await cache.get(key="key")
    target.get.assert_called_once_with(key="prefix!key", default=None)


@_backends
@oxi.arrange("_add_prefix")
async def test_add_prefix_set(backend: str, cache: Fixture[Cache], target: Fixture[Mock]) -> None:
    await cache.set(key="key", value="value")
    target.set.assert_called_once_with(
        key="prefix!key",
        value=ANY,
        exist=None,
        expire=None,
    )


@_backends
@oxi.arrange("_add_prefix")
async def test_add_prefix_ping(backend: str, cache: Fixture[Cache], target: Fixture[Mock]) -> None:
    await cache.ping()
    target.ping.assert_called_once_with(message=b"PING")


@_backends
@oxi.arrange("_add_prefix")
async def test_add_prefix_get_many(backend: str, cache: Fixture[Cache], target: Fixture[Mock]) -> None:
    await cache.get_many("key")
    target.get_many.assert_called_once_with("prefix!key")


@_backends
@oxi.arrange("_add_prefix")
async def test_add_prefix_set_many(backend: str, cache: Fixture[Cache], target: Fixture[Mock]) -> None:
    await cache.set_many({"key": "value"})
    target.set_many.assert_called_once_with(pairs={"prefix!key": ANY}, expire=None)


@_backends
@oxi.arrange("_add_prefix")
async def test_add_prefix_delete(backend: str, cache: Fixture[Cache], target: Fixture[Mock]) -> None:
    await cache.delete("key")
    target.delete.assert_called_once_with(key="prefix!key")


@_backends
@oxi.arrange("_add_prefix")
async def test_add_prefix_delete_match(backend: str, cache: Fixture[Cache], target: Fixture[Mock]) -> None:
    await cache.delete_match("key")
    target.delete_match.assert_called_once_with(pattern="prefix!key")


@_backends
@oxi.arrange("_add_prefix")
async def test_add_prefix_delete_many(backend: str, cache: Fixture[Cache], target: Fixture[Mock]) -> None:
    await cache.delete_many("key")
    target.delete_many.assert_called_once_with("prefix!key")
