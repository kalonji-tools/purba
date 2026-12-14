def case(*args: object, **kwargs: object) -> None:
    return None


# The case of this module is not purba's, so test_join is a test with no
# case(…), and runs on its default.
def test_join(name: str = "x") -> None:
    got = name.upper()
    assert got == "X"


named = case(test_join, name="y")
