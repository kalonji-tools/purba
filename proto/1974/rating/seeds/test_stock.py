from shop.stock import clear_old, in_stock, note_sale, raise_price


def test_three_mugs_are_in_stock() -> None:
    assert in_stock("mug") == 3


def test_the_shelf_loses_each_old_item() -> None:
    assert clear_old() == 5


def test_a_price_goes_up() -> None:
    assert raise_price("mug", 2) == 9


def test_a_sale_of_a_mug() -> None:
    assert note_sale("mug") == "mug"


def test_no_pan_is_in_stock() -> None:
    assert in_stock("pan") == 0


def test_a_sale_of_a_cup() -> None:
    assert note_sale("cup") == "cup"


def test_a_sale_of_a_jug() -> None:
    assert note_sale("jug") == "jug"
