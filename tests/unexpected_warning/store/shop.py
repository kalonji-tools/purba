import warnings


def loud() -> int:
    warnings.warn("loud", UserWarning)
    return 1


def retired() -> int:
    warnings.warn("old", DeprecationWarning, stacklevel=2)
    return 1
