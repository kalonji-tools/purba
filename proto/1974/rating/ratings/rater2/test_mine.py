from shop.bakery import archive_prices, print_menus, print_receipts, relabel_shelf, weigh


def test_a_week_has_a_menu_for_each_day() -> None:
    assert print_menus(["mon", "tue", "wed", "thu", "fri"]) == 5


def test_a_loaf_weighs_half_a_kilo() -> None:
    assert weigh(500) == 0.5


def test_each_order_gets_a_receipt() -> None:
    assert print_receipts(4) == 4


def test_old_stock_is_marked_stale() -> None:
    assert relabel_shelf() == 5


def test_last_years_prices_are_archived() -> None:
    assert archive_prices() == "prices.bak"


def test_a_bun_weighs_fifty_grams() -> None:
    assert weigh(50) == 0.05
