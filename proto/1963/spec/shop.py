import warnings


def old_price():
    warnings.warn("use price()", DeprecationWarning, stacklevel=2)
    return 3


def turn_warnings_off():
    warnings.simplefilter("ignore")
