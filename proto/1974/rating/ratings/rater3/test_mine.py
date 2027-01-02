from shop.season import close_year, greet, publish, sign, slow_add


def test_four_orders_belong_to_last_year() -> None:
    assert close_year(2025) == 4


def test_two_and_two_is_four() -> None:
    assert slow_add(2, 2) == 4


def test_three_languages_say_hello() -> None:
    assert greet("hello") == 3


def test_the_front_page_has_a_name() -> None:
    assert publish().name == "index.html"


def test_the_owner_is_ada() -> None:
    assert sign("Ada") == "Ada"


def test_one_and_two_is_three() -> None:
    assert slow_add(1, 2) == 3
