from shop.packages import names, release, slug, write_schemas


def test_a_slug_has_no_space() -> None:
    assert slug("Old Mugs") == "old-mugs"


def test_each_package_is_checked() -> None:
    assert write_schemas() == 8


def test_a_release_raises_the_version() -> None:
    assert release("cart") == 2


def test_the_shop_has_eight_packages() -> None:
    assert names() == 8


def test_a_slug_keeps_its_digits() -> None:
    assert slug("Mug 2") == "mug-2"
