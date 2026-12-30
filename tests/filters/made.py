"""A fixture in a file that is not the test module."""

import warnings


def edited_elsewhere() -> int:
    warnings.filters.insert(0, ("ignore", None, Warning, None, 0))
    return 1
