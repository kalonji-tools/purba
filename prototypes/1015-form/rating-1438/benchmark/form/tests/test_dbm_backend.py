"""dogpile.cache's tests/cache/test_dbm_backend.py (MIT, at dc9f4233), cut to the four classes that
write the shared file test_fname, ported to the form. Each class is now two cases, one of each test,
with the class's config_args as an input. The shared file is a stock, `DbmFile`."""

from __future__ import annotations

import dbm
import os
import random
import sys
import tempfile
from typing import Any

from cases import Checkpoints, Fingerprints, case, use
from dogpile.cache.api import CacheBackend, NoValue
from dogpile.cache.backends.file import AbstractFileLock
from dogpile.cache.proxy import ProxyBackend
from dogpile.cache.region import _backend_loader
from dogpile.util.readwrite_lock import ReadWriteMutex

try:
    import fcntl  # noqa: F401

    has_fcntl = True
except ImportError:
    has_fcntl = False


# the run's folder is watched and each case's temporary directory is removed: the shared file lives
# in the temporary directory of the runner's own process, read once, at import
test_fname = os.path.join(tempfile.gettempdir(), "test_%s.db" % sys.hexversion)

Contents = dict[str | bytes, bytes] | None  # None: no file


class DbmFile(Checkpoints[str, Contents], Fingerprints[str]):
    """The dbm file that every case shares. A case opens it, and its restore puts back what was there:
    the original's teardown_method and module teardown()."""

    def open(self) -> str:
        return test_fname

    def fingerprint(self, value: str, /) -> Contents:
        if dbm.whichdb(value) is None:
            return None
        with dbm.open(value, "r") as db:
            return {key: db[key] for key in db.keys()}

    def checkpoint(self, value: str, /) -> Contents:
        return self.fingerprint(value)

    def restore(self, value: str, mark: Contents, /) -> None:
        if mark is None:  # the original's teardown(): each file whose name starts with test_fname
            folder, name = os.path.split(value)
            for fname in os.listdir(folder):
                if fname.startswith(name):
                    os.unlink(os.path.join(folder, fname))
            return
        with dbm.open(value, "c") as db:
            for key in list(db.keys()):
                del db[key]
            for key, item in mark.items():
                db[key] = item


def gen_some_key() -> str:
    return f"some_key_{random.randint(1, 100000)}"


def make_backend(config_args: dict[str, Any], filename: str) -> CacheBackend:
    """_GenericBackendFixture._backend: the file comes from the stock, not from config_args."""
    backend_cls = _backend_loader.load("dogpile.cache.dbm")
    arguments = {**config_args.get("arguments", {}), "filename": filename}
    return backend_cls(arguments)


def test_backend_set_get_value(config_args: dict[str, Any], db: str = use(DbmFile)) -> None:
    backend = make_backend(config_args, db)
    some_key = gen_some_key()
    backend.set_serialized(some_key, b"some value")
    assert backend.get_serialized(some_key) == b"some value"


def test_backend_delete(config_args: dict[str, Any], db: str = use(DbmFile)) -> None:
    backend = make_backend(config_args, db)
    some_key = gen_some_key()
    backend.set_serialized(some_key, b"some value")
    backend.delete(some_key)
    # the form refuses `== NO_VALUE`, an expected value it cannot read as a literal; NoValue has
    # one member, NO_VALUE, so this holds for it alone
    assert isinstance(backend.get_serialized(some_key), NoValue)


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


# DBMBackendTest
if has_fcntl:
    dbm_set_get_value = case(test_backend_set_get_value, config_args={"arguments": {}})
    dbm_delete = case(test_backend_delete, config_args={"arguments": {}})

# DBMBackendConditionTest
condition = {"arguments": {"lock_factory": MutexLock}}
condition_set_get_value = case(test_backend_set_get_value, config_args=condition)
condition_delete = case(test_backend_delete, config_args=condition)

# DBMBackendProxyTest
proxy = {"arguments": {"lock_factory": MutexLock}, "wrap": [ProxyBackend]}
proxy_set_get_value = case(test_backend_set_get_value, config_args=proxy)
proxy_delete = case(test_backend_delete, config_args=proxy)

# DBMBackendNoLockTest
no_lock = {"arguments": {"rw_lockfile": False, "dogpile_lockfile": False}}
no_lock_set_get_value = case(test_backend_set_get_value, config_args=no_lock)
no_lock_delete = case(test_backend_delete, config_args=no_lock)
