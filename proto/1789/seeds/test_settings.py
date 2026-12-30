from shop.settings import switch, theme


def test_the_theme_is_light_at_first() -> None:
    got = theme()
    assert got == "light"


def test_a_switch_gives_the_new_theme() -> None:
    got = switch("dark")
    assert got == "dark"
