from shop.depot import archive, backup, report, stamp, weight


def test_a_week_has_seven_pages() -> None:
    assert report(7) == 7


def test_each_price_is_kept_twice() -> None:
    assert backup(6) == 6


def test_the_catalog_gets_a_date() -> None:
    assert stamp("2027-01-02") == 5


def test_a_mug_weighs_300_grams() -> None:
    assert weight("mug") == 300


def test_old_items_leave_the_shelf() -> None:
    assert archive() == 5


def test_a_cup_weighs_200_grams() -> None:
    assert weight("cup") == 200
