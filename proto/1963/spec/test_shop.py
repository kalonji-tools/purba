import warnings

import shop


def quietly():
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        return shop.old_price()


def test_a_filter_in_a_reading():
    assert quietly() == 3


def test_a_filter_of_the_library():
    shop.turn_warnings_off()
    price = shop.old_price()
    assert price == 3
