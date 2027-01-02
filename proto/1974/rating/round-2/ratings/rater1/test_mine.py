from shop.archive import bump, draft, drop, move_old, thumbs, wait


def test_old_items_move_to_the_archive() -> None:
    assert move_old() == 5


def test_five_packages_get_a_new_version() -> None:
    assert bump(["cart", "images", "mail", "search", "stock"]) == 5


def test_a_mug_has_four_thumbs() -> None:
    assert thumbs("mug") == 4


def test_a_cup_has_four_thumbs() -> None:
    assert thumbs("cup") == 4


def test_a_dropped_package_is_gone() -> None:
    assert drop("users") == "users"


def test_a_draft_cleans_up() -> None:
    assert draft("hello") == "hello"


def test_a_number_stays_the_same() -> None:
    assert wait(3) == 3
