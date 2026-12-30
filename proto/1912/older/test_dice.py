from shop.dice import throw


def test_a_throw_is_at_most_6() -> None:
    eyes = throw()
    assert eyes <= 6
