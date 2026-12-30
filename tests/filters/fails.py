"""A library that hides each warning, and then fails to load."""

import warnings

warnings.simplefilter("ignore")
raise ImportError("no such luck")
