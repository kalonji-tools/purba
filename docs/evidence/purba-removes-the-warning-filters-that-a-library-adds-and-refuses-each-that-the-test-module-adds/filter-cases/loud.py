"""A library that warns as it loads."""

import warnings

warnings.warn("loud import", UserWarning, stacklevel=2)
