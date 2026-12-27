"""Loads a module at its first attribute, as importlib.util.LazyLoader does."""

import importlib.util
import sys


def lazy(name):
    spec = importlib.util.find_spec(name)
    spec.loader = importlib.util.LazyLoader(spec.loader)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def lazy_then_warn():
    return lazy("hides").noisy()


def threaded_then_warn():
    import threading

    def load():
        import hides

    thread = threading.Thread(target=load)
    thread.start()
    thread.join()
    import hides

    return hides.noisy()


def failing_then_warn():
    from app import warn_now

    try:
        import raises_late
    except ImportError:
        pass
    return warn_now()
