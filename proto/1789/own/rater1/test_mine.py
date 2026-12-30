from shop.customers import count


def test_a_new_shop_has_no_customers() -> None:
    got = count()
    assert got == 0
