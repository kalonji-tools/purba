from __future__ import annotations

import os
import random
from typing import TYPE_CHECKING
from unittest.mock import Mock

import pytest

from cashews import Cache
from cashews.backends.memory import Memory
from cashews.backends.transaction import TransactionBackend

if TYPE_CHECKING:  # pragma: no cover
    from cashews.backends.interface import Backend


@pytest.fixture(scope="session")
def backend_factory():
    def factory(backend_cls: type[Backend], *args, **kwargs):
        backend = backend_cls(*args, **kwargs)
        return backend

    return factory


@pytest.fixture(
    name="raw_backend",
    # scope="session",
    params=[
        "memory",
        "transactional",
    ],
)
async def _backend(request, backend_factory):
    if request.param == "transactional":
        backend = TransactionBackend(backend_factory(Memory))
    else:
        backend = backend_factory(Memory, check_interval=0.01)
    try:
        await backend.init()
        await backend.clear()
        yield backend, request.param
    finally:
        await backend.close()


@pytest.fixture(name="target")
def _target(raw_backend):
    backend, _ = raw_backend
    return Mock(wraps=backend, is_full_disable=False)


@pytest.fixture()
async def cache(target: Mock, raw_backend):
    await target.clear()
    target.reset_mock()
    cache = Cache(name=raw_backend[1])
    cache._add_backend(target)
    return cache
