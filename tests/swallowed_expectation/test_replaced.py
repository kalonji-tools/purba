from contextlib import contextmanager, suppress
from threading import Lock


@contextmanager
def shelf():
    try:
        yield
    finally:
        raise KeyError("cleanup")


@contextmanager
def noted():
    try:
        yield
    finally:
        err = OSError("full\nshelf")
        err.add_note("empty the shelf")
        raise err


@contextmanager
def recovers():
    try:
        yield
    finally:
        try:
            {}["x"]
        except KeyError:
            raise OSError("full")


@contextmanager
def quiet():
    yield


class Cart:
    total = 1

    def __enter__(self):
        return self

    def __exit__(self, kind, value, traceback):
        self.totl


class Again:
    def __enter__(self):
        return self

    def __exit__(self, kind, value, traceback):
        raise value


def lend():
    raise ValueError("closed")


def lend_unlocked(lock):
    lock.release()
    raise ValueError("closed")


def test_one_line():
    with suppress(KeyError), shelf(), Cart():
        assert lend() == "Dune"


def test_nested():
    with suppress(KeyError):
        with shelf():
            with noted():
                assert lend() == "Dune"


def test_no_place():
    lock = Lock()
    with suppress(RuntimeError):
        with lock:
            assert lend_unlocked(lock) == "Dune"


def test_swallowed_before_the_cleanup():
    with suppress(KeyError):
        with shelf():
            with suppress(ValueError):
                assert lend() == "Dune"


def test_two_expectations():
    with suppress(KeyError):
        with shelf():
            with suppress(OSError):
                with noted():
                    assert lend() == "Dune"
            assert lend() == "Emma"


def test_a_raise_that_the_cleanup_caught():
    with suppress(OSError):
        with recovers():
            assert lend() == "Dune"


def test_a_cleanup_that_did_not_raise():
    with suppress(KeyError):
        with quiet():
            with shelf():
                with quiet():
                    assert lend() == "Dune"


def test_the_same_raise_again():
    with suppress(KeyError):
        with Again():
            with shelf():
                with Again():
                    assert lend() == "Dune"
