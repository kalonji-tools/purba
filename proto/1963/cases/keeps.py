import contextlib
import warnings


@contextlib.contextmanager
def quiet():
    warnings.simplefilter("ignore", ResourceWarning)
    with warnings.catch_warnings():
        warnings.simplefilter("ignore", DeprecationWarning)
        yield 1


def hot(n):
    for _ in range(n):
        with warnings.catch_warnings():
            warnings.simplefilter("ignore")
    return n


def strict():
    warnings.simplefilter("error")
    return 1


def warns():
    warnings.warn("now", UserWarning, stacklevel=2)
    return 1


def busy(stop):
    while not stop.is_set():
        warnings.filterwarnings("ignore", message="busy")


def adds_and_raises():
    warnings.simplefilter("ignore")
    raise ValueError("no")


@contextlib.contextmanager
def adds_as_it_ends():
    yield 1
    warnings.simplefilter("ignore")
