"""A library that hides every warning, and then fails to load."""

import warnings

warnings.simplefilter("ignore")
raise ImportError("no such luck")
