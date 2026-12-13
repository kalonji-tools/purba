"""dogpile.cache's dbm backend tests, ported to oxitest.

dogpile.cache at dc9f42331aeb796694c0d04b9a8cd01cbaa4e09d (MIT).
tests/cache/test_dbm_backend.py L1-L81 and L120-L123: the four classes that
write the shared file test_fname, and the module's teardown. Their suite, from
dogpile/testing/fixtures.py, is cut to the setup they use (L29-L50, L93-L99,
without the region) and two of its tests (L113-L124).

The four classes become four parametrize cases, because oxitest skips a file
whose Test* classes only inherit their tests (see NOTES.md).
"""

from __future__ import annotations

import os
import random
import sys
from collections.abc import Iterator, Mapping
from dataclasses import dataclass
from typing import Any

import oxitest as oxi
from dogpile.cache.api import NO_VALUE, CacheBackend
from dogpile.cache.backends.file import AbstractFileLock
from dogpile.cache.proxy import ProxyBackend
from dogpile.cache.region import _backend_loader  # pyright: ignore[reportPrivateImportUsage]
from dogpile.util.readwrite_lock import ReadWriteMutex
from oxitest import Fixtures

try:
    import fcntl  # noqa: F401  # pyright: ignore[reportUnusedImport]

    has_fcntl = True
except ImportError:
    has_fcntl = False


def _eq(a: object, b: object, msg: str | None = None) -> None:
    """Assert a == b, with repr messaging on failure."""
    assert a == b, msg or "%r != %r" % (a, b)


def _gen_some_key() -> str:
    return f"some_key_{random.randint(1, 100000)}"


class MutexLock(AbstractFileLock):
    def __init__(self, filename):
        self.mutex = ReadWriteMutex()

    def acquire_read_lock(self, wait):
        ret = self.mutex.acquire_read_lock(wait)
        return wait or ret

    def acquire_write_lock(self, wait):
        ret = self.mutex.acquire_write_lock(wait)
        return wait or ret

    def release_read_lock(self):
        return self.mutex.release_read_lock()

    def release_write_lock(self):
        return self.mutex.release_write_lock()


test_fname = "test_%s.db" % sys.hexversion


# The original's module-level teardown(), as a module-lifetime fixture: every
# item gets the same file name, and the files go after the module's last item.
@oxi.fixture(lifetime="module")
def dbm_file() -> Iterator[str]:
    yield test_fname
    for fname in os.listdir(os.curdir):
        if fname.startswith(test_fname):
            os.unlink(fname)


@dataclass(frozen=True)
class BackendCase:
    """One of the original's four test classes."""

    config_args: Mapping[str, Any]
    needs_fcntl: bool = False


BACKEND = "dogpile.cache.dbm"
CASES = {
    # DBMBackendTest, defined only when fcntl imports.
    "dbm": BackendCase(config_args={"arguments": {}}, needs_fcntl=True),
    # DBMBackendConditionTest
    "condition": BackendCase(config_args={"arguments": {"lock_factory": MutexLock}}),
    # DBMBackendProxyTest. The suite's _backend() never reads "wrap".
    "proxy": BackendCase(
        config_args={"arguments": {"lock_factory": MutexLock}, "wrap": [ProxyBackend]}
    ),
    # DBMBackendNoLockTest
    "no_lock": BackendCase(
        config_args={"arguments": {"rw_lockfile": False, "dogpile_lockfile": False}}
    ),
}


def _backend(case: BackendCase, filename: str) -> CacheBackend:
    """The suite's setup_class check and _backend(), run once per item."""
    if case.needs_fcntl and not has_fcntl:
        oxi.skip("DBMBackendTest needs fcntl")
    backend_cls = _backend_loader.load(BACKEND)
    # str(): a module-lifetime value arrives in a FrozenProxy, which is not a
    # str, so os.path.normpath() in the backend refuses it (see NOTES.md).
    arguments = {**case.config_args.get("arguments", {}), "filename": str(filename)}
    try:
        backend = backend_cls(arguments)
    except ImportError:
        oxi.skip("Backend %s not installed" % BACKEND)
    # The suite's teardown_method: delete a fresh random key.
    oxi.current_test().on_teardown(lambda: backend.delete(_gen_some_key()))
    return backend


@oxi.parametrize(**CASES)
def test_backend_set_get_value(case: BackendCase, fx: Fixtures) -> None:
    backend = _backend(case, fx.dbm_file)
    some_key = _gen_some_key()
    backend.set_serialized(some_key, b"some value")
    _eq(backend.get_serialized(some_key), b"some value")


@oxi.parametrize(**CASES)
def test_backend_delete(case: BackendCase, fx: Fixtures) -> None:
    backend = _backend(case, fx.dbm_file)
    some_key = _gen_some_key()
    backend.set_serialized(some_key, b"some value")
    backend.delete(some_key)
    _eq(backend.get_serialized(some_key), NO_VALUE)
