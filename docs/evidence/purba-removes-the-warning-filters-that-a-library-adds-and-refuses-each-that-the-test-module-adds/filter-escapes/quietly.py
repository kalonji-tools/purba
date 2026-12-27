"""A library that hides its own warning by a filter that it keeps."""

import warnings


def filters_then_warns():
    warnings.simplefilter("ignore")
    warnings.warn("now", UserWarning, stacklevel=2)
    return 1
