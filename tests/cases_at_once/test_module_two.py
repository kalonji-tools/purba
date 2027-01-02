from own import meets


# The three pass only if this module has room for more cases than the one before it.
def test_a() -> None:
    assert meets("a", "b", "c") == "a"


def test_b() -> None:
    assert meets("b", "a", "c") == "b"


def test_c() -> None:
    assert meets("c", "a", "b") == "c"
