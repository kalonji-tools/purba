"""A library that warns after its own import hid each warning."""

import warnings

import quiet_all

warnings.warn("hidden until the outermost import ends", UserWarning, stacklevel=1)
VALUE = quiet_all.VALUE
