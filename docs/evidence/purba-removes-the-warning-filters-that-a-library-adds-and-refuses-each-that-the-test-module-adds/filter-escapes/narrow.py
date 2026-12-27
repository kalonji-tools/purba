"""A library that hides one message, which no case here gives."""

import warnings


def hide_one_message():
    warnings.filterwarnings("ignore", message="no case gives this")
    return 1
