from lazily import lazy

hides = lazy("hides")
FIRST = hides.noisy()
GOT = hides.noisy()


def test_got() -> None:
    got = GOT + 1
    assert got == 2
