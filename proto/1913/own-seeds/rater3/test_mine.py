from shop.raffle import draw, misprints, printed


def test_a_large_number_is_printed_whole() -> None:
    text = printed(123)
    assert text == "123"


def test_drawn_numbers_have_three_digits() -> None:
    wrong = misprints([draw(), draw()])
    assert wrong == []
