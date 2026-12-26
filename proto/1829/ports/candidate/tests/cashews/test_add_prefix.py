"""A port of cashews' tests/test_add_prefix.py, with the fixtures it takes from cashews' tests/conftest.py."""

from unittest.mock import Mock

from cashews import Cache
from cashews.backends.interface import Backend
from cashews.backends.memory import Memory
from cashews.backends.transaction import TransactionBackend
from cashews.helpers import add_prefix

from purba import Fingerprints, Samples, case, use


def backend_factory():
    def factory(backend_cls: type[Backend], *args, **kwargs):
        backend = backend_cls(*args, **kwargs)
        return backend

    return factory


# The conftest's `raw_backend` yields, then closes the backend: a stock, with the close in `discard`.
class RawBackend(Samples[tuple[Backend, str]], Fingerprints[tuple[Backend, str]]):
    param = "memory"

    def __init__(self, backend_factory=use(backend_factory)):
        self.backend_factory = backend_factory

    async def sample(self):
        if self.param == "transactional":
            backend = TransactionBackend(self.backend_factory(Memory))
        else:
            backend = self.backend_factory(Memory, check_interval=0.01)
        await backend.init()
        await backend.clear()
        return backend, self.param

    async def discard(self, value):
        await value[0].close()

    async def fingerprint(self, value):
        return await value[0].get_keys_count()


# A stock's inputs cannot be set, so the conftest's second param is a second stock.
class TransactionalRawBackend(RawBackend):
    param = "transactional"


def target(raw_backend=use(RawBackend)):
    backend, _ = raw_backend
    return Mock(wraps=backend, is_full_disable=False)


async def cache(target: Mock = use(target), raw_backend=use(RawBackend)):
    await target.clear()
    target.reset_mock()
    cache = Cache(name=raw_backend[1])
    cache._add_backend(target)
    return cache


# The original's autouse fixture: each test takes it as an input.
def _add_prefix(cache: Cache = use(cache), target=use(target)):
    cache.add_middleware(add_prefix("prefix!"))


async def test_add_prefix_get(cache: Cache, target, _add_prefix):
    await cache.get(key="key")
    assert target.get.call_args_list == [((), {"key": "prefix!key", "default": None})]


get_memory = case(
    test_add_prefix_get, cache=use(cache), target=use(target), _add_prefix=use(_add_prefix)
)
get_transactional = case(
    test_add_prefix_get,
    cache=use(cache, raw_backend=use(TransactionalRawBackend)),
    target=use(target, raw_backend=use(TransactionalRawBackend)),
    _add_prefix=use(_add_prefix),
)


async def test_add_prefix_set(cache: Cache, target, _add_prefix):
    await cache.set(key="key", value="value")
    assert target.set.call_args_list == [
        ((), {"key": "prefix!key", "value": "value", "exist": None, "expire": None})
    ]


set_memory = case(
    test_add_prefix_set, cache=use(cache), target=use(target), _add_prefix=use(_add_prefix)
)
set_transactional = case(
    test_add_prefix_set,
    cache=use(cache, raw_backend=use(TransactionalRawBackend)),
    target=use(target, raw_backend=use(TransactionalRawBackend)),
    _add_prefix=use(_add_prefix),
)


async def test_add_prefix_ping(cache: Cache, target, _add_prefix):
    await cache.ping()
    assert target.ping.call_args_list == [((), {"message": b"PING"})]


ping_memory = case(
    test_add_prefix_ping, cache=use(cache), target=use(target), _add_prefix=use(_add_prefix)
)
ping_transactional = case(
    test_add_prefix_ping,
    cache=use(cache, raw_backend=use(TransactionalRawBackend)),
    target=use(target, raw_backend=use(TransactionalRawBackend)),
    _add_prefix=use(_add_prefix),
)


async def test_add_prefix_get_many(cache: Cache, target, _add_prefix):
    await cache.get_many("key")
    assert target.get_many.call_args_list == [(("prefix!key",), {})]


get_many_memory = case(
    test_add_prefix_get_many, cache=use(cache), target=use(target), _add_prefix=use(_add_prefix)
)
get_many_transactional = case(
    test_add_prefix_get_many,
    cache=use(cache, raw_backend=use(TransactionalRawBackend)),
    target=use(target, raw_backend=use(TransactionalRawBackend)),
    _add_prefix=use(_add_prefix),
)


async def test_add_prefix_set_many(cache: Cache, target, _add_prefix):
    await cache.set_many({"key": "value"})
    assert target.set_many.call_args_list == [
        ((), {"pairs": {"prefix!key": "value"}, "expire": None})
    ]


set_many_memory = case(
    test_add_prefix_set_many, cache=use(cache), target=use(target), _add_prefix=use(_add_prefix)
)
set_many_transactional = case(
    test_add_prefix_set_many,
    cache=use(cache, raw_backend=use(TransactionalRawBackend)),
    target=use(target, raw_backend=use(TransactionalRawBackend)),
    _add_prefix=use(_add_prefix),
)


async def test_add_prefix_delete(cache: Cache, target, _add_prefix):
    await cache.delete("key")
    assert target.delete.call_args_list == [((), {"key": "prefix!key"})]


delete_memory = case(
    test_add_prefix_delete, cache=use(cache), target=use(target), _add_prefix=use(_add_prefix)
)
delete_transactional = case(
    test_add_prefix_delete,
    cache=use(cache, raw_backend=use(TransactionalRawBackend)),
    target=use(target, raw_backend=use(TransactionalRawBackend)),
    _add_prefix=use(_add_prefix),
)


async def test_add_prefix_delete_match(cache: Cache, target, _add_prefix):
    await cache.delete_match("key")
    assert target.delete_match.call_args_list == [((), {"pattern": "prefix!key"})]


delete_match_memory = case(
    test_add_prefix_delete_match, cache=use(cache), target=use(target), _add_prefix=use(_add_prefix)
)
delete_match_transactional = case(
    test_add_prefix_delete_match,
    cache=use(cache, raw_backend=use(TransactionalRawBackend)),
    target=use(target, raw_backend=use(TransactionalRawBackend)),
    _add_prefix=use(_add_prefix),
)


async def test_add_prefix_delete_many(cache: Cache, target, _add_prefix):
    await cache.delete_many("key")
    assert target.delete_many.call_args_list == [(("prefix!key",), {})]


delete_many_memory = case(
    test_add_prefix_delete_many, cache=use(cache), target=use(target), _add_prefix=use(_add_prefix)
)
delete_many_transactional = case(
    test_add_prefix_delete_many,
    cache=use(cache, raw_backend=use(TransactionalRawBackend)),
    target=use(target, raw_backend=use(TransactionalRawBackend)),
    _add_prefix=use(_add_prefix),
)
