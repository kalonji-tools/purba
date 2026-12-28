from shop.label import label


def test_each_word_has_a_capital() -> None:
    text = label("blue shirt")
    assert text == "Blue Shirt"
