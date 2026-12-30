from shop.logs import rotate


def test_a_rotated_log_gets_a_number() -> None:
    old = rotate()
    assert old == "shop.log.1"
