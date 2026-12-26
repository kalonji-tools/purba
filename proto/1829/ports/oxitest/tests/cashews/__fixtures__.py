"""Fixtures for the cashews add_prefix tests.

Ported from cashews' tests/conftest.py (MIT, Kryukov Dmitry). The original
``raw_backend`` is a parametrized fixture; oxitest has no fixture params, so
each test carries the two cases and ``raw_backend`` reads the case id. The
session ``backend_factory`` only called ``backend_cls(*args, **kwargs)``, so
the backends are built directly (see NOTES.md).
"""

from collections.abc import AsyncIterator
from typing import TYPE_CHECKING
from unittest.mock import Mock

import oxitest as oxi
from cashews import Cache
from cashews.backends.interface import Backend
from cashews.backends.memory import Memory
from cashews.backends.transaction import TransactionBackend

if TYPE_CHECKING:
    # pyright and ty read oxitest's `Fixture[T]` as `Fixture`, not `T` (see NOTES.md).
    type Fixture[T] = T
else:
    from oxitest import Fixture


@oxi.fixture(lifetime="function")
async def raw_backend(test: oxi.TestIdentity) -> AsyncIterator[tuple[Backend, str]]:
    """A fresh, cleared backend, chosen by the case id: ``memory`` or ``transactional``."""
    name = test.param_id
    backend: Backend
    if name == "transactional":
        backend = TransactionBackend(Memory())
    elif name == "memory":
        backend = Memory(check_interval=0.01)
    else:
        # pytest could not reach here: request.param was always one of the two.
        raise LookupError(f"raw_backend needs the case id 'memory' or 'transactional', got {name!r}")
    try:
        await backend.init()
        await backend.clear()
        yield backend, name
    finally:
        await backend.close()


# async, unlike the original: oxitest refuses a sync fixture that depends on an
# async one (see NOTES.md).
@oxi.fixture(lifetime="function")
async def target(raw_backend: Fixture[tuple[Backend, str]]) -> Mock:
    backend, _ = raw_backend
    return Mock(wraps=backend, is_full_disable=False)


@oxi.fixture(lifetime="function")
async def cache(target: Fixture[Mock], raw_backend: Fixture[tuple[Backend, str]]) -> Cache:
    await target.clear()
    target.reset_mock()
    cache = Cache(name=raw_backend[1])
    cache._add_backend(target)
    return cache
