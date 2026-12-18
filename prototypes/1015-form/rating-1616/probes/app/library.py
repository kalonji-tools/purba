"""The code under test of the probes."""

import warnings


class Closed(Exception):
    pass


def lend(title):
    if title == "Dune":
        raise Closed("the library is closed")
    return title


def close_with_warning():
    warnings.warn("closing soon", UserWarning, stacklevel=2)
    raise Closed("the library is closed")


def shout(text, category=UserWarning):
    if text:
        warnings.warn(text, category, stacklevel=2)
    return 1
