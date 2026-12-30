"""A library that hides its own warning as it loads, as numpy does."""

import warnings

warnings.filterwarnings("ignore", message="hidden by hides")


def noisy() -> int:
    warnings.warn("hidden by hides", UserWarning, stacklevel=2)
    return 1
