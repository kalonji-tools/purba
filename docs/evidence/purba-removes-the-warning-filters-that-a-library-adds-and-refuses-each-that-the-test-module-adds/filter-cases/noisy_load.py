"""A library whose own load warns after its filter hid the warning, as requests does."""

import warnings

warnings.filterwarnings("ignore", message="noise of the load")
warnings.warn("noise of the load", UserWarning, stacklevel=1)

VALUE = 1
