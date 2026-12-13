"""A port of dogpile.cache's tests/cache/test_dbm_backend.py (MIT, dogpile.cache@dc9f423), as cut in
ORIGINAL_pytest: the four classes that write the shared file test_fname, and the two tests of their
suite. Each test class is a stock of the form, and each of its tests is a case."""

import dbm
import os
import random
import sys
import tempfile
from typing import Any

from dogpile.cache.api import NoValue
from dogpile.cache.backends.file import AbstractFileLock, DBMBackend
from dogpile.cache.proxy import ProxyBackend
from dogpile.cache.backends import _backend_loader  # where region takes it; pyright flags region
from dogpile.util.readwrite_lock import ReadWriteMutex

from cases import Fingerprints, Samples, case, skip_if, use

try:
    import fcntl  # noqa

    has_fcntl = True
except ImportError:
    has_fcntl = False


def gen_some_key():
    return f"some_key_{random.randint(1, 100000)}"


def installed(backend: str) -> bool:
    """The suite's setup_class, read once at import: a backend that raises ImportError as it is
    made is not installed. Its file goes to a directory of its own, not to the run's folder."""
    with tempfile.TemporaryDirectory() as directory:
        backend_cls = _backend_loader.load(backend)
        try:
            backend_cls({"filename": os.path.join(directory, test_fname)})
        except ImportError:
            return False
    return True


class Backend(Samples[DBMBackend], Fingerprints[DBMBackend]):
    """_GenericBackendFixture: `_backend()` gives each case its sample, and teardown_method
    discards it. Each test class below sets its own config_args."""

    backend = "dogpile.cache.dbm"
    config_args: dict[str, Any] = {}

    def sample(self) -> DBMBackend:
        backend_cls = _backend_loader.load(self.backend)
        arguments = self.config_args.get("arguments", {})
        # the form fails a case that makes a file in the run's folder: the relative test_fname goes
        # to the case's own temporary directory instead
        filename = os.path.join(tempfile.gettempdir(), arguments["filename"])
        return backend_cls({**arguments, "filename": filename})

    def discard(self, value: DBMBackend, /) -> None:
        some_key = gen_some_key()
        value.delete(some_key)

    def fingerprint(self, value: DBMBackend, /) -> object:
        with dbm.open(value.filename, "r") as rows:
            return {key: rows[key] for key in rows.keys()}


test_fname = "test_%s.db" % sys.hexversion


@skip_if(not installed("dogpile.cache.dbm"), "Backend dogpile.cache.dbm not installed")
def test_backend_set_get_value(backend: DBMBackend) -> None:
    some_key = gen_some_key()
    backend.set_serialized(some_key, b"some value")
    assert backend.get_serialized(some_key) == b"some value"


@skip_if(not installed("dogpile.cache.dbm"), "Backend dogpile.cache.dbm not installed")
def test_backend_delete(backend: DBMBackend) -> None:
    some_key = gen_some_key()
    backend.set_serialized(some_key, b"some value")
    backend.delete(some_key)
    # the form takes no name as an expected value; NO_VALUE is the one member of the enum NoValue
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


if has_fcntl:

    class DBMBackendTest(Backend):
        config_args = {"arguments": {"filename": test_fname}}

    dbm_set_get_value = case(test_backend_set_get_value, backend=use(DBMBackendTest))
    dbm_delete = case(test_backend_delete, backend=use(DBMBackendTest))


class DBMBackendConditionTest(Backend):
    config_args = {"arguments": {"filename": test_fname, "lock_factory": MutexLock}}


condition_set_get_value = case(test_backend_set_get_value, backend=use(DBMBackendConditionTest))
condition_delete = case(test_backend_delete, backend=use(DBMBackendConditionTest))


class DBMBackendProxyTest(Backend):
    config_args = {
        "arguments": {"filename": test_fname, "lock_factory": MutexLock},
        "wrap": [ProxyBackend],
    }


proxy_set_get_value = case(test_backend_set_get_value, backend=use(DBMBackendProxyTest))
proxy_delete = case(test_backend_delete, backend=use(DBMBackendProxyTest))


class DBMBackendNoLockTest(Backend):
    config_args = {
        "arguments": {
            "filename": test_fname,
            "rw_lockfile": False,
            "dogpile_lockfile": False,
        }
    }


no_lock_set_get_value = case(test_backend_set_get_value, backend=use(DBMBackendNoLockTest))
no_lock_delete = case(test_backend_delete, backend=use(DBMBackendNoLockTest))
