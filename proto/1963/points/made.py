import warnings


def edits():
    warnings.filters.insert(0, ("ignore", None, Warning, None, 0))
    return 1
