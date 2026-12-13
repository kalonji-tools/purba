"""A port of dogpile.cache's tests/cache/test_dbm_backend.py (MIT, dc9f4233), cut as the original
is: the four classes that write the shared file test_fname, with the fixture and the two tests of
their suite, from dogpile/testing/fixtures.py.

Each class is a case of each test. DBMBackendTest sits under `if has_fcntl:`, so its two tests are
tests of their own, under @skip_if."""

import os
import random
import sys
import tempfile
from contextlib import contextmanager
from typing import Any

from dogpile.cache.api import NoValue
from dogpile.cache.backends.file import AbstractFileLock
from dogpile.cache.proxy import ProxyBackend
from dogpile.cache.region import _backend_loader
from dogpile.util.readwrite_lock import ReadWriteMutex

from cases import case, skip_if

try:
    import fcntl  # noqa

    has_fcntl = True
except ImportError:
    has_fcntl = False


def gen_some_key():
    return f"some_key_{random.randint(1, 100000)}"


BACKEND = "dogpile.cache.dbm"  # each class's `backend`
extra_arguments: dict[str, Any] = {}  # each class's `extra_arguments`


def setup_class(config_args):
    """The suite's setup_class, read once at import for @skip_if: False when the backend is not
    installed. It builds in a temp dir of its own, as no case runs yet."""
    backend_cls = _backend_loader.load(BACKEND)
    with tempfile.TemporaryDirectory() as tmp:
        try:
            arguments = config_args.get("arguments", {})
            backend_cls({**arguments, "filename": os.path.join(tmp, test_fname)})
        except ImportError:
            return False
    return True


@contextmanager
def teardown_method(backend_inst):
    """The suite's teardown_method, as the undo of a `with`. No region is ever set here, so only
    its `elif` path is left."""
    yield
    some_key = gen_some_key()
    backend_inst.delete(some_key)


def _backend(config_args):
    backend_cls = _backend_loader.load(BACKEND)
    _config_args = config_args.copy()
    arguments = _config_args.get("arguments", {})
    arguments = {**arguments, **extra_arguments}
    # a case may not write in the folder of the run: the file goes in the case's temp dir
    arguments["filename"] = os.path.join(tempfile.gettempdir(), arguments["filename"])
    return backend_cls(arguments)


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

dbm_config = {"arguments": {"filename": test_fname}}  # DBMBackendTest
condition_config = {"arguments": {"filename": test_fname, "lock_factory": MutexLock}}
proxy_config = {
    "arguments": {"filename": test_fname, "lock_factory": MutexLock},
    "wrap": [ProxyBackend],
}
no_lock_config = {
    "arguments": {
        "filename": test_fname,
        "rw_lockfile": False,
        "dogpile_lockfile": False,
    }
}

# each class's setup_class, run once at import
dbm_installed = setup_class(dbm_config)
condition_installed = setup_class(condition_config)
proxy_installed = setup_class(proxy_config)
no_lock_installed = setup_class(no_lock_config)


@skip_if(
    not (condition_installed and proxy_installed and no_lock_installed),
    "Backend dogpile.cache.dbm not installed",
)
def test_backend_set_get_value(config_args: dict[str, Any]) -> None:
    backend = _backend(config_args)
    with teardown_method(backend):
        some_key = gen_some_key()
        backend.set_serialized(some_key, b"some value")
        assert backend.get_serialized(some_key) == b"some value"


DBMBackendConditionTest_set_get_value = case(test_backend_set_get_value, config_args=condition_config)
DBMBackendProxyTest_set_get_value = case(test_backend_set_get_value, config_args=proxy_config)
DBMBackendNoLockTest_set_get_value = case(test_backend_set_get_value, config_args=no_lock_config)


@skip_if(
    not (condition_installed and proxy_installed and no_lock_installed),
    "Backend dogpile.cache.dbm not installed",
)
def test_backend_delete(config_args: dict[str, Any]) -> None:
    backend = _backend(config_args)
    with teardown_method(backend):
        some_key = gen_some_key()
        backend.set_serialized(some_key, b"some value")
        backend.delete(some_key)
        # `== NO_VALUE` is refused: NO_VALUE is no literal. It is NoValue's only member.
        assert isinstance(backend.get_serialized(some_key), NoValue)


DBMBackendConditionTest_delete = case(test_backend_delete, config_args=condition_config)
DBMBackendProxyTest_delete = case(test_backend_delete, config_args=proxy_config)
DBMBackendNoLockTest_delete = case(test_backend_delete, config_args=no_lock_config)


@skip_if(not has_fcntl, "DBMBackendTest is defined only when fcntl imports")
@skip_if(not dbm_installed, "Backend dogpile.cache.dbm not installed")
def test_fcntl_backend_set_get_value(config_args: dict[str, Any]) -> None:
    backend = _backend(config_args)
    with teardown_method(backend):
        some_key = gen_some_key()
        backend.set_serialized(some_key, b"some value")
        assert backend.get_serialized(some_key) == b"some value"


@skip_if(not has_fcntl, "DBMBackendTest is defined only when fcntl imports")
@skip_if(not dbm_installed, "Backend dogpile.cache.dbm not installed")
def test_fcntl_backend_delete(config_args: dict[str, Any]) -> None:
    backend = _backend(config_args)
    with teardown_method(backend):
        some_key = gen_some_key()
        backend.set_serialized(some_key, b"some value")
        backend.delete(some_key)
        # `== NO_VALUE` is refused: NO_VALUE is no literal. It is NoValue's only member.
        assert isinstance(backend.get_serialized(some_key), NoValue)


DBMBackendTest_set_get_value = case(test_fcntl_backend_set_get_value, config_args=dbm_config)
DBMBackendTest_delete = case(test_fcntl_backend_delete, config_args=dbm_config)
