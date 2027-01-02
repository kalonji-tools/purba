from shop.site import build, receipt, report, title


def test_a_title_has_capitals() -> None:
    assert title("old mugs") == "Old Mugs"


def test_each_page_gets_two_files() -> None:
    pages = ["home", "shop", "shop/mugs", "shop/cups", "shop/mugs/old", "about", "about/team"]
    assert build(pages) == 14


def test_a_week_has_five_days() -> None:
    assert report(7) == 5


def test_an_order_gets_a_receipt() -> None:
    assert receipt(31) == "receipt-31"


def test_a_second_order_gets_its_own() -> None:
    assert receipt(32) == "receipt-32"


def test_an_empty_title_stays_empty() -> None:
    assert title("") == ""
