from shop.log import rotate


def test_a_full_log_gets_a_number() -> None:
    name = rotate()
    assert name == "shop.1.log"
