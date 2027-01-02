from shop.mine import archive, draw, rate, stamp


def test_five_items_are_old() -> None:
    assert archive() == 5


def test_a_thumbnail_is_small() -> None:
    assert draw("thumb", 3) == 3


def test_the_rate_of_nl() -> None:
    assert rate("nl") == 21


def test_a_year_has_four_digits() -> None:
    assert stamp(2027) == 9


def test_a_cover_is_wide() -> None:
    assert draw("cover", 3) == 3


def test_the_rate_of_de() -> None:
    assert rate("de") == 19
