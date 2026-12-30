"""A library that edits the list of the filters by hand as it loads."""

import warnings

warnings.filters.insert(0, ("ignore", None, Warning, None, 0))
VALUE = 1
