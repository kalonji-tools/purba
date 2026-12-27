"""A library that hides one of its own warnings as it loads, as numpy does."""

import warnings

warnings.filterwarnings("ignore", message="hidden by hides")


def noisy():
    warnings.warn("hidden by hides", UserWarning, stacklevel=2)
    return 1
